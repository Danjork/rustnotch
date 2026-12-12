mod services;

use gtk4::prelude::*;
use gtk4::{
    Application, ApplicationWindow, Box as GtkBox, Button, CssProvider, Label, Orientation,
    ProgressBar, Revealer, RevealerTransitionType, Stack, StackSwitcher, StackTransitionType, glib,
};

use gtk4_layer_shell::{Edge, Layer, LayerShell};

use services::power::PowerMonitor;
use services::storage::StorageMonitor;
use services::system::SystemMonitor;
use services::temperature::TemperatureMonitor;
fn main() {
    let app = Application::builder()
        .application_id("dev.rustnotch.app")
        .build();

    app.connect_activate(build_ui);
    app.run();
}

fn build_ui(app: &Application) {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("RustNotch")
        .default_width(320)
        .decorated(false)
        .resizable(false)
        .build();

    // Configuración de Wayland.
    window.init_layer_shell();
    window.set_layer(Layer::Top);

    window.set_anchor(Edge::Top, true);
    window.set_anchor(Edge::Left, false);
    window.set_anchor(Edge::Right, false);
    window.set_anchor(Edge::Bottom, false);

    window.set_exclusive_zone(0);
    window.set_namespace(Some("rustnotch"));

    // Contenedor principal.
    let container = GtkBox::new(Orientation::Vertical, 0);

    container.add_css_class("notch");

    // Encabezado contraído.
    let header = GtkBox::new(Orientation::Horizontal, 18);

    let status = Label::new(Some("●"));
    status.add_css_class("status");

    let cpu_label = Label::new(Some("CPU --%"));

    let ram_label = Label::new(Some("RAM --%"));

    let temp_label = Label::new(Some("--°C"));
    temp_label.add_css_class("temperature");

    let arrow = Label::new(Some("⌄"));

    header.append(&status);
    header.append(&cpu_label);
    header.append(&ram_label);
    header.append(&temp_label);
    header.append(&arrow);

    let toggle = Button::new();

    toggle.add_css_class("header");
    toggle.set_child(Some(&header));

    container.append(&toggle);

    // Panel expandido.
    let details = GtkBox::new(Orientation::Vertical, 10);

    details.add_css_class("details");

    let title = Label::new(Some("System Monitor"));
    title.add_css_class("section-title");
    title.set_xalign(0.0);

    details.append(&title);

    // Información del procesador.
    let cpu_detail = Label::new(Some("Procesador"));
    cpu_detail.set_xalign(0.0);

    let cpu_bar = ProgressBar::new();
    cpu_bar.set_hexpand(true);

    details.append(&cpu_detail);
    details.append(&cpu_bar);

    // Información de memoria.
    let ram_detail = Label::new(Some("Memoria RAM"));
    ram_detail.set_xalign(0.0);

    let ram_bar = ProgressBar::new();

    ram_bar.add_css_class("ram");
    ram_bar.set_hexpand(true);

    let ram_capacity = Label::new(Some("-- GiB"));
    ram_capacity.add_css_class("muted");
    ram_capacity.set_xalign(0.0);

    details.append(&ram_detail);
    details.append(&ram_bar);
    details.append(&ram_capacity);

    let temp_detail = Label::new(Some("Temperatura CPU: -- °C"));

    temp_detail.set_xalign(0.0);
    temp_detail.add_css_class("temperature");

    details.append(&temp_detail);

    let footer = Label::new(Some("Fedora · RustNotch v0.2.0"));

    footer.add_css_class("muted");

    // Panel de almacenamiento.
    let storage_panel = GtkBox::new(Orientation::Vertical, 10);

    storage_panel.add_css_class("details");

    let storage_title = Label::new(Some("Storage Monitor"));

    storage_title.add_css_class("section-title");
    storage_title.set_xalign(0.0);

    let disk_name = Label::new(Some("Detectando almacenamiento..."));

    disk_name.set_xalign(0.0);

    let disk_info = Label::new(Some("--"));
    disk_info.add_css_class("muted");
    disk_info.set_xalign(0.0);

    let disk_usage = Label::new(Some("Ocupación: --%"));
    disk_usage.set_xalign(0.0);

    let disk_bar = ProgressBar::new();
    disk_bar.add_css_class("disk");
    disk_bar.set_hexpand(true);

    let disk_capacity = Label::new(Some("-- GiB"));
    disk_capacity.add_css_class("muted");
    disk_capacity.set_xalign(0.0);

    let disk_available = Label::new(Some("Disponible: -- GiB"));

    disk_available.add_css_class("normal");
    disk_available.set_xalign(0.0);

    storage_panel.append(&storage_title);
    storage_panel.append(&disk_name);
    storage_panel.append(&disk_info);
    storage_panel.append(&disk_usage);
    storage_panel.append(&disk_bar);
    storage_panel.append(&disk_capacity);
    storage_panel.append(&disk_available);

    // Panel de energía.
    let power_panel = GtkBox::new(Orientation::Vertical, 10);

    power_panel.add_css_class("details");

    let power_title = Label::new(Some("Power Monitor"));

    power_title.add_css_class("section-title");
    power_title.set_xalign(0.0);

    // Información de batería.
    let battery_name = Label::new(Some("Detectando batería..."));

    battery_name.add_css_class("muted");
    battery_name.set_xalign(0.0);

    let battery_level = Label::new(Some("--%"));
    battery_level.add_css_class("battery-level");
    battery_level.set_xalign(0.0);

    let battery_bar = ProgressBar::new();

    battery_bar.add_css_class("battery");
    battery_bar.set_hexpand(true);

    let battery_status = Label::new(Some("Estado: --"));

    battery_status.set_xalign(0.0);

    // Separador.
    let separator = gtk4::Separator::new(Orientation::Horizontal);

    // Tiempo de actividad.
    let uptime_title = Label::new(Some("Tiempo de actividad"));

    uptime_title.set_xalign(0.0);

    let uptime_label = Label::new(Some("--"));

    uptime_label.add_css_class("uptime");
    uptime_label.set_xalign(0.0);

    // Agregar componentes.
    power_panel.append(&power_title);
    power_panel.append(&battery_name);
    power_panel.append(&battery_level);
    power_panel.append(&battery_bar);
    power_panel.append(&battery_status);
    power_panel.append(&separator);
    power_panel.append(&uptime_title);
    power_panel.append(&uptime_label);

    // Navegación entre paneles.
    let stack = Stack::new();

    stack.set_transition_type(StackTransitionType::Crossfade);

    stack.set_transition_duration(200);
    stack.set_vhomogeneous(false);

    stack.add_titled(&details, Some("system"), "Sistema");

    stack.add_titled(&storage_panel, Some("storage"), "Discos");

    stack.add_titled(&power_panel, Some("power"), "Energía");

    // Selector de pestañas.
    let switcher = StackSwitcher::new();

    switcher.set_stack(Some(&stack));
    switcher.add_css_class("navigation");
    switcher.set_halign(gtk4::Align::Center);

    // Contenedor de los paneles.
    let expanded_panel = GtkBox::new(Orientation::Vertical, 8);

    expanded_panel.append(&switcher);
    expanded_panel.append(&stack);

    footer.set_text("Fedora · RustNotch v0.3.0-dev");

    expanded_panel.append(&footer);

    // Animación de expansión.
    let revealer = Revealer::new();

    revealer.set_transition_type(RevealerTransitionType::SlideDown);

    revealer.set_transition_duration(250);
    revealer.set_child(Some(&expanded_panel));
    revealer.set_reveal_child(false);

    container.append(&revealer);

    // Evento de expansión y contracción.
    let revealer_clone = revealer.clone();

    toggle.connect_clicked(move |_| {
        let expanded = revealer_clone.reveals_child();

        revealer_clone.set_reveal_child(!expanded);

        arrow.set_text(if expanded { "⌄" } else { "⌃" });
    });

    // Servicio de monitorización.
    let mut monitor = SystemMonitor::new();

    let mut temperature_monitor = TemperatureMonitor::new();

    let mut storage_monitor = match StorageMonitor::new() {
        Ok(monitor) => Some(monitor),

        Err(error) => {
            eprintln!("Error de almacenamiento: {error}");
            None
        }
    };

    let mut storage_counter: u32 = 0;

    // Actualización cada segundo.
    glib::timeout_add_seconds_local(1, move || {
        let metrics = monitor.refresh();

        // Actualizar batería cada 5 segundos.
        if storage_counter == 0 {
            match PowerMonitor::battery() {
                Some(battery) => {
                    battery_name.set_text(&format!("Batería · {}", battery.name));

                    match battery.percentage {
                        Some(level) => {
                            battery_level.set_text(&format!("{}%", level));

                            battery_bar.set_fraction(level as f64 / 100.0);

                            update_battery_color(&battery_level, level);
                        }

                        None => {
                            battery_level.set_text("--%");
                            battery_bar.set_fraction(0.0);
                            clear_battery_color(&battery_level);
                        }
                    }

                    let status = match battery.status.as_str() {
                        "Charging" => "Cargando",
                        "Discharging" => "Descargando",
                        "Full" => "Carga completa",
                        "Not charging" => "Sin cargar",
                        _ => "Desconocido",
                    };

                    battery_status.set_text(&format!("Estado: {}", status));
                }

                None => {
                    battery_name.set_text("Batería no detectada");

                    battery_level.set_text("--%");
                    battery_bar.set_fraction(0.0);
                    battery_status.set_text("Estado: no disponible");

                    clear_battery_color(&battery_level);
                }
            }
        }

        // Actualizar tiempo de actividad.
        match PowerMonitor::uptime() {
            Some(seconds) => {
                uptime_label.set_text(&PowerMonitor::format_uptime(seconds));
            }

            None => {
                uptime_label.set_text("No disponible");
            }
        }

        // Actualizar almacenamiento cada 5 segundos.
        if storage_counter % 5 == 0 {
            let root_disk = storage_monitor.as_mut().and_then(|storage| {
                storage
                    .refresh()
                    .into_iter()
                    .find(|disk| disk.mount_point == "/")
            });

            match root_disk {
                Some(disk) => {
                    disk_name.set_text("Almacenamiento principal");

                    disk_info.set_text(&format!("{} · {}", disk.name, disk.file_system));

                    disk_usage.set_text(&format!("Ocupación: {:.1}%", disk.usage_percent));

                    disk_bar.set_fraction((disk.usage_percent / 100.0).clamp(0.0, 1.0));

                    disk_capacity.set_text(&format!(
                        "{:.2} GiB / {:.2} GiB",
                        disk.used_gb, disk.total_gb
                    ));

                    disk_available.set_text(&format!("Disponible: {:.2} GiB", disk.available_gb));

                    update_color(&disk_usage, disk.usage_percent);
                }

                None => {
                    disk_name.set_text("Almacenamiento no disponible");

                    disk_info.set_text("--");
                    disk_usage.set_text("Ocupación: --%");
                    disk_capacity.set_text("-- GiB");
                    disk_available.set_text("Disponible: -- GiB");
                    disk_bar.set_fraction(0.0);

                    disk_usage.remove_css_class("normal");
                    disk_usage.remove_css_class("warning");
                    disk_usage.remove_css_class("critical");
                }
            }
        }

        storage_counter = (storage_counter + 1) % 5;

        match temperature_monitor.cpu_temperature() {
            Some(temp) => {
                temp_label.set_text(&format!("{:.0}°C", temp));

                temp_detail.set_text(&format!("Temperatura CPU: {:.1} °C", temp));

                update_temperature_color(&temp_label, temp);
                update_temperature_color(&temp_detail, temp);
            }

            None => {
                temp_label.set_text("--°C");
                temp_detail.set_text("Temperatura CPU: no disponible");

                for label in [&temp_label, &temp_detail] {
                    label.remove_css_class("temp-normal");
                    label.remove_css_class("temp-warm");
                    label.remove_css_class("temp-hot");
                    label.remove_css_class("temp-critical");
                }
            }
        }

        cpu_label.set_text(&format!("CPU {:.0}%", metrics.cpu_usage));

        ram_label.set_text(&format!("RAM {:.0}%", metrics.ram_usage));

        cpu_detail.set_text(&format!("Procesador: {:.1}%", metrics.cpu_usage));

        ram_detail.set_text(&format!("Memoria RAM: {:.1}%", metrics.ram_usage));

        ram_capacity.set_text(&format!(
            "{:.2} GiB / {:.2} GiB",
            metrics.ram_used_gb, metrics.ram_total_gb
        ));

        cpu_bar.set_fraction((metrics.cpu_usage as f64 / 100.0).clamp(0.0, 1.0));

        ram_bar.set_fraction((metrics.ram_usage / 100.0).clamp(0.0, 1.0));

        update_color(&cpu_label, metrics.cpu_usage as f64);

        update_color(&ram_label, metrics.ram_usage);

        glib::ControlFlow::Continue
    });

    // Cargar estilos externos.
    let css = CssProvider::new();

    css.load_from_data(include_str!("../assets/style.css"));

    gtk4::style_context_add_provider_for_display(
        &gtk4::prelude::WidgetExt::display(&window),
        &css,
        gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    window.set_child(Some(&container));
    window.present();
}

// Indicadores de consumo.
fn update_color(label: &Label, value: f64) {
    label.remove_css_class("normal");
    label.remove_css_class("warning");
    label.remove_css_class("critical");

    if value >= 85.0 {
        label.add_css_class("critical");
    } else if value >= 60.0 {
        label.add_css_class("warning");
    } else {
        label.add_css_class("normal");
    }
}

fn update_temperature_color(label: &Label, temp: f32) {
    label.remove_css_class("temp-normal");
    label.remove_css_class("temp-warm");
    label.remove_css_class("temp-hot");
    label.remove_css_class("temp-critical");

    if temp >= 90.0 {
        label.add_css_class("temp-critical");
    } else if temp >= 80.0 {
        label.add_css_class("temp-hot");
    } else if temp >= 65.0 {
        label.add_css_class("temp-warm");
    } else {
        label.add_css_class("temp-normal");
    }
}

fn clear_battery_color(label: &Label) {
    label.remove_css_class("normal");
    label.remove_css_class("warning");
    label.remove_css_class("critical");
}

fn update_battery_color(label: &Label, level: u8) {
    clear_battery_color(label);

    if level <= 15 {
        label.add_css_class("critical");
    } else if level <= 35 {
        label.add_css_class("warning");
    } else {
        label.add_css_class("normal");
    }
}
