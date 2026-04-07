use sysinfo::System;

pub struct RamMetrics {
    pub total:     u64,
    pub used:      u64,
}

pub fn get_ram_metrics(system: &System) -> RamMetrics {
    let total = system.total_memory();
    let used  = system.used_memory();
    RamMetrics { total, used }
}
