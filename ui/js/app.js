import { invoke, $, $$, esc, bytes, rate, pct, int, duration, ring, Series, drawChart, toast, optimize, icon, hydrateIcons } from "./common.js";

hydrateIcons();

/* ---------------- Navigation ---------------- */
let current = "dashboard";
const onShow = {};
function show(view) {
  current = view;
  $$(".nav button").forEach((b) => b.classList.toggle("active", b.dataset.view === view));
  $$(".view").forEach((v) => v.classList.toggle("active", v.id === `view-${view}`));
  onShow[view]?.();
}
$$(".nav button").forEach((b) => b.addEventListener("click", () => show(b.dataset.view)));

/* ---------------- Modal ---------------- */
function confirmModal(title, text, okLabel = "Confirmar") {
  $("#modal-title").textContent = title;
  $("#modal-text").textContent = text;
  $("#modal-ok").textContent = okLabel;
  $("#modal").classList.add("open");
  return new Promise((resolve) => {
    const done = (v) => { $("#modal").classList.remove("open"); $("#modal-ok").onclick = $("#modal-cancel").onclick = null; resolve(v); };
    $("#modal-ok").onclick = () => done(true);
    $("#modal-cancel").onclick = () => done(false);
  });
}

/* ---------------- Live telemetry ---------------- */
const S = { cpu: new Series(60), ram: new Series(60), gpu: new Series(60), rx: new Series(60), tx: new Series(60) };
const dashRing = ring(150, 13, "#a78bfa");
$("#dash-ring").append(dashRing);
const memRing = ring(190, 15, "#a78bfa");
$("#mem-ring").append(memRing);
let live = null;
let ramPeak = 0;

async function tick() {
  try {
    live = await invoke("live_stats");
  } catch (e) {
    console.error(e);
    return;
  }
  const l = live;
  const ramP = (l.mem_used / l.mem_total) * 100;
  const gpu = l.gpus[0];
  S.cpu.push(l.cpu);
  S.ram.push(ramP);
  S.gpu.push(gpu?.usage ?? 0);
  S.rx.push(l.net_rx);
  S.tx.push(l.net_tx);
  ramPeak = Math.max(ramPeak, ramP);

  // Footer
  $("#foot-ram").textContent = pct(ramP);
  $("#foot-ram-bar").style.width = `${ramP}%`;
  $("#foot-uptime").textContent = duration(l.uptime);

  if (current === "dashboard") renderDashboard(l, ramP, gpu);
  if (current === "memory") renderMemory(l, ramP);
  if (current === "system") renderSystemLive(l);
}

function renderDashboard(l, ramP, gpu) {
  dashRing.set(ramP, pct(ramP), "RAM em uso");
  const [title, text] =
    ramP < 60 ? ["Seu sistema está saudável", "A memória está com folga. Otimize sempre que notar lentidão."]
    : ramP < 80 ? ["Uso de memória moderado", "Otimizar pode liberar cache e deixar os programas mais ágeis."]
    : ["Memória quase cheia", "Recomendamos otimizar agora para evitar travamentos e uso de swap."];
  $("#dash-title").textContent = title;
  $("#dash-text").textContent = text;
  $("#dash-used").textContent = bytes(l.mem_used);
  $("#dash-free").textContent = bytes(l.mem_available);
  $("#dash-total").textContent = bytes(l.mem_total);

  $("#cpu-val").innerHTML = `${l.cpu.toFixed(0)}<small>%</small>`;
  $("#cpu-freq").textContent = l.freq_mhz ? `${(l.freq_mhz / 1000).toFixed(2).replace(".", ",")} GHz` : "";
  pill($("#cpu-temp-pill"), l.cpu_temp);
  $("#ram-val").innerHTML = `${ramP.toFixed(0)}<small>%</small>`;
  $("#ram-sub").textContent = `${bytes(l.mem_used)} de ${bytes(l.mem_total)}`;
  $("#swap-pill").textContent = l.swap_total ? `Swap ${pct((l.swap_used / l.swap_total) * 100)}` : "Sem swap";

  if (gpu) {
    $("#gpu-val").innerHTML = gpu.usage != null ? `${gpu.usage.toFixed(0)}<small>%</small>` : `<small>sem leitura</small>`;
    $("#gpu-name").textContent = gpu.name;
    $("#gpu-mem").textContent = gpu.mem_total ? `${bytes(gpu.mem_used)} / ${bytes(gpu.mem_total, 0)}` : "";
    pill($("#gpu-temp-pill"), gpu.temp);
  } else {
    $("#gpu-val").innerHTML = `<small>não detectada</small>`;
  }
  $("#net-rx").textContent = rate(l.net_rx);
  $("#net-tx").textContent = rate(l.net_tx);

  drawChart($("#cpu-spark"), [{ s: S.cpu, color: "--cpu" }], { grid: false });
  drawChart($("#ram-spark"), [{ s: S.ram, color: "--ram" }], { grid: false });
  drawChart($("#gpu-spark"), [{ s: S.gpu, color: "--gpu" }], { grid: false });
  drawChart($("#usage-chart"), [{ s: S.ram, color: "--ram" }, { s: S.gpu, color: "--gpu" }, { s: S.cpu, color: "--cpu" }]);
  drawChart($("#net-chart"), [{ s: S.rx, color: "--rx" }, { s: S.tx, color: "--tx" }], {
    max: () => Math.max(1024, ...S.rx.data, ...S.tx.data) * 1.15,
  });
}

function pill(el, temp) {
  if (temp == null) { el.textContent = "—"; el.className = "pill num"; return; }
  el.textContent = `${Math.round(temp)} °C`;
  el.className = `pill num ${temp >= 85 ? "bad" : temp >= 70 ? "warn" : "ok"}`;
}

function renderMemory(l, ramP) {
  memRing.set(ramP, pct(ramP), bytes(l.mem_used));
  $("#mem-used").textContent = bytes(l.mem_used);
  $("#mem-avail").textContent = bytes(l.mem_available);
  $("#mem-total").textContent = bytes(l.mem_total);
  $("#mem-swap").textContent = l.swap_total ? `${bytes(l.swap_used)} de ${bytes(l.swap_total)}` : "Desativado";
  $("#mem-peak").textContent = `Pico: ${pct(ramPeak)}`;
  drawChart($("#mem-chart"), [{ s: S.ram, color: "--ram" }]);
}

/* ---------------- Optimize ---------------- */
async function runOptimize(btn) {
  try {
    const r = await optimize(btn);
    const msg = r.freed > 0 ? `${bytes(r.freed)} de memória liberados` : "A memória já estava otimizada";
    toast("Otimização concluída", msg, "ok");
    $("#dash-result").textContent = `✓ ${msg}`;
    $("#mem-log").innerHTML = `
      <div style="color:var(--ok);font-weight:600;margin-bottom:4px">✓ ${esc(msg)}</div>
      <div>Disponível antes: <b class="num">${bytes(r.before_available)}</b> → depois: <b class="num">${bytes(r.after_available)}</b></div>
      ${r.steps.map((s) => `<div>• ${esc(s)}</div>`).join("")}`;
    loadMemProcs();
  } catch (e) {
    toast("Não foi possível otimizar", String(e), "err");
  }
}
$("#dash-optimize").onclick = (e) => runOptimize(e.currentTarget);
$("#mem-optimize").onclick = (e) => runOptimize(e.currentTarget);

/* ---------------- Memory: top processes ---------------- */
async function killProc(p, after) {
  const ok = await confirmModal(`Finalizar “${p.name}”?`, `O processo ${p.pid} será encerrado imediatamente. Alterações não salvas nesse programa serão perdidas.`, "Finalizar");
  if (!ok) return;
  try {
    await invoke("kill_process", { pid: p.pid });
    toast("Processo finalizado", p.name, "ok");
    setTimeout(after, 400);
  } catch (e) {
    toast("Falha ao finalizar", String(e), "err");
  }
}

async function loadMemProcs() {
  const list = await invoke("processes", { limit: 12 });
  const max = list[0]?.memory || 1;
  const box = $("#mem-procs");
  box.innerHTML = "";
  for (const p of list) {
    const row = document.createElement("div");
    row.className = "list-row";
    row.style.gridTemplateColumns = "1fr 200px 90px 90px";
    row.innerHTML = `
      <div style="min-width:0"><div class="name">${esc(p.name)}</div><div class="path">PID ${p.pid}${p.exe ? " · " + esc(p.exe) : ""}</div></div>
      <div class="bar"><i style="width:${(p.memory / max) * 100}%;background:var(--ram)"></i></div>
      <div class="r num">${bytes(p.memory)}</div>
      <div class="r"><button class="btn sm danger">Finalizar</button></div>`;
    row.querySelector("button").onclick = () => killProc(p, loadMemProcs);
    box.append(row);
  }
}
$("#mem-procs-refresh").onclick = loadMemProcs;
onShow.memory = () => { if (live) renderMemory(live, (live.mem_used / live.mem_total) * 100); loadMemProcs(); };

/* ---------------- Disks ---------------- */
let disks = [];
async function loadDisks() {
  disks = await invoke("disks");
  const sys = disks.find((d) => d.mount === "/" || /^[A-Z]:\\?$/i.test(d.mount)) || disks[0];
  if (sys) {
    const used = sys.total - sys.available, p = (used / sys.total) * 100;
    $("#disk-val").innerHTML = `${p.toFixed(0)}<small>%</small>`;
    $("#disk-bar").style.width = `${p}%`;
    $("#disk-sub").textContent = `${bytes(sys.available)} livres de ${bytes(sys.total)}`;
    $("#disk-pill").textContent = `${sys.kind} · ${sys.mount}`;
  }
  $("#disk-cards").innerHTML = disks
    .map((d) => {
      const used = d.total - d.available, p = (used / d.total) * 100;
      const color = p > 90 ? "var(--danger)" : p > 75 ? "var(--warn)" : "var(--grad)";
      return `<div class="card disk-card">
        <div class="top"><b>${esc(d.mount)}</b><span class="pill">${esc(d.kind)} · ${esc(d.fs)}</span></div>
        <div class="bar"><i style="width:${p}%;background:${color}"></i></div>
        <div class="meta num"><span>${bytes(used)} usados</span><span>${bytes(d.available)} livres · ${bytes(d.total, 0)}</span></div>
      </div>`;
    })
    .join("");
}

/* ---------------- Junk cleaner ---------------- */
let junk = [];
const selected = new Set();

function renderJunk() {
  const box = $("#junk-list");
  if (!junk.length) {
    box.innerHTML = `<div class="empty">${icon("check")}<div>Nenhum arquivo inútil encontrado. Tudo limpo!</div></div>`;
  } else {
    box.innerHTML = "";
    for (const c of junk) {
      const row = document.createElement("div");
      row.className = `list-row junk-row ${selected.has(c.id) ? "selected" : ""}`;
      row.innerHTML = `
        <div class="check">${icon("check")}</div>
        <div style="min-width:0"><div class="name">${esc(c.name)}</div><div class="path" title="${esc(c.paths.join("\n"))}">${esc(c.description)}</div></div>
        <div class="muted num" style="font-size:12px">${int(c.files)} arquivos</div>
        <div class="r num" style="font-weight:600;min-width:90px">${bytes(c.size)}</div>`;
      row.onclick = () => { selected.has(c.id) ? selected.delete(c.id) : selected.add(c.id); renderJunk(); };
      box.append(row);
    }
  }
  const total = junk.filter((c) => selected.has(c.id)).reduce((a, c) => a + c.size, 0);
  $("#junk-selected").textContent = bytes(total);
  $("#junk-clean").disabled = !selected.size;
  $("#junk-found").textContent = junk.length ? `${bytes(junk.reduce((a, c) => a + c.size, 0))} encontrados em ${junk.length} categorias` : "";
}

async function scanJunk() {
  const btn = $("#junk-scan");
  btn.disabled = true;
  btn.innerHTML = `<span class="spinner"></span> Escaneando…`;
  $("#junk-list").innerHTML = `<div class="empty"><span class="spinner" style="margin:0 auto 10px;display:block"></span>Procurando arquivos inúteis…</div>`;
  try {
    junk = await invoke("scan_junk");
    selected.clear();
    // Trash is opt-in: the user may still want to restore something.
    junk.filter((c) => !["trash", "recycle_bin"].includes(c.id) && c.size > 0).forEach((c) => selected.add(c.id));
    renderJunk();
  } catch (e) {
    toast("Falha ao escanear", String(e), "err");
  } finally {
    btn.disabled = false;
    btn.innerHTML = `${icon("search")}Escanear novamente`;
  }
}

$("#junk-scan").onclick = scanJunk;
$("#junk-clean").onclick = async () => {
  const items = junk.filter((c) => selected.has(c.id));
  const size = items.reduce((a, c) => a + c.size, 0);
  const ok = await confirmModal("Limpar arquivos selecionados?", `${bytes(size)} em ${items.length} categorias serão excluídos permanentemente.`, "Limpar");
  if (!ok) return;
  const btn = $("#junk-clean");
  btn.disabled = true;
  btn.innerHTML = `<span class="spinner"></span> Limpando…`;
  try {
    const r = await invoke("clean_junk", { ids: [...selected] });
    toast("Limpeza concluída", `${bytes(r.freed)} liberados · ${int(r.files)} arquivos removidos${r.failed ? ` · ${int(r.failed)} em uso ou protegidos` : ""}`, "ok");
  } catch (e) {
    toast("Falha na limpeza", String(e), "err");
  } finally {
    btn.innerHTML = `${icon("broom")}Limpar selecionados`;
    loadDisks();
    scanJunk();
  }
};
let scannedOnce = false;
onShow.cleaner = () => { loadDisks(); if (!scannedOnce) { scannedOnce = true; scanJunk(); } };

/* ---------------- Analyzer ---------------- */
const STACK_COLORS = ["#22d3ee", "#6366f1", "#a78bfa", "#34d399", "#fbbf24", "#f472b6", "#60a5fa", "#fb923c"];
let anHistory = [];

async function analyze(path, push = true) {
  const btn = $("#an-run");
  btn.disabled = true;
  btn.innerHTML = `<span class="spinner"></span> Analisando…`;
  $("#an-result").innerHTML = `<div class="card empty"><span class="spinner" style="margin:0 auto 10px;display:block"></span>Calculando tamanhos… pastas grandes podem levar alguns segundos.</div>`;
  try {
    const a = await invoke("analyze_folder", { path: path || null });
    $("#an-path").value = a.path;
    if (push) anHistory.push(a.path);
    renderAnalysis(a);
  } catch (e) {
    $("#an-result").innerHTML = `<div class="card empty">${esc(e)}</div>`;
  } finally {
    btn.disabled = false;
    btn.innerHTML = `${icon("search")}Analisar`;
  }
}

function sizeRow(e, total, color) {
  const row = document.createElement("div");
  row.className = `list-row size-row ${e.is_dir ? "dir" : ""}`;
  row.innerHTML = `
    <div class="ico" ${color ? `style="color:${color}"` : ""}>${icon(e.is_dir ? "folder" : "file")}</div>
    <div style="min-width:0"><div class="name" title="${esc(e.path)}">${esc(e.name)}</div>
      <div class="path">${e.is_dir ? `${int(e.files)} arquivos` : esc(e.path)}</div></div>
    <div class="bar"><i style="width:${total ? (e.size / total) * 100 : 0}%;${color ? `background:${color}` : ""}"></i></div>
    <div class="r num" style="font-weight:600">${bytes(e.size)}</div>
    <button class="icon-btn" title="Abrir no gerenciador de arquivos">${icon("external")}</button>`;
  if (e.is_dir) row.querySelector(".name").onclick = () => analyze(e.path);
  row.querySelector("button").onclick = () => invoke("reveal_path", { path: e.path }).catch((err) => toast("Erro", String(err), "err"));
  return row;
}

function renderAnalysis(a) {
  const top = a.children.slice(0, 8);
  const rest = a.total - top.reduce((s, c) => s + c.size, 0);
  const box = $("#an-result");
  box.innerHTML = `
    <div class="crumbs" id="an-crumbs"></div>
    <div class="card">
      <div class="card-head"><h3>${icon("pie")}${esc(a.path)}</h3><span class="tag num">${bytes(a.total)} · ${int(a.files)} arquivos</span></div>
      <div class="stack">${top.map((c, i) => `<div title="${esc(c.name)} — ${bytes(c.size)}" style="flex:${c.size || 0.0001};background:${STACK_COLORS[i]}"></div>`).join("")}
        ${rest > 0 ? `<div title="Outros — ${bytes(rest)}" style="flex:${rest};background:var(--border-2)"></div>` : ""}</div>
    </div>
    <div class="grid g2 mt">
      <div class="card"><div class="card-head"><h3>${icon("folder")}Conteúdo da pasta</h3><span class="tag">clique numa pasta para abrir</span></div><div class="list" id="an-children"></div></div>
      <div class="card"><div class="card-head"><h3>${icon("file")}Maiores arquivos</h3></div><div class="list" id="an-largest"></div></div>
    </div>
    <div class="card mt"><div class="card-head"><h3>${icon("pie")}Por tipo de arquivo</h3></div><div class="list" id="an-types"></div></div>`;

  // Breadcrumbs back through drill-down history
  const crumbs = $("#an-crumbs");
  anHistory.forEach((p, i) => {
    const b = document.createElement("button");
    b.textContent = i === 0 ? p : p.split(/[\\/]/).filter(Boolean).pop();
    b.onclick = () => { anHistory = anHistory.slice(0, i + 1); analyze(p, false); };
    crumbs.append(b);
    if (i < anHistory.length - 1) crumbs.append(Object.assign(document.createElement("span"), { textContent: "›" }));
  });

  const kids = $("#an-children");
  a.children.slice(0, 40).forEach((c, i) => kids.append(sizeRow(c, a.total, STACK_COLORS[i])));
  if (!a.children.length) kids.innerHTML = `<div class="empty">Pasta vazia</div>`;
  const big = $("#an-largest");
  const maxFile = a.largest[0]?.size || 1;
  a.largest.slice(0, 40).forEach((f) => big.append(sizeRow(f, maxFile)));
  $("#an-types").innerHTML = a.by_type
    .map(([name, size], i) => `<div class="list-row" style="grid-template-columns:200px 1fr 90px">
      <div class="name">${esc(name)}</div>
      <div class="bar"><i style="width:${a.total ? (size / a.total) * 100 : 0}%;background:${STACK_COLORS[i % STACK_COLORS.length]}"></i></div>
      <div class="r num" style="font-weight:600">${bytes(size)}</div></div>`)
    .join("");
}

$("#an-run").onclick = () => { anHistory = []; analyze($("#an-path").value.trim()); };
$("#an-path").addEventListener("keydown", (e) => { if (e.key === "Enter") $("#an-run").click(); });
$("#an-pick").onclick = async () => {
  const dir = await invoke("plugin:dialog|open", { options: { directory: true, title: "Escolha a pasta para analisar" } }).catch(() => null);
  if (dir) { $("#an-path").value = dir; anHistory = []; analyze(dir); }
};

/* ---------------- Processes ---------------- */
let procs = [];
let sortKey = "memory", sortDir = -1, procTimer = null;

function renderProcs() {
  const q = $("#proc-filter").value.trim().toLowerCase();
  const rows = procs
    .filter((p) => !q || p.name.toLowerCase().includes(q) || String(p.pid).includes(q))
    .sort((a, b) => (a[sortKey] > b[sortKey] ? 1 : a[sortKey] < b[sortKey] ? -1 : 0) * sortDir);
  const body = $("#proc-body");
  body.innerHTML = "";
  for (const p of rows) {
    const tr = document.createElement("tr");
    tr.innerHTML = `
      <td class="name-cell" title="${esc(p.exe || p.name)}"><b style="font-weight:550">${esc(p.name)}</b></td>
      <td class="r num muted">${p.pid}</td>
      <td class="r num">${pct(p.cpu, 1)}</td>
      <td class="r num" style="font-weight:600">${bytes(p.memory)}</td>
      <td class="r"><button class="btn sm danger">Finalizar</button></td>`;
    tr.querySelector("button").onclick = () => killProc(p, loadProcs);
    body.append(tr);
  }
  $("#proc-sub").textContent = `${int(procs.length)} processos em execução`;
}

async function loadProcs() {
  procs = await invoke("processes", { limit: 1000 });
  renderProcs();
}
$$("th[data-sort]").forEach((th) => (th.onclick = () => {
  const k = th.dataset.sort;
  sortDir = sortKey === k ? -sortDir : k === "name" ? 1 : -1;
  sortKey = k;
  $$("th[data-sort]").forEach((t) => { t.classList.toggle("sorted", t === th); t.textContent = t.textContent.replace(/ [↑↓]$/, ""); });
  th.textContent += sortDir > 0 ? " ↑" : " ↓";
  renderProcs();
}));
$("#proc-filter").addEventListener("input", renderProcs);
$("#proc-refresh").onclick = loadProcs;
onShow.processes = () => {
  loadProcs();
  clearInterval(procTimer);
  procTimer = setInterval(() => (current === "processes" ? loadProcs() : clearInterval(procTimer)), 4000);
};

/* ---------------- System info ---------------- */
let sysInfo = null;
const kv = (pairs) => `<dl class="kv">${pairs.filter(([, v]) => v != null && v !== "").map(([k, v]) => `<dt>${esc(k)}</dt><dd class="num selectable" title="${esc(v)}">${esc(v)}</dd>`).join("")}</dl>`;
const card = (ic, title, body, extra = "") => `<div class="card ${extra}"><div class="card-head"><h3>${icon(ic)}${esc(title)}</h3></div>${body}</div>`;

async function loadSystem() {
  $("#sys-body").innerHTML = `<div class="card empty"><span class="spinner" style="margin:auto;display:block"></span></div>`;
  sysInfo = await invoke("system_info");
  const s = sysInfo;
  const boot = s.boot_time ? new Date(s.boot_time * 1000).toLocaleString("pt-BR") : null;
  const html = [];
  html.push(`<div class="grid g2">`);
  html.push(card("os", "Sistema operacional", kv([
    ["Sistema", s.os_name], ["Versão", s.os_version], ["Kernel", s.kernel], ["Nome do computador", s.hostname],
    ["Arquitetura", s.cpu.arch], ["Iniciado em", boot],
  ])));
  html.push(card("board", "Computador e placa-mãe", kv([
    ["Fabricante", s.product_vendor], ["Modelo", s.product_name],
    ["Placa-mãe", [s.board_vendor, s.board_name].filter(Boolean).join(" ") || null],
    ["Memória instalada", bytes(s.mem_total)], ["Swap / paginação", s.swap_total ? bytes(s.swap_total) : "Desativado"],
  ])));
  html.push(`</div>`);
  html.push(`<div class="grid g2 mt">`);
  html.push(card("cpu", "Processador", kv([
    ["Modelo", s.cpu.brand], ["Fabricante", s.cpu.vendor], ["Núcleos físicos", s.cpu.physical_cores],
    ["Threads (lógicos)", s.cpu.logical_cores], ["Frequência máx.", s.cpu.max_freq_mhz ? `${(s.cpu.max_freq_mhz / 1000).toFixed(2).replace(".", ",")} GHz` : null],
  ]) + `<div class="card-head mt" style="margin-bottom:10px"><h3>Uso por núcleo</h3><span class="tag num" id="sys-cpu-total"></span></div><div class="cores" id="sys-cores"></div>`));
  html.push(`<div class="card"><div class="card-head"><h3>${icon("gpu")}Placa(s) de vídeo</h3>${s.nvidia_driver ? `<span class="tag">Driver NVIDIA ${esc(s.nvidia_driver)}</span>` : ""}</div><div id="sys-gpus"></div></div>`);
  html.push(`</div>`);

  html.push(card("disk", "Armazenamento", `<div class="list">${s.disks.map((d) => {
    const used = d.total - d.available;
    return `<div class="list-row" style="grid-template-columns:1.2fr 2fr 1fr">
      <div style="min-width:0"><div class="name">${esc(d.mount)}</div><div class="path">${esc(d.name)} · ${esc(d.fs)} · ${esc(d.kind)}${d.removable ? " · removível" : ""}</div></div>
      <div class="bar"><i style="width:${(used / d.total) * 100}%"></i></div>
      <div class="r num">${bytes(used)} / ${bytes(d.total)}</div></div>`;
  }).join("")}</div>`, "mt"));

  html.push(`<div class="grid g2 mt">`);
  html.push(card("net", "Adaptadores de rede", `<div class="list">${s.networks.map((n) => `
    <div class="list-row" style="grid-template-columns:1fr auto">
      <div style="min-width:0"><div class="name">${esc(n.name)}</div><div class="path selectable">${esc(n.mac)}${n.ips.length ? " · " + esc(n.ips.join(", ")) : ""}</div></div>
      <div class="r num muted" style="font-size:12px">↓ ${bytes(n.rx_total)}<br/>↑ ${bytes(n.tx_total)}</div>
    </div>`).join("") || `<div class="empty">Nenhum adaptador</div>`}</div>`));
  html.push(card("battery", "Bateria", s.batteries.length ? s.batteries.map((b) => kv([
    ["Carga", pct(b.percent)], ["Estado", translateState(b.state)], ["Saúde", pct(b.health)], ["Ciclos", b.cycles],
    ["Tecnologia", b.technology], ["Fabricante / modelo", [b.vendor, b.model].filter(Boolean).join(" ") || null],
    ["Consumo", b.power_w ? `${b.power_w.toFixed(1)} W` : null],
    ["Tempo restante", b.time_to_empty_s ? duration(b.time_to_empty_s) : null],
    ["Tempo até carregar", b.time_to_full_s ? duration(b.time_to_full_s) : null],
  ])).join("<hr style='border:0;border-top:1px solid var(--border);margin:12px 0'/>") : `<div class="empty">Nenhuma bateria detectada (desktop)</div>`));
  html.push(`</div>`);

  const sensors = s.sensors.filter((x) => x.temp != null && x.temp > 0);
  html.push(card("thermo", "Sensores de temperatura", sensors.length
    ? `<div class="sensor-grid">${sensors.map((x) => `<div class="sensor"><span title="${esc(x.label)}">${esc(x.label)}</span><span class="pill num ${x.temp >= 85 ? "bad" : x.temp >= 70 ? "warn" : "ok"}">${Math.round(x.temp)} °C</span></div>`).join("")}</div>`
    : `<div class="empty">Sensores não disponíveis neste sistema${navigator.userAgent.includes("Windows") ? " (o Windows exige privilégios de administrador para ler sensores)" : ""}.</div>`, "mt"));

  $("#sys-body").innerHTML = html.join("");
  if (live) renderSystemLive(live);
}

function translateState(s) {
  return ({ charging: "Carregando", discharging: "Descarregando", full: "Carregada", empty: "Vazia", unknown: "Desconhecido" })[String(s).toLowerCase()] || s;
}

function renderSystemLive(l) {
  const cores = $("#sys-cores");
  if (!cores) return;
  if (cores.children.length !== l.cores.length) {
    cores.innerHTML = l.cores.map((_, i) => `<div class="core"><i></i><span>#${i}</span><b class="num">—</b></div>`).join("");
  }
  l.cores.forEach((u, i) => {
    const c = cores.children[i];
    c.querySelector("i").style.height = `${u}%`;
    c.querySelector("b").textContent = `${u.toFixed(0)}%`;
  });
  $("#sys-cpu-total").textContent = `${pct(l.cpu)}${l.cpu_temp ? ` · ${Math.round(l.cpu_temp)} °C` : ""}`;
  $("#sys-gpus").innerHTML = l.gpus.length
    ? l.gpus.map((g) => `<div style="margin-bottom:14px">
        <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:10px"><b>${esc(g.name)}</b><span class="pill">${esc(g.vendor)}</span></div>
        ${kv([
          ["Uso", g.usage != null ? pct(g.usage) : null],
          ["Memória de vídeo", g.mem_total ? `${bytes(g.mem_used)} / ${bytes(g.mem_total)}` : null],
          ["Temperatura", g.temp != null ? `${g.temp} °C` : null],
          ["Consumo", g.power_w != null ? `${g.power_w.toFixed(1)} W` : null],
          ["Clock", g.clock_mhz ? `${g.clock_mhz} MHz` : null],
          ["Ventoinha", g.fan != null ? `${g.fan}%` : null],
        ])}
        ${g.usage != null ? `<div class="bar" style="margin-top:10px"><i style="width:${g.usage}%;background:var(--gpu)"></i></div>` : ""}
      </div>`).join("")
    : `<div class="empty">Nenhuma GPU detectada</div>`;
}

$("#sys-refresh").onclick = loadSystem;
onShow.system = () => { if (!sysInfo) loadSystem(); else if (live) renderSystemLive(live); };
onShow.dashboard = () => { if (live) tick(); };

/* ---------------- Boot ---------------- */
invoke("system_info").then((s) => {
  sysInfo = null; // full render happens lazily in the System view
  $("#cpu-name").textContent = s.cpu.brand;
  $("#dash-sub").textContent = `${s.os_version || s.os_name} · ${s.hostname}`;
});
loadDisks();
setInterval(loadDisks, 60000);
tick();
setInterval(tick, 1000);
window.addEventListener("resize", () => live && tick());
