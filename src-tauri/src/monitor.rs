//! Live hardware telemetry (CPU, RAM, GPU, network, temperatures).

use nvml_wrapper::enum_wrappers::device::{Clock, TemperatureSensor};
use nvml_wrapper::Nvml;
use serde::Serialize;
use std::sync::Mutex;
use std::time::Instant;
use sysinfo::{Components, CpuRefreshKind, Gpus, MemoryRefreshKind, Networks, RefreshKind, System};

#[derive(Serialize, Clone)]
pub struct GpuLive {
    pub name: String,
    pub vendor: String,
    pub usage: Option<f32>,
    pub mem_used: Option<u64>,
    pub mem_total: Option<u64>,
    pub temp: Option<u32>,
    pub power_w: Option<f32>,
    pub fan: Option<u32>,
    pub clock_mhz: Option<u32>,
}

#[derive(Serialize)]
pub struct Live {
    pub cpu: f32,
    pub cores: Vec<f32>,
    pub freq_mhz: u64,
    pub cpu_temp: Option<f32>,
    pub mem_total: u64,
    pub mem_used: u64,
    pub mem_available: u64,
    pub swap_total: u64,
    pub swap_used: u64,
    pub net_rx: u64,
    pub net_tx: u64,
    pub gpus: Vec<GpuLive>,
    pub uptime: u64,
}

struct Inner {
    sys: System,
    nets: Option<Networks>,
    comps: Option<Components>,
    gpus: Option<Gpus>,
    nvml: Option<Nvml>,
    last_net: Instant,
    tick: u64,
    cpu_temp: Option<f32>,
}

// SAFETY: the only !Send fields are dlopen handles (NVML) which are not thread-affine;
// all access is serialized by the Mutex.
unsafe impl Send for Inner {}

pub struct Monitor(Mutex<Inner>);

impl Monitor {
    pub fn new() -> Self {
        let sys = System::new_with_specifics(
            RefreshKind::nothing()
                .with_cpu(CpuRefreshKind::everything())
                .with_memory(MemoryRefreshKind::everything()),
        )
        .expect("sysinfo: plataforma não suportada");
        Self(Mutex::new(Inner {
            sys,
            nets: Networks::new_with_refreshed_list().ok(),
            comps: Components::new_with_refreshed_list().ok(),
            gpus: Gpus::new_with_refreshed_list().ok(),
            nvml: Nvml::init().ok(),
            last_net: Instant::now(),
            tick: 0,
            cpu_temp: None,
        }))
    }

    pub fn live(&self) -> Live {
        let mut g = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let s = &mut *g;
        s.tick += 1;
        s.sys.refresh_cpu_specifics(CpuRefreshKind::nothing().with_usage().with_frequency());
        s.sys.refresh_memory();

        let elapsed = s.last_net.elapsed().as_secs_f64().max(0.001);
        s.last_net = Instant::now();
        let (mut rx, mut tx) = (0u64, 0u64);
        if let Some(n) = s.nets.as_mut() {
            n.refresh(true);
            for (name, d) in n.iter() {
                if is_loopback(&name.to_string_lossy()) {
                    continue;
                }
                rx += d.received();
                tx += d.transmitted();
            }
        }

        // Sensors are slow on some platforms (WMI); refresh every 3 ticks.
        if s.tick % 3 == 1 {
            if let Some(c) = s.comps.as_mut() {
                c.refresh(false);
                s.cpu_temp = cpu_temperature(c);
            }
        }

        let cores: Vec<f32> = s.sys.cpus().iter().map(|c| c.usage()).collect();
        let freq_mhz = s.sys.cpus().iter().map(|c| c.frequency()).max().unwrap_or(0);

        Live {
            cpu: s.sys.global_cpu_usage(),
            cores,
            freq_mhz,
            cpu_temp: s.cpu_temp,
            mem_total: s.sys.total_memory(),
            mem_used: s.sys.used_memory(),
            mem_available: s.sys.available_memory(),
            swap_total: s.sys.total_swap(),
            swap_used: s.sys.used_swap(),
            net_rx: (rx as f64 / elapsed) as u64,
            net_tx: (tx as f64 / elapsed) as u64,
            gpus: gpu_live(s.gpus.as_mut(), s.nvml.as_ref()),
            uptime: System::uptime().unwrap_or(0),
        }
    }

    pub fn nvidia_driver(&self) -> Option<String> {
        let g = self.0.lock().unwrap_or_else(|e| e.into_inner());
        g.nvml.as_ref()?.sys_driver_version().ok()
    }

    pub fn sensors(&self) -> Vec<(String, Option<f32>, Option<f32>, Option<f32>)> {
        let mut g = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let Some(c) = g.comps.as_mut() else { return vec![] };
        c.refresh(true);
        c.iter()
            .map(|x| (x.label().to_string(), x.temperature(), x.max(), x.critical()))
            .collect()
    }
}

fn is_loopback(name: &str) -> bool {
    name == "lo" || name.starts_with("Loopback") || name.starts_with("lo0")
}

fn cpu_temperature(c: &Components) -> Option<f32> {
    const KEYS: [&str; 6] = ["tctl", "package id", "tdie", "cpu", "k10temp", "coretemp"];
    KEYS.iter().find_map(|k| {
        c.iter()
            .find(|x| x.label().to_lowercase().contains(k))
            .and_then(|x| x.temperature())
            .filter(|t| *t > 0.0 && t.is_finite())
    })
}

fn gpu_live(gpus: Option<&mut Gpus>, nvml: Option<&Nvml>) -> Vec<GpuLive> {
    let mut out = Vec::new();
    // NVIDIA: NVML gives richer data (temperature, power, fan, clocks).
    if let Some(nv) = nvml {
        for i in 0..nv.device_count().unwrap_or(0) {
            let Ok(d) = nv.device_by_index(i) else { continue };
            let mem = d.memory_info().ok();
            out.push(GpuLive {
                name: d.name().unwrap_or_else(|_| "NVIDIA GPU".into()),
                vendor: "NVIDIA".into(),
                usage: d.utilization_rates().ok().map(|u| u.gpu as f32),
                mem_used: mem.as_ref().map(|m| m.used),
                mem_total: mem.as_ref().map(|m| m.total),
                temp: d.temperature(TemperatureSensor::Gpu).ok(),
                power_w: d.power_usage().ok().map(|mw| mw as f32 / 1000.0),
                fan: d.fan_speed(0).ok(),
                clock_mhz: d.clock_info(Clock::Graphics).ok(),
            });
        }
    }
    let have_nvidia = !out.is_empty();
    if let Some(g) = gpus {
        g.refresh(true);
        for x in g.iter() {
            let vendor = x.vendor().unwrap_or("GPU").to_string();
            if have_nvidia && vendor.to_lowercase().contains("nvidia") {
                continue;
            }
            out.push(GpuLive {
                name: x.model().unwrap_or("GPU").to_string(),
                vendor,
                usage: x.usage(),
                mem_used: x.used_memory(),
                mem_total: x.total_memory(),
                temp: None,
                power_w: None,
                fan: None,
                clock_mhz: None,
            });
        }
    }
    out
}
