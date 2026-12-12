use sysinfo::Disks;

#[derive(Debug)]
pub struct DiskMetrics {
    pub name: String,
    pub mount_point: String,
    pub file_system: String,
    pub total_gb: f64,
    pub used_gb: f64,
    pub available_gb: f64,
    pub usage_percent: f64,
}

pub struct StorageMonitor {
    disks: Disks,
}

impl StorageMonitor {
    pub fn new() -> Result<Self, sysinfo::Error> {
        let disks = Disks::new_with_refreshed_list()?;

        Ok(Self { disks })
    }

    pub fn refresh(&mut self) -> Vec<DiskMetrics> {
        self.disks.refresh(true);

        let gib = 1024_f64.powi(3);

        self.disks
            .iter()
            .filter_map(|disk| {
                let total = disk.total_space();
                let available = disk.available_space();

                if total == 0 {
                    return None;
                }

                let used = total.saturating_sub(available);

                let usage_percent = used as f64 / total as f64 * 100.0;

                Some(DiskMetrics {
                    name: disk.name().to_string_lossy().into_owned(),

                    mount_point: disk.mount_point().display().to_string(),

                    file_system: disk.file_system().to_string_lossy().into_owned(),

                    total_gb: total as f64 / gib,
                    used_gb: used as f64 / gib,
                    available_gb: available as f64 / gib,
                    usage_percent,
                })
            })
            .collect()
    }
}
