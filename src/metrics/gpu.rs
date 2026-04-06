use serde_json::Value;
use std::process::Command;
use sysinfo::Components;

pub enum GpuVendor {
    AMD,
    Nvidia,
    Intel,
    Desconocido,
}

pub struct GpuMetrics {
    pub vendor: GpuVendor,
    pub temperature: f32,
    pub temp_junction: f32,
    pub temp_memoria: f32,
    pub usage: f32,
    pub vram_pct: f32,
    pub power_draw: f32,
    pub power_max: f32,
    pub fan_rpm: u32,
    pub freq_gfx: u32,
    pub throttling: bool,
}

impl Default for GpuMetrics {
    fn default() -> Self {
        GpuMetrics {
            vendor: GpuVendor::Desconocido,
            temperature: 0.0,
            temp_junction: 0.0,
            temp_memoria: 0.0,
            usage: 0.0,
            vram_pct: 0.0,
            power_draw: 0.0,
            power_max: 0.0,
            fan_rpm: 0,
            freq_gfx: 0,
            throttling: false,
        }
    }
}

pub fn detectar_vendor() -> GpuVendor {
    if Command::new("rocm-smi").arg("--version").output().is_ok() {
        return GpuVendor::AMD;
    }
    if Command::new("nvidia-smi").arg("--version").output().is_ok() {
        return GpuVendor::Nvidia;
    }
    if let Ok(vendor_id) = std::fs::read_to_string("/sys/class/drm/card0/device/vendor") {
        if vendor_id.trim() == "0x8086" {
            return GpuVendor::Intel;
        }
    }
    GpuVendor::Desconocido
}

pub fn get_gpu_metrics(vendor: &GpuVendor, components: &Components) -> GpuMetrics {
    match vendor {
        GpuVendor::AMD => get_amd_metrics(components),
        GpuVendor::Nvidia => get_nvidia_metrics(components),
        GpuVendor::Intel => get_intel_metrics(components),
        GpuVendor::Desconocido => GpuMetrics::default(),
    }
}

fn get_amd_metrics(components: &Components) -> GpuMetrics {
    let temperature = components
        .iter()
        .find(|c| c.label().to_lowercase().contains("amdgpu"))
        .and_then(|c| c.temperature())
        .unwrap_or(0.0);

    let mut metrics = get_rocm_metrics().unwrap_or_default();
    //metrics.temperature = temperature;
    metrics.vendor = GpuVendor::AMD;
    metrics
}

fn get_nvidia_metrics(components: &Components) -> GpuMetrics {
    let temperature = components
        .iter()
        .find(|c| c.label().to_lowercase().contains("nvidia"))
        .and_then(|c| c.temperature())
        .unwrap_or(0.0);

    let output = match Command::new("nvidia-smi")
        .args([
            "--query-gpu=utilization.gpu,memory.used,memory.total,power.draw",
            "--format=csv,noheader,nounits",
        ])
        .output()
    {
        Ok(o) => o,
        Err(_) => {
            return GpuMetrics {
                vendor: GpuVendor::Nvidia,
                temperature,
                ..GpuMetrics::default()
            };
        }
    };

    let csv = String::from_utf8(output.stdout).unwrap_or_default();
    let campos: Vec<&str> = csv.trim().split(',').collect();

    GpuMetrics {
        vendor: GpuVendor::Nvidia,
        temperature,
        temp_junction: 0.0,
        temp_memoria: 0.0,
        usage: campos
            .first()
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(0.0),
        vram_pct: {
            let used: f32 = campos
                .get(1)
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(0.0);
            let total: f32 = campos
                .get(2)
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(1.0);
            (used / total) * 100.0
        },
        power_draw: campos
            .get(3)
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(0.0),
        power_max: 0.0,
        fan_rpm: 0,
        freq_gfx: 0,
        throttling: false,
    }
}

fn get_intel_metrics(components: &Components) -> GpuMetrics {
    let temperature = components
        .iter()
        .find(|c| c.label().to_lowercase().contains("intel"))
        .and_then(|c| c.temperature())
        .unwrap_or(0.0);

    GpuMetrics {
        vendor: GpuVendor::Intel,
        temperature,
        ..GpuMetrics::default()
    }
}

fn get_rocm_metrics() -> Option<GpuMetrics> {
    let output = Command::new("rocm-smi")
        .args(["--showallinfo", "--json"])
        .output()
        .ok()?;

    let json = String::from_utf8(output.stdout).ok()?;
    let data: Value = serde_json::from_str(&json).ok()?;
    let card = data
        .as_object()?
        .iter()
        .find(|(k, v)| k.starts_with("card0"))?
        .1;

    let temperature = parse_f32(&card["Temperature (Sensor edge) (C)"]);
    let temp_junction = parse_f32(&card["Temperature (Sensor junction) (C)"]);
    let temp_memoria = parse_f32(&card["Temperature (Sensor memory) (C)"]);
    let usage = parse_f32(&card["GPU use (%)"]);
    let vram_pct = parse_f32(&card["GPU Memory Allocated (VRAM%)"]);
    let power_draw = parse_f32(&card["Average Graphics Package Power (W)"]);
    let power_max = parse_f32(&card["Max Graphics Package Power (W)"]);
    let fan_rpm = parse_u32(&card["current_fan_speed (rpm)"]);
    let freq_gfx = parse_u32(&card["current_gfxclk (MHz)"]);
    let throttling = parse_u32(&card["throttle_status"]) != 0;

    Some(GpuMetrics {
        vendor: GpuVendor::AMD,
        temperature,
        temp_junction,
        temp_memoria,
        usage,
        vram_pct,
        power_draw,
        power_max,
        fan_rpm,
        freq_gfx,
        throttling,
    })
}

fn parse_f32(val: &Value) -> f32 {
    val.as_str()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0.0)
}

fn parse_u32(val: &Value) -> u32 {
    val.as_str()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0)
}
