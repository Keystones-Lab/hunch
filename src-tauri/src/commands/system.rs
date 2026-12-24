//! The System page: CPU, memory, disk and processes.

use serde::Serialize;
use std::sync::Mutex;
use sysinfo::{Disks, System};

#[derive(Serialize)]
pub struct SystemInfo {
    cpu_percent: f32,
    used_memory: u64,
    total_memory: u64,
    used_disk: u64,
    total_disk: u64,
}

#[derive(Serialize)]
pub struct ProcessInfo {
    process_name: String,
    cpu_usage: f32,
    memory_used: u64,
    process_id: u32,
}

/// One reading of the PC kept between calls of the System page. CPU use is the
/// change since the previous reading, so keeping it means each refresh reads
/// only CPU, memory and processes, instead of building a whole new snapshot of
/// the PC (every process, disk, network and sensor) and waiting for a second sample.
struct Sampler {
    system: System,
    cpu_at: Option<std::time::Instant>,
    processes_at: Option<std::time::Instant>,
}

static SAMPLER: Mutex<Option<Sampler>> = Mutex::new(None);

fn with_sampler<T>(read: impl FnOnce(&mut Sampler) -> T) -> Result<T, String> {
    let mut slot = SAMPLER.lock().map_err(|e| e.to_string())?;
    let sampler = slot.get_or_insert_with(|| Sampler {
        system: System::new(),
        cpu_at: None,
        processes_at: None,
    });
    Ok(read(sampler))
}

/// Wait until a CPU reading taken at `last` can be compared with a new one.
fn wait_for_cpu_interval(last: Option<std::time::Instant>) {
    let elapsed = last.map(|t| t.elapsed());
    let interval = sysinfo::MINIMUM_CPU_UPDATE_INTERVAL;
    match elapsed {
        Some(e) if e >= interval => {}
        Some(e) => std::thread::sleep(interval - e),
        None => {}
    }
}

#[tauri::command]
pub async fn get_system_info() -> Result<SystemInfo, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let mut total_space = 0u64;
        let mut used_space = 0u64;
        let disks = Disks::new_with_refreshed_list();
        for disk in &disks {
            if disk.mount_point() == std::path::Path::new("C:\\") {
                total_space = disk.total_space();
                let available = disk.available_space();
                used_space = total_space.saturating_sub(available);
            }
        }

        with_sampler(|s| {
            if s.cpu_at.is_none() {
                s.system.refresh_cpu_usage();
                s.cpu_at = Some(std::time::Instant::now());
            }
            wait_for_cpu_interval(s.cpu_at);
            s.system.refresh_cpu_usage();
            s.cpu_at = Some(std::time::Instant::now());
            s.system.refresh_memory();
            SystemInfo {
                cpu_percent: s.system.global_cpu_usage(),
                used_memory: s.system.used_memory(),
                total_memory: s.system.total_memory(),
                used_disk: used_space,
                total_disk: total_space,
            }
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn get_processes_info() -> Result<Vec<ProcessInfo>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        with_sampler(|s| {
            use sysinfo::{ProcessRefreshKind, ProcessesToUpdate};
            let kind = ProcessRefreshKind::nothing().with_cpu().with_memory();
            if s.processes_at.is_none() {
                s.system
                    .refresh_processes_specifics(ProcessesToUpdate::All, true, kind);
                s.processes_at = Some(std::time::Instant::now());
            }
            wait_for_cpu_interval(s.processes_at);
            s.system
                .refresh_processes_specifics(ProcessesToUpdate::All, true, kind);
            s.processes_at = Some(std::time::Instant::now());

            let mut list = Vec::new();
            for (pid, process) in s.system.processes() {
                list.push(ProcessInfo {
                    process_name: process.name().to_string_lossy().into_owned(),
                    cpu_usage: process.cpu_usage(),
                    memory_used: process.memory(),
                    process_id: pid.as_u32(),
                });
            }

            list.sort_by(|a, b| {
                b.cpu_usage
                    .partial_cmp(&a.cpu_usage)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            list.truncate(15);
            list
        })
    })
    .await
    .map_err(|e| e.to_string())?
}
