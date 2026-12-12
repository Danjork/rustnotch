use sysinfo::Components;

pub struct TemperatureMonitor {
    components: Option<Components>,
}

impl TemperatureMonitor {
    pub fn new() -> Self {
        let components = Components::new_with_refreshed_list().ok();

        Self { components }
    }

    pub fn cpu_temperature(&mut self) -> Option<f32> {
        let components = self.components.as_mut()?;

        components.refresh(false);

        // Buscar temperatura del paquete Intel.
        let package = components
            .iter()
            .filter(|component| {
                let name = component.label().to_lowercase();

                name.contains("coretemp") && name.contains("package")
            })
            .filter_map(|component| component.temperature())
            .filter(|temp| temp.is_finite())
            .max_by(|a, b| a.total_cmp(b));

        if package.is_some() {
            return package;
        }

        // Sensores alternativos.
        components
            .iter()
            .filter(|component| {
                let name = component.label().to_lowercase();

                name.contains("coretemp")
                    || name.contains("tctl")
                    || name.contains("tdie")
                    || name.contains("dell_smm cpu")
            })
            .filter_map(|component| component.temperature())
            .filter(|temp| temp.is_finite())
            .max_by(|a, b| a.total_cmp(b))
    }
}
