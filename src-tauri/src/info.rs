//! Static system information (OS, CPU, board, disks, network, battery, sensors).

use crate::monitor::Monitor;
use serde::Serialize;
use sysinfo::{CpuRefreshKind, Disks, Motherboard, Networks, Product, RefreshKind, System};

#[derive(Serialize)]
pub struct CpuInfo {
    pub brand: String,
    pub vendor: String,
    pub arch: String,
    pub physical_cores: Option<usize>,
    pub logical_cores: usize,
    pub max_freq_mhz: u64,
}

#[derive(Serialize)]
pub struct DiskInfo {
    pub name: String,
    pub mount: String,
    pub fs: String,
    pub kind: String,
    pub total: u64,
    pub available: u64,
    pub removable: bool,
}

#[derive(Serialize)]
pub struct NetInfo {
    pub name: String,
    pub mac: String,
    pub ips: Vec<String>,
    pub rx_total: u64,
    pub tx_total: u64,
}

#[derive(Serialize)]
pub struct BatteryInfo {
    pub percent: f32,
    pub state: String,
    pub health: f32,
    pub cycles: Option<u32>,
    pub vendor: Option<String>,
    pub model: Option<String>,
    pub technology: String,
    pub power_w: f32,
    pub time_to_full_s: Option<f32>,
    pub time_to_empty_s: Option<f32>,
}

#[derive(Serialize)]
pub struct Sensor {
    pub label: String,
    pub temp: Option<f32>,
    pub max: Option<f32>,
    pub critical: Option<f32>,
}

#[derive(Serialize)]
pub struct SystemInfo {
    pub os_name: String,
    pub os_version: String,
    pub kernel: String,
    pub hostname: String,
    pub boot_time: u64,
    pub cpu: CpuInfo,
    pub mem_total: u64,
    pub swap_total: u64,
    pub board_vendor: Option<String>,
    pub board_name: Option<String>,
    pub product_vendor: Option<String>,
    pub product_name: Option<String>,
    pub nvidia_driver: Option<String>,
    pub disks: Vec<DiskInfo>,
    pub networks: Vec<NetInfo>,
    pub batteries: Vec<BatteryInfo>,
    pub sensors: Vec<Sensor>,
}

pub fn disks() -> Vec<DiskInfo> {
    let Ok(disks) = Disks::new_with_refreshed_list() else { return vec![] };
    let mut out: Vec<DiskInfo> = Vec::new();
    for d in disks.iter() {
        if d.total_space() == 0 {
            continue;
        }
        let name = d.name().to_string_lossy().to_string();
        let mount = d.mount_point().to_string_lossy().to_string();
        // btrfs subvolumes / bind mounts show the same device many times: keep the shortest mount.
        if let Some(prev) = out.iter_mut().find(|x| x.name == name && !name.is_empty()) {
            if mount.len() < prev.mount.len() {
                prev.mount = mount;
            }
            continue;
        }
        out.push(DiskInfo {
            name,
            mount,
            fs: d.file_system().to_string_lossy().to_string(),
            kind: d.kind().to_string(),
            total: d.total_space(),
            available: d.available_space(),
            removable: d.is_removable(),
        });
    }
    out
}

fn batteries() -> Vec<BatteryInfo> {
    let Ok(m) = starship_battery::Manager::new() else { return vec![] };
    let Ok(list) = m.batteries() else { return vec![] };
    list.flatten()
        .map(|b| BatteryInfo {
            percent: b.state_of_charge().value * 100.0,
            state: b.state().to_string(),
            health: b.state_of_health().value * 100.0,
            cycles: b.cycle_count(),
            vendor: b.vendor().map(str::to_string),
            model: b.model().map(str::to_string),
            technology: b.technology().to_string(),
            power_w: b.energy_rate().value,
            time_to_full_s: b.time_to_full().map(|t| t.value),
            time_to_empty_s: b.time_to_empty().map(|t| t.value),
        })
        .collect()
}

pub fn system_info(mon: &Monitor) -> SystemInfo {
    let sys = System::new_with_specifics(RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()).with_memory(Default::default()))
        .expect("sysinfo");
    let first = sys.cpus().first();
    let board = Motherboard::new().ok();

    let networks = Networks::new_with_refreshed_list()
        .map(|n| {
            n.iter()
                .filter(|(name, _)| name.to_string_lossy() != "lo")
                .map(|(name, d)| NetInfo {
                    name: name.to_string_lossy().to_string(),
                    mac: d.mac_address().to_string(),
                    ips: d.ip_networks().iter().map(|ip| format!("{}/{}", ip.addr, ip.prefix)).collect(),
                    rx_total: d.total_received(),
                    tx_total: d.total_transmitted(),
                })
                .collect()
        })
        .unwrap_or_default();

    SystemInfo {
        os_name: System::name().unwrap_or_else(|_| std::env::consts::OS.into()),
        os_version: System::long_os_version().or_else(|_| System::os_version()).unwrap_or_default(),
        kernel: System::kernel_version().unwrap_or_default(),
        hostname: System::host_name().unwrap_or_default(),
        boot_time: System::boot_time().unwrap_or(0),
        cpu: CpuInfo {
            brand: first.map(|c| c.brand().trim().to_string()).unwrap_or_default(),
            vendor: first.map(|c| c.vendor_id().to_string()).unwrap_or_default(),
            arch: System::cpu_arch(),
            physical_cores: System::physical_core_count().ok(),
            logical_cores: sys.cpus().len(),
            max_freq_mhz: sys.cpus().iter().map(|c| c.frequency()).max().unwrap_or(0),
        },
        mem_total: sys.total_memory(),
        swap_total: sys.total_swap(),
        board_vendor: board.as_ref().and_then(|b| b.vendor_name()),
        board_name: board.as_ref().and_then(|b| b.name()),
        product_vendor: Product::vendor_name().ok(),
        product_name: Product::name().ok(),
        nvidia_driver: mon.nvidia_driver(),
        disks: disks(),
        networks,
        batteries: batteries(),
        sensors: mon
            .sensors()
            .into_iter()
            .map(|(label, temp, max, critical)| Sensor { label, temp, max, critical })
            .collect(),
    }
}
