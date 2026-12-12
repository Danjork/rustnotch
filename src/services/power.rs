use std::fs;
use std::path::Path;

#[derive(Debug)]
pub struct BatteryMetrics {
    pub name: String,
    pub percentage: Option<u8>,
    pub status: String,
}

pub struct PowerMonitor;

impl PowerMonitor {
    fn read_value(path: &Path) -> Option<String> {
        fs::read_to_string(path)
            .ok()
            .map(|value| value.trim().to_string())
    }

    pub fn battery() -> Option<BatteryMetrics> {
        let supplies = fs::read_dir("/sys/class/power_supply").ok()?;

        for supply in supplies.flatten() {
            let path = supply.path();

            let supply_type = Self::read_value(&path.join("type"));

            if supply_type.as_deref() != Some("Battery") {
                continue;
            }

            let present = Self::read_value(&path.join("present"));

            if present.as_deref() == Some("0") {
                continue;
            }

            let scope = Self::read_value(&path.join("scope"));

            if scope.as_deref() == Some("Device") {
                continue;
            }

            let percentage = Self::read_value(&path.join("capacity"))
                .and_then(|value| value.parse::<u8>().ok())
                .filter(|value| *value <= 100);

            let status =
                Self::read_value(&path.join("status")).unwrap_or_else(|| "Unknown".to_string());

            return Some(BatteryMetrics {
                name: supply.file_name().to_string_lossy().into_owned(),

                percentage,
                status,
            });
        }

        None
    }

    pub fn uptime() -> Option<u64> {
        let content = fs::read_to_string("/proc/uptime").ok()?;

        let seconds = content.split_whitespace().next()?.parse::<f64>().ok()?;

        Some(seconds as u64)
    }

    pub fn format_uptime(seconds: u64) -> String {
        let days = seconds / 86400;
        let hours = (seconds % 86400) / 3600;
        let minutes = (seconds % 3600) / 60;

        if days > 0 {
            format!("{days}d {hours}h {minutes}m")
        } else {
            format!("{hours}h {minutes}m")
        }
    }
}
