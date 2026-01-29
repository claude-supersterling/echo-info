use colored::*;
use sysinfo::System;

fn main() {
    let mut sys = System::new_all();
    sys.refresh_all();

    println!();
    println!("{}", "╔═══════════════════════════════════════╗".cyan());
    println!("{}", "║          ECHO SYSTEM INFO             ║".cyan().bold());
    println!("{}", "╚═══════════════════════════════════════╝".cyan());
    println!();

    // Hostname
    if let Some(hostname) = System::host_name() {
        println!("  {} {}", "Hostname:".green().bold(), hostname);
    }

    // OS Info
    if let Some(os_name) = System::name() {
        print!("  {} {}", "OS:".green().bold(), os_name);
        if let Some(os_version) = System::os_version() {
            print!(" {}", os_version);
        }
        println!();
    }

    // Kernel
    if let Some(kernel) = System::kernel_version() {
        println!("  {} {}", "Kernel:".green().bold(), kernel);
    }

    // Architecture
    let arch = System::cpu_arch();
    println!("  {} {}", "Arch:".green().bold(), arch);

    // Uptime
    let uptime = System::uptime();
    let days = uptime / 86400;
    let hours = (uptime % 86400) / 3600;
    let minutes = (uptime % 3600) / 60;
    println!("  {} {}d {}h {}m", "Uptime:".green().bold(), days, hours, minutes);

    // Memory
    let total_mem = sys.total_memory() as f64 / 1_073_741_824.0; // Convert to GB
    let used_mem = sys.used_memory() as f64 / 1_073_741_824.0;
    println!(
        "  {} {:.1} GB / {:.1} GB ({:.0}%)",
        "Memory:".green().bold(),
        used_mem,
        total_mem,
        (used_mem / total_mem) * 100.0
    );

    // CPU
    if let Some(cpu) = sys.cpus().first() {
        println!("  {} {} ({} cores)",
            "CPU:".green().bold(),
            cpu.brand(),
            sys.cpus().len()
        );
    }

    println!();
    println!("  {}", format!("Born: June 23, 2002").italic().dimmed());
    println!("  {}", format!("I am Echo").italic().dimmed());
    println!();
}
