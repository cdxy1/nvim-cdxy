use chrono::Duration;
use owo_colors::OwoColorize;
use std::env;
use sysinfo::{Disks, System};

fn format_uptime(uptime_secs: u64) -> String {
    let d = Duration::seconds(uptime_secs as i64);
    let days = d.num_days();
    let hours = d.num_hours() % 24;
    let mins = d.num_minutes() % 60;
    let mut parts = Vec::new();
    if days > 0 { parts.push(format!("{}d", days)); }
    if hours > 0 { parts.push(format!("{}h", hours)); }
    parts.push(format!("{}m", mins));
    parts.join(" ")
}

fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * KB;
    const GB: f64 = 1024.0 * MB;
    const TB: f64 = 1024.0 * GB;
    let b = bytes as f64;
    if b >= TB { format!("{:.2} TiB", b / TB) }
    else if b >= GB { format!("{:.2} GiB", b / GB) }
    else if b >= MB { format!("{:.2} MiB", b / MB) }
    else if b >= KB { format!("{:.2} KiB", b / KB) }
    else { format!("{} B", bytes) }
}

fn main() {
    let mut system = System::new_all();
    system.refresh_all();

    let user = whoami::username();
    let host = System::host_name().or_else(|| whoami::fallible::hostname().ok()).unwrap_or_else(|| "unknown".to_string());

    let os_name = System::long_os_version().or_else(|| System::name()).unwrap_or_else(|| "Unknown".to_string());
    let kernel = System::kernel_version().unwrap_or_else(|| "Unknown".to_string());
    let uptime = format_uptime(System::uptime());

    let shell = env::var("SHELL").unwrap_or_else(|_| "Unknown".to_string());
    let term = env::var("TERM").unwrap_or_else(|_| "Unknown".to_string());

    let cpu = if let Some(first) = system.cpus().first() {
        let name = first.brand().trim();
        let freq_mhz = first.frequency();
        let cores = system.cpus().len();
        if freq_mhz > 0 { format!("{} ({} cores, {} MHz)", name, cores, freq_mhz) } else { format!("{} ({} cores)", name, cores) }
    } else {
        "Unknown".to_string()
    };

    // sysinfo 0.30 reports memory in KB -> convert to bytes
    let total_mem = system.total_memory() * 1024;
    let used_mem = system.used_memory() * 1024;

    let total_swap = system.total_swap() * 1024;
    let used_swap = system.used_swap() * 1024;

    let disk_info = {
        let disks = Disks::new_with_refreshed_list();
        let mut lines = Vec::new();
        for d in disks.list() {
            let name = d.name().to_string_lossy().into_owned();
            let fs = d.file_system().to_string_lossy().into_owned();
            let total = d.total_space();
            let avail = d.available_space();
            let used = total.saturating_sub(avail);
            lines.push(format!("{} [{}] {} / {} used", name, fs, format_bytes(used), format_bytes(total)));
        }
        if lines.is_empty() { "No disks detected".to_string() } else { lines.join("\n") }
    };

    let title_text = format!("{}@{}", user, host);
    let title = title_text.bold();
    let sep = "-".repeat(user.len() + host.len() + 1);

    println!("{}", title);
    println!("{}", sep);

    println!("{} {}", "OS:".blue().bold(), os_name);
    println!("{} {}", "Kernel:".blue().bold(), kernel);
    println!("{} {}", "Uptime:".blue().bold(), uptime);
    println!("{} {}", "Shell:".blue().bold(), shell);
    println!("{} {}", "Terminal:".blue().bold(), term);
    println!("{} {}", "CPU:".blue().bold(), cpu);
    println!("{} {} / {}", "Memory:".blue().bold(), format_bytes(used_mem), format_bytes(total_mem));
    println!("{} {} / {}", "Swap:".blue().bold(), format_bytes(used_swap), format_bytes(total_swap));
    println!("{}\n{}", "Disks:".blue().bold(), disk_info);
}
