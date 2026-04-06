use sysinfo::System;
use sysinfo::Components;


pub struct CpuMetrics {
    pub usage: f32,
    pub temperature: f32,
    pub frequency: u64,
    
}

pub fn get_cpu_metrics(system: &System, components: &Components) -> CpuMetrics {
    let usage = system.global_cpu_usage();
    let temperature = components
    .iter()
    .find(|c| c.label().contains("Tctl"))
    .and_then(|c| c.temperature())
    .unwrap_or(0.0);
    let frequency = system.cpus()[0].frequency();
    
    CpuMetrics {
        usage,
        temperature,
        frequency,
    }
}
    
