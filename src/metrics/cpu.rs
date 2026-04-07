use sysinfo::{Components, System};

#[derive(Debug, Clone, Copy)]
pub struct CpuMetrics {
    pub usage:       f32,
    pub temperature: f32,
    pub frequency:   u64,
}

pub fn get_cpu_metrics(system: &System, components: &Components) -> CpuMetrics {
    let usage     = system.global_cpu_usage();
    let frequency = system.cpus()[0].frequency();

    // detecta AMD o Intel — el que encuentre primero
    let temperature = buscar_temp(components, "Tctl")          // AMD
        .or_else(|| buscar_temp(components, "Package id 0"))   // Intel
        .unwrap_or(0.0);

    CpuMetrics { usage, temperature, frequency }
}

fn buscar_temp(components: &Components, label: &str) -> Option<f32> {
    components
        .iter()
        .find(|c| c.label().contains(label))
        .and_then(|c| c.temperature())
}