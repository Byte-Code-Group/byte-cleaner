//! RAM optimization and process management.

use serde::Serialize;
use std::time::Duration;
use sysinfo::{MemoryRefreshKind, Pid, ProcessRefreshKind, ProcessesToUpdate, RefreshKind, System, UpdateKind};

#[derive(Serialize)]
pub struct OptimizeResult {
    pub before_available: u64,
    pub after_available: u64,
    pub freed: u64,
    pub steps: Vec<String>,
}

#[derive(Serialize)]
pub struct ProcInfo {
    pub pid: u32,
    pub name: String,
    pub memory: u64,
    pub cpu: f32,
    pub exe: Option<String>,
}

fn available() -> u64 {
    let mut s = System::new_with_specifics(RefreshKind::nothing().with_memory(MemoryRefreshKind::nothing().with_ram()))
        .expect("sysinfo");
    s.refresh_memory();
    s.available_memory()
}

pub fn optimize() -> Result<OptimizeResult, String> {
    let before = available();
    let steps = platform::optimize()?;
    std::thread::sleep(Duration::from_millis(700));
    let after = available();
    Ok(OptimizeResult { before_available: before, after_available: after, freed: after.saturating_sub(before), steps })
}

pub fn processes(limit: usize) -> Vec<ProcInfo> {
    let mut s = System::new().expect("sysinfo");
    let kind = ProcessRefreshKind::nothing().with_memory().with_cpu().with_exe(UpdateKind::OnlyIfNotSet);
    s.refresh_processes_specifics(ProcessesToUpdate::All, true, kind);
    // CPU usage needs two samples.
    std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
    s.refresh_processes_specifics(ProcessesToUpdate::All, true, kind);
    let ncpu = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) as f32;
    let mut v: Vec<ProcInfo> = s
        .processes()
        .values()
        // Skip Linux kernel threads (they share the parent's memory).
        .filter(|p| p.thread_kind().is_none())
        .map(|p| ProcInfo {
            pid: p.pid().as_u32(),
            name: p.name().to_string_lossy().to_string(),
            memory: p.memory(),
            cpu: p.cpu_usage() / ncpu,
            exe: p.exe().map(|e| e.to_string_lossy().to_string()),
        })
        .collect();
    v.sort_by(|a, b| b.memory.cmp(&a.memory));
    v.truncate(limit);
    v
}

pub fn kill(pid: u32) -> Result<(), String> {
    if pid == std::process::id() {
        return Err("Não é possível finalizar o próprio Byte Cleaner.".into());
    }
    let mut s = System::new().expect("sysinfo");
    let pid = Pid::from_u32(pid);
    s.refresh_processes(ProcessesToUpdate::Some(&[pid]), true);
    let p = s.process(pid).ok_or("Processo não encontrado.")?;
    if p.kill() {
        Ok(())
    } else {
        Err("Sem permissão para finalizar este processo.".into())
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use std::process::Command;

    const SCRIPT: &str = "sync; echo 3 > /proc/sys/vm/drop_caches; echo 1 > /proc/sys/vm/compact_memory";

    pub fn optimize() -> Result<Vec<String>, String> {
        let is_root = unsafe { libc_geteuid() } == 0;
        let out = if is_root {
            Command::new("sh").args(["-c", SCRIPT]).output()
        } else {
            // pkexec shows the graphical polkit password prompt.
            Command::new("pkexec").args(["sh", "-c", SCRIPT]).output()
        }
        .map_err(|e| format!("Falha ao executar pkexec: {e}"))?;
        match out.status.code() {
            Some(0) => Ok(vec![
                "Buffers gravados em disco (sync)".into(),
                "Page cache, dentries e inodes liberados".into(),
                "Memória compactada".into(),
            ]),
            Some(126) | Some(127) => Err("Autorização negada ou cancelada.".into()),
            _ => Err(format!("Falha na otimização: {}", String::from_utf8_lossy(&out.stderr).trim())),
        }
    }

    extern "C" {
        #[link_name = "geteuid"]
        fn libc_geteuid() -> u32;
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use std::process::Command;
    pub fn optimize() -> Result<Vec<String>, String> {
        let out = Command::new("osascript")
            .args(["-e", "do shell script \"purge\" with administrator privileges"])
            .output()
            .map_err(|e| e.to_string())?;
        if out.status.success() {
            Ok(vec!["Cache de disco inativo liberado (purge)".into()])
        } else {
            Err("Autorização negada ou cancelada.".into())
        }
    }
}

#[cfg(windows)]
mod platform {
    use std::ffi::c_void;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, LUID};
    use windows_sys::Win32::Security::{
        AdjustTokenPrivileges, LookupPrivilegeValueW, LUID_AND_ATTRIBUTES, SE_PRIVILEGE_ENABLED, TOKEN_ADJUST_PRIVILEGES,
        TOKEN_PRIVILEGES, TOKEN_QUERY,
    };
    use windows_sys::Win32::System::ProcessStatus::{EmptyWorkingSet, EnumProcesses};
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA,
    };

    #[link(name = "ntdll")]
    extern "system" {
        fn NtSetSystemInformation(class: i32, info: *const c_void, len: u32) -> i32;
    }
    const SYSTEM_MEMORY_LIST_INFORMATION: i32 = 80;
    const MEMORY_FLUSH_MODIFIED_LIST: u32 = 3;
    const MEMORY_PURGE_STANDBY_LIST: u32 = 4;
    const MEMORY_PURGE_LOW_PRIORITY_STANDBY_LIST: u32 = 5;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    fn enable_privilege(name: &str) -> bool {
        unsafe {
            let mut token: HANDLE = std::ptr::null_mut();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut token) == 0 {
                return false;
            }
            let mut luid = LUID { LowPart: 0, HighPart: 0 };
            let ok = LookupPrivilegeValueW(std::ptr::null(), wide(name).as_ptr(), &mut luid) != 0 && {
                let tp = TOKEN_PRIVILEGES {
                    PrivilegeCount: 1,
                    Privileges: [LUID_AND_ATTRIBUTES { Luid: luid, Attributes: SE_PRIVILEGE_ENABLED }],
                };
                AdjustTokenPrivileges(token, 0, &tp, 0, std::ptr::null_mut(), std::ptr::null_mut()) != 0
                    && windows_sys::Win32::Foundation::GetLastError() == 0
            };
            CloseHandle(token);
            ok
        }
    }

    fn mem_list(cmd: u32) -> bool {
        unsafe { NtSetSystemInformation(SYSTEM_MEMORY_LIST_INFORMATION, &cmd as *const u32 as *const c_void, 4) >= 0 }
    }

    pub fn optimize() -> Result<Vec<String>, String> {
        let mut steps = Vec::new();
        enable_privilege("SeDebugPrivilege");

        // 1. Trim the working set of every process we can open.
        let mut pids = vec![0u32; 4096];
        let mut needed = 0u32;
        let (mut ok, mut total) = (0u32, 0u32);
        unsafe {
            if EnumProcesses(pids.as_mut_ptr(), (pids.len() * 4) as u32, &mut needed) != 0 {
                for &pid in &pids[..(needed as usize / 4)] {
                    if pid == 0 {
                        continue;
                    }
                    total += 1;
                    let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SET_QUOTA, 0, pid);
                    if !h.is_null() {
                        if EmptyWorkingSet(h) != 0 {
                            ok += 1;
                        }
                        CloseHandle(h);
                    }
                }
            }
        }
        steps.push(format!("Working set reduzido em {ok} de {total} processos"));

        // 2. Flush modified pages and purge the standby list (requires administrator).
        if enable_privilege("SeProfileSingleProcessPrivilege") {
            if mem_list(MEMORY_FLUSH_MODIFIED_LIST) {
                steps.push("Lista de páginas modificadas gravada".into());
            }
            if mem_list(MEMORY_PURGE_LOW_PRIORITY_STANDBY_LIST) {
                steps.push("Lista standby de baixa prioridade limpa".into());
            }
            if mem_list(MEMORY_PURGE_STANDBY_LIST) {
                steps.push("Lista standby (cache) limpa".into());
            }
        } else {
            steps.push("Execute como administrador para limpar a lista standby".into());
        }
        Ok(steps)
    }
}
