import { invoke, listen, $, bytes, rate, ring, Series, drawChart, optimize, hydrateIcons } from "./common.js";

hydrateIcons();
const rCpu = ring(86, 8, "#22d3ee"), rRam = ring(86, 8, "#a78bfa"), rGpu = ring(86, 8, "#34d399");
$("#r-cpu").append(rCpu);
$("#r-ram").append(rRam);
$("#r-gpu").append(rGpu);
const ram = new Series(40), cpu = new Series(40);
let sysDisk = null;

async function loadDisk() {
  const disks = await invoke("disks");
  sysDisk = disks.find((d) => d.mount === "/" || /^[A-Z]:\\?$/i.test(d.mount)) || disks[0];
  if (sysDisk) $("#m-disk").textContent = `${bytes(sysDisk.available)} livres`;
}

async function tick() {
  if (document.hidden) return;
  const l = await invoke("live_stats");
  const ramP = (l.mem_used / l.mem_total) * 100;
  const g = l.gpus[0];
  rCpu.set(l.cpu);
  rRam.set(ramP);
  g?.usage != null ? rGpu.set(g.usage) : rGpu.set(0, "—");
  ram.push(ramP);
  cpu.push(l.cpu);
  $("#m-ram").textContent = `${bytes(l.mem_used)} / ${bytes(l.mem_total)}`;
  const t = (v) => (v != null ? `${Math.round(v)}°` : "—");
  $("#m-temp").textContent = `${t(l.cpu_temp)} / ${t(g?.temp)}`;
  $("#m-net").textContent = `${rate(l.net_rx)} / ${rate(l.net_tx)}`;
  drawChart($("#m-chart"), [{ s: ram, color: "--ram" }, { s: cpu, color: "--cpu" }], { grid: false });
}

async function runOptimize() {
  $("#result").textContent = "";
  try {
    const r = await optimize($("#optimize"));
    $("#result").textContent = r.freed > 0 ? `✓ ${bytes(r.freed)} liberados` : "✓ Memória já otimizada";
  } catch (e) {
    $("#result").style.color = "var(--danger)";
    $("#result").textContent = String(e);
    setTimeout(() => ($("#result").style.color = ""), 4000);
  }
  tick();
}

$("#optimize").onclick = runOptimize;
$("#open-main").onclick = () => { invoke("show_main"); invoke("hide_mini"); };
$("#close").onclick = () => invoke("hide_mini");
document.addEventListener("keydown", (e) => e.key === "Escape" && invoke("hide_mini"));
document.addEventListener("visibilitychange", () => { if (!document.hidden) { tick(); loadDisk(); } });
listen("tray-optimize", runOptimize);

loadDisk();
tick();
setInterval(tick, 1000);
