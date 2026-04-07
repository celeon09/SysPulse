mod metrics;
use crossterm::cursor::MoveTo;
use crossterm::execute;
use crossterm::terminal::Clear;
use crossterm::terminal::ClearType;

use sysinfo::{Components, System};

fn main() {
    let mut system = System::new_all();
    let mut components = Components::new_with_refreshed_list();
    let gpu_vendor = metrics::gpu::detectar_vendor();
    loop {
        std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
        system.refresh_all();
        components.refresh(false);
        let gpu = metrics::gpu::get_gpu_metrics(&gpu_vendor, &components);
        let cpu = metrics::cpu::get_cpu_metrics(&system, &components);
        let ram = metrics::ram::get_ram_metrics(&system);
        execute!(std::io::stdout(), Clear(ClearType::All), MoveTo(0, 0)).unwrap();
        println!("CPU usage:       {:.1}%", cpu.usage);
        println!("CPU temperature: {:.1}°C", cpu.temperature);
        println!("CPU frequency:   {} MHz", cpu.frequency);
        println!("GPU uso:       {:.1}%", gpu.usage);
        println!("GPU temp:      {:.1}°C", gpu.temperature);
        println!("GPU junction:  {:.1}°C", gpu.temp_junction);
        println!("GPU VRAM:      {:.1}%", gpu.vram_pct);
        println!("GPU watts:     {:.1}W", gpu.power_draw);
        println!("GPU max watts: {:.1}W", gpu.power_max);
        println!("GPU freq:      {}MHz", gpu.freq_gfx);
        println!("GPU fan:       {}RPM", gpu.fan_rpm);
        println!("Throttling:    {}", gpu.throttling);
        println!("RAM total:     {:.1} GB", ram.total as f64 / 1024.0 / 1024.0 / 1024.0);
        println!("RAM used:      {:.1} GB", ram.used as f64 / 1024.0 / 1024.0 / 1024.0);
        
    } 
}
