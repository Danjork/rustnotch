use sysinfo::System;

pub struct SystemMetrics {
    pub cpu_usage: f32,
    pub ram_usage: f64,
    pub ram_used_gb: f64,
    pub ram_total_gb: f64,
}

pub struct SystemMonitor {
    system: System,
}

impl SystemMonitor {
    pub fn new() -> Self {
        let mut system = System::new().expect("No se pudo inicializar el monitor del sistema");

        system.refresh_cpu_usage();
        system.refresh_memory();

        Self { system }
    }

    pub fn refresh(&mut self) -> SystemMetrics {
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();

        let total = self.system.total_memory();
        let used = self.system.used_memory();

        let ram_usage = if total > 0 {
            used as f64 / total as f64 * 100.0
        } else {
            0.0
        };

        let gib = 1024_f64.powi(3);

        SystemMetrics {
            cpu_usage: self.system.global_cpu_usage(),
            ram_usage,
            ram_used_gb: used as f64 / gib,
            ram_total_gb: total as f64 / gib,
        }
    }
}
