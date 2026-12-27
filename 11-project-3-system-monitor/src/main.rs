// Chapter 11: PROJECT 3 - Live system monitor
//
// Shows CPU, memory and uptime, and updates every second.
//
// Run it: cargo run (press Ctrl+C to stop)
//
// Practice: Extend the dashboard to display the total number of CPU logical cores using
// sys.cpus().len() and calculate swap memory utilization alongside physical RAM.

use std::io::{stdout, Write};
use sysinfo::System;
use std::thread;
use std::time::Duration;

// Draws a bar such as [===== ] for a percentage.
fn format_bar(percentage: f32, length: usize) -> String {
    let filled = ((percentage / 100.0) * length as f32).round() as usize;
    // Never draw more than the full bar.
    let filled = filled.min(length);
    // saturating_sub stops at 0 and never goes below it.
    let empty = length.saturating_sub(filled);
    format!("[{}{}]", "=".repeat(filled), " ".repeat(empty))
}

fn main() {
    // Collects the information about this computer.
    let mut sys = System::new_all();
    // Runs until you press Ctrl+C.
    loop {
        // Read fresh values.
        sys.refresh_all();
        // The values come in bytes. Dividing by 1024 twice gives megabytes.
        let total_ram = sys.total_memory() / 1024 / 1024;
        let used_ram = sys.used_memory() / 1024 / 1024;
        let ram_usage = (used_ram as f32 / total_ram as f32) * 100.0;
        let cpu_usage = sys.global_cpu_info().cpu_usage();

        // Seconds since the computer started. We split them into hours, minutes and seconds.
        let uptime = System::uptime();
        let hours = uptime / 3600;
        let minutes = (uptime % 3600) / 60;
        let seconds = uptime % 60;

        // A terminal code: clear the screen and go to the top left.
        print!("\x1B[2J\x1B[1;1H");
        println!("========================================");
        println!("          LIVE SYSTEM MONITOR           ");
        println!("========================================");
        println!("Uptime: {:02}h {:02}m {:02}s", hours, minutes, seconds);
        println!("----------------------------------------");
        // {:>5.1} means: 5 places wide, right side, 1 digit after the point.
        println!("CPU Usage: {:>5.1}% {}", cpu_usage, format_bar(cpu_usage, 20));
        println!(
            "RAM Usage: {:>5.1}% {} ({} MB / {} MB)",
            ram_usage,
            format_bar(ram_usage, 20),
            used_ram,
            total_ram
        );
        println!("========================================");
        stdout().flush().unwrap();

        // Wait one second before the next update.
        thread::sleep(Duration::from_secs(1));
    }
}
