//! Junk file scanner/cleaner and disk usage analyzer.

use serde::Serialize;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use walkdir::WalkDir;

const DAY: Duration = Duration::from_secs(24 * 3600);

/// A cleanable location. `min_age` protects files in use (e.g. temp files of running apps).
struct Category {
    id: &'static str,
    name: &'static str,
    description: &'static str,
    roots: Vec<PathBuf>,
    exclude: Vec<PathBuf>,
    min_age: Option<Duration>,
}

#[derive(Serialize)]
pub struct JunkCategory {
    pub id: String,
    pub name: String,
    pub description: String,
    pub size: u64,
    pub files: u64,
    pub paths: Vec<String>,
}

#[derive(Serialize)]
pub struct CleanResult {
    pub freed: u64,
    pub files: u64,
    pub failed: u64,
}

#[derive(Serialize)]
pub struct Entry {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub is_dir: bool,
    pub files: u64,
}

#[derive(Serialize)]
pub struct Analysis {
    pub path: String,
    pub total: u64,
    pub files: u64,
    pub children: Vec<Entry>,
    pub largest: Vec<Entry>,
    pub by_type: Vec<(String, u64)>,
}

#[cfg(not(windows))]
fn home() -> PathBuf {
    dirs::home_dir().unwrap_or_default()
}

#[cfg(windows)]
/// Every direct subdirectory of `dir` joined with `tail` (browser profiles etc).
fn each_sub(dir: PathBuf, tail: &str) -> Vec<PathBuf> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .map(|e| e.path().join(tail))
        .collect()
}

fn categories() -> Vec<Category> {
    let mut v = Vec::new();
    #[cfg(target_os = "linux")]
    {
        let cache = dirs::cache_dir().unwrap_or_else(|| home().join(".cache"));
        let thumbs = cache.join("thumbnails");
        v.push(Category {
            id: "thumbnails",
            name: "Miniaturas",
            description: "Pré-visualizações de imagens e vídeos geradas pelo gerenciador de arquivos",
            roots: vec![thumbs.clone()],
            exclude: vec![],
            min_age: None,
        });
        v.push(Category {
            id: "app_cache",
            name: "Cache de aplicativos e navegadores",
            description: "Arquivos de cache em ~/.cache (recriados automaticamente pelos apps)",
            roots: vec![cache],
            exclude: vec![thumbs],
            min_age: None,
        });
        let data = dirs::data_local_dir().unwrap_or_else(|| home().join(".local/share"));
        v.push(Category {
            id: "trash",
            name: "Lixeira",
            description: "Arquivos excluídos que ainda ocupam espaço",
            roots: vec![data.join("Trash/files"), data.join("Trash/info"), data.join("Trash/expunged")],
            exclude: vec![],
            min_age: None,
        });
        v.push(Category {
            id: "temp",
            name: "Arquivos temporários",
            description: "Seus arquivos em /tmp e /var/tmp com mais de 24 horas",
            roots: vec!["/tmp".into(), "/var/tmp".into()],
            exclude: vec![],
            min_age: Some(DAY),
        });
        v.push(Category {
            id: "logs",
            name: "Logs e relatórios de falha",
            description: "Logs de sessão e crash reports do usuário",
            roots: vec![data.join("xorg"), home().join(".xsession-errors.old"), data.join("recently-used.xbel.bak")],
            exclude: vec![],
            min_age: None,
        });
    }
    #[cfg(windows)]
    {
        let local = dirs::data_local_dir().unwrap_or_default();
        let windir = PathBuf::from(std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into()));
        let progdata = PathBuf::from(std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".into()));
        v.push(Category {
            id: "temp",
            name: "Arquivos temporários do usuário",
            description: "Pasta %TEMP% (arquivos com mais de 24 horas)",
            roots: vec![std::env::temp_dir()],
            exclude: vec![],
            min_age: Some(DAY),
        });
        v.push(Category {
            id: "win_temp",
            name: "Arquivos temporários do Windows",
            description: r"C:\Windows\Temp (requer administrador)",
            roots: vec![windir.join("Temp")],
            exclude: vec![],
            min_age: Some(DAY),
        });
        let mut browser = Vec::new();
        for base in [r"Google\Chrome\User Data", r"Microsoft\Edge\User Data", r"BraveSoftware\Brave-Browser\User Data"] {
            for tail in ["Cache", "Code Cache", "GPUCache", r"Service Worker\CacheStorage"] {
                browser.extend(each_sub(local.join(base), tail));
            }
        }
        browser.extend(each_sub(local.join(r"Mozilla\Firefox\Profiles"), "cache2"));
        v.push(Category {
            id: "browser",
            name: "Cache de navegadores",
            description: "Chrome, Edge, Brave e Firefox (feche o navegador para limpar tudo)",
            roots: browser,
            exclude: vec![],
            min_age: None,
        });
        v.push(Category {
            id: "thumbnails",
            name: "Cache de miniaturas",
            description: "thumbcache do Explorer",
            roots: vec![local.join(r"Microsoft\Windows\Explorer")],
            exclude: vec![],
            min_age: None,
        });
        v.push(Category {
            id: "crash",
            name: "Relatórios de erro",
            description: "Dumps de falha e relatórios do Windows Error Reporting",
            roots: vec![
                local.join("CrashDumps"),
                local.join(r"Microsoft\Windows\WER"),
                progdata.join(r"Microsoft\Windows\WER\ReportArchive"),
                progdata.join(r"Microsoft\Windows\WER\ReportQueue"),
            ],
            exclude: vec![],
            min_age: None,
        });
        v.push(Category {
            id: "update",
            name: "Cache do Windows Update",
            description: r"Instaladores já aplicados em SoftwareDistribution\Download (requer administrador)",
            roots: vec![windir.join(r"SoftwareDistribution\Download")],
            exclude: vec![],
            min_age: None,
        });
    }
    #[cfg(target_os = "macos")]
    {
        v.push(Category {
            id: "app_cache",
            name: "Cache de aplicativos",
            description: "~/Library/Caches",
            roots: vec![home().join("Library/Caches")],
            exclude: vec![],
            min_age: None,
        });
        v.push(Category {
            id: "logs",
            name: "Logs",
            description: "~/Library/Logs",
            roots: vec![home().join("Library/Logs")],
            exclude: vec![],
            min_age: None,
        });
        v.push(Category {
            id: "trash",
            name: "Lixeira",
            description: "~/.Trash",
            roots: vec![home().join(".Trash")],
            exclude: vec![],
            min_age: None,
        });
    }
    v
}

#[cfg(windows)]
fn thumb_filter(c: &Category, p: &Path) -> bool {
    c.id != "thumbnails" || p.file_name().map(|n| n.to_string_lossy().starts_with("thumbcache_")).unwrap_or(false)
}
#[cfg(not(windows))]
fn thumb_filter(_: &Category, _: &Path) -> bool {
    true
}

#[cfg(unix)]
fn owned_by_me(m: &fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    extern "C" {
        fn geteuid() -> u32;
    }
    m.uid() == unsafe { geteuid() }
}
#[cfg(not(unix))]
fn owned_by_me(_: &fs::Metadata) -> bool {
    true
}

/// Never descend into directories owned by someone else: in shared places like /tmp
/// another user could swap such a directory for a symlink between scan and delete
/// (TOCTOU) and make us delete files elsewhere. Directories we own sit in sticky
/// or private parents, so nobody else can replace them.
fn walk_safe(root: &Path, c: &Category) -> impl Iterator<Item = walkdir::DirEntry> {
    let exclude = c.exclude.clone();
    WalkDir::new(root)
        .follow_links(false)
        .same_file_system(true)
        .into_iter()
        .filter_entry(move |e| {
            if exclude.iter().any(|x| e.path().starts_with(x)) {
                return false;
            }
            e.depth() == 0 || !e.file_type().is_dir() || e.metadata().map(|m| owned_by_me(&m)).unwrap_or(false)
        })
        .flatten()
}

fn old_enough(c: &Category, m: &fs::Metadata, now: SystemTime) -> bool {
    let Some(age) = c.min_age else { return true };
    let newest = m.modified().ok().max(m.accessed().ok()).unwrap_or(now);
    now.duration_since(newest).unwrap_or_default() >= age
}

/// Calls `f` for every deletable file of the category.
fn walk_category(c: &Category, mut f: impl FnMut(&Path, u64)) {
    let now = SystemTime::now();
    for root in &c.roots {
        for e in walk_safe(root, c) {
            let p = e.path();
            // Regular files only: never touch sockets/pipes (tmux, ssh-agent live in /tmp).
            if !e.file_type().is_file() || !thumb_filter(c, p) {
                continue;
            }
            let Ok(m) = e.metadata() else { continue };
            if owned_by_me(&m) && old_enough(c, &m, now) {
                f(p, m.len());
            }
        }
    }
}

pub fn scan_junk() -> Vec<JunkCategory> {
    let mut out: Vec<JunkCategory> = categories()
        .iter()
        .map(|c| {
            let (mut size, mut files) = (0, 0);
            walk_category(c, |_, len| {
                size += len;
                files += 1;
            });
            JunkCategory {
                id: c.id.into(),
                name: c.name.into(),
                description: c.description.into(),
                size,
                files,
                paths: c.roots.iter().filter(|p| p.exists()).map(|p| p.display().to_string()).collect(),
            }
        })
        .collect();
    #[cfg(windows)]
    out.push(recycle_bin::scan());
    out.retain(|c| c.files > 0 || c.id == "recycle_bin");
    out
}

pub fn clean_junk(ids: &[String]) -> CleanResult {
    let mut r = CleanResult { freed: 0, files: 0, failed: 0 };
    for c in categories().iter().filter(|c| ids.iter().any(|i| i == c.id)) {
        let mut targets = Vec::new();
        walk_category(c, |p, len| targets.push((p.to_path_buf(), len)));
        for (p, len) in targets {
            if fs::remove_file(&p).is_ok() {
                r.freed += len;
                r.files += 1;
            } else {
                r.failed += 1;
            }
        }
        // Remove now-empty subdirectories (ours, old enough), keeping the roots themselves.
        let now = SystemTime::now();
        for root in &c.roots {
            let mut dirs: Vec<PathBuf> = walk_safe(root, c)
                .filter(|e| e.depth() > 0 && e.file_type().is_dir())
                .filter(|e| e.metadata().map(|m| old_enough(c, &m, now)).unwrap_or(false))
                .map(|e| e.into_path())
                .collect();
            dirs.reverse(); // deepest first
            for d in dirs {
                let _ = fs::remove_dir(d); // only succeeds when empty
            }
        }
    }
    #[cfg(windows)]
    if ids.iter().any(|i| i == "recycle_bin") {
        if let Some(freed) = recycle_bin::empty() {
            r.freed += freed;
        }
    }
    r
}

#[cfg(windows)]
mod recycle_bin {
    use super::JunkCategory;
    use windows_sys::Win32::UI::Shell::{
        SHEmptyRecycleBinW, SHQueryRecycleBinW, SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI, SHERB_NOSOUND, SHQUERYRBINFO,
    };

    fn query() -> (u64, u64) {
        let mut info = SHQUERYRBINFO { cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32, i64Size: 0, i64NumItems: 0 };
        unsafe { SHQueryRecycleBinW(std::ptr::null(), &mut info) };
        (info.i64Size.max(0) as u64, info.i64NumItems.max(0) as u64)
    }

    pub fn scan() -> JunkCategory {
        let (size, files) = query();
        JunkCategory {
            id: "recycle_bin".into(),
            name: "Lixeira".into(),
            description: "Arquivos excluídos que ainda ocupam espaço".into(),
            size,
            files,
            paths: vec![],
        }
    }

    pub fn empty() -> Option<u64> {
        let (size, _) = query();
        let hr = unsafe {
            SHEmptyRecycleBinW(std::ptr::null_mut(), std::ptr::null(), SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND)
        };
        (hr >= 0).then_some(size)
    }
}

pub fn analyze(path: &Path) -> Result<Analysis, String> {
    if !path.is_dir() {
        return Err("Pasta inválida.".into());
    }
    const TOP: usize = 60;
    let mut children: HashMap<PathBuf, (u64, u64, bool)> = HashMap::new();
    let mut heap: BinaryHeap<Reverse<(u64, PathBuf)>> = BinaryHeap::new();
    let mut types: HashMap<String, u64> = HashMap::new();
    let (mut total, mut files) = (0u64, 0u64);

    for e in WalkDir::new(path).min_depth(1).follow_links(false).same_file_system(true).into_iter().flatten() {
        let p = e.path();
        let Ok(rel) = p.strip_prefix(path) else { continue };
        let Some(first) = rel.components().next() else { continue };
        let top = path.join(first);
        if e.depth() == 1 {
            children.entry(top.clone()).or_insert((0, 0, e.file_type().is_dir()));
        }
        if !e.file_type().is_file() {
            continue;
        }
        let len = e.metadata().map(|m| m.len()).unwrap_or(0);
        total += len;
        files += 1;
        let c = children.entry(top).or_insert((0, 0, false));
        c.0 += len;
        c.1 += 1;
        *types.entry(file_type(p)).or_default() += len;
        if heap.len() < TOP {
            heap.push(Reverse((len, p.to_path_buf())));
        } else if heap.peek().is_some_and(|Reverse((min, _))| len > *min) {
            heap.pop();
            heap.push(Reverse((len, p.to_path_buf())));
        }
    }

    let entry = |p: &Path, size, is_dir, files| Entry {
        name: p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| p.display().to_string()),
        path: p.display().to_string(),
        size,
        is_dir,
        files,
    };
    let mut kids: Vec<Entry> = children.iter().map(|(p, (s, f, d))| entry(p, *s, *d, *f)).collect();
    kids.sort_by(|a, b| b.size.cmp(&a.size));
    let mut largest: Vec<Entry> = heap.into_iter().map(|Reverse((s, p))| entry(&p, s, false, 1)).collect();
    largest.sort_by(|a, b| b.size.cmp(&a.size));
    let mut by_type: Vec<(String, u64)> = types.into_iter().collect();
    by_type.sort_by(|a, b| b.1.cmp(&a.1));

    Ok(Analysis { path: path.display().to_string(), total, files, children: kids, largest, by_type })
}

fn file_type(p: &Path) -> String {
    let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    match ext.as_str() {
        "mp4" | "mkv" | "avi" | "mov" | "webm" | "wmv" | "flv" | "m4v" => "Vídeos",
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "bmp" | "svg" | "heic" | "raw" | "tiff" | "psd" => "Imagens",
        "mp3" | "flac" | "wav" | "ogg" | "m4a" | "aac" | "opus" => "Áudio",
        "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "odt" | "txt" | "md" | "csv" | "epub" => "Documentos",
        "zip" | "rar" | "7z" | "tar" | "gz" | "xz" | "bz2" | "zst" | "iso" | "img" | "dmg" => "Compactados e imagens de disco",
        "exe" | "msi" | "dll" | "so" | "deb" | "rpm" | "appimage" | "apk" | "flatpak" | "bin" => "Programas",
        "rs" | "js" | "ts" | "py" | "c" | "cpp" | "h" | "java" | "go" | "json" | "html" | "css" | "rlib" | "o" | "a" => "Código e compilados",
        _ => "Outros",
    }
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analyze_counts_sizes_and_children() {
        let dir = std::env::temp_dir().join(format!("bc-test-{}", std::process::id()));
        fs::create_dir_all(dir.join("sub/deep")).unwrap();
        fs::write(dir.join("a.mp4"), vec![0u8; 1000]).unwrap();
        fs::write(dir.join("sub/b.txt"), vec![0u8; 300]).unwrap();
        fs::write(dir.join("sub/deep/c.png"), vec![0u8; 200]).unwrap();
        let a = analyze(&dir).unwrap();
        fs::remove_dir_all(&dir).unwrap();

        assert_eq!(a.total, 1500);
        assert_eq!(a.files, 3);
        assert_eq!(a.children[0].name, "a.mp4");
        let sub = a.children.iter().find(|c| c.name == "sub").unwrap();
        assert_eq!((sub.size, sub.files, sub.is_dir), (500, 2, true));
        assert_eq!(a.largest[0].size, 1000);
        assert_eq!(a.by_type[0], ("Vídeos".to_string(), 1000));
    }

    #[test]
    fn min_age_protects_recent_files() {
        let dir = std::env::temp_dir().join(format!("bc-age-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("fresh"), b"x").unwrap();
        let c = Category { id: "t", name: "", description: "", roots: vec![dir.clone()], exclude: vec![], min_age: Some(DAY) };
        let mut n = 0;
        walk_category(&c, |_, _| n += 1);
        let c2 = Category { min_age: None, ..c };
        let mut m = 0;
        walk_category(&c2, |_, _| m += 1);
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!((n, m), (0, 1));
    }

    #[cfg(unix)]
    #[test]
    fn never_follows_symlinks_out_of_root() {
        let base = std::env::temp_dir().join(format!("bc-link-{}", std::process::id()));
        let (root, outside) = (base.join("root"), base.join("outside"));
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("precious"), b"keep").unwrap();
        std::os::unix::fs::symlink(&outside, root.join("dir-link")).unwrap();
        std::os::unix::fs::symlink(outside.join("precious"), root.join("file-link")).unwrap();
        let c = Category { id: "t", name: "", description: "", roots: vec![root], exclude: vec![], min_age: None };
        let mut seen = Vec::new();
        walk_category(&c, |p, _| seen.push(p.to_path_buf()));
        let r = std::panic::catch_unwind(|| assert!(seen.is_empty(), "{seen:?}"));
        fs::remove_dir_all(&base).unwrap();
        r.unwrap();
    }
}
