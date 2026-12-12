mod services;

use gtk4::prelude::*;
use gtk4::{
    Application, ApplicationWindow, Box as GtkBox, Button, CssProvider, Label, Orientation,
    ProgressBar, Revealer, RevealerTransitionType, glib,
};

use gtk4_layer_shell::{Edge, Layer, LayerShell};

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

    details.append(&footer);

    // Animación de expansión.
    let revealer = Revealer::new();

    revealer.set_transition_type(RevealerTransitionType::SlideDown);

    revealer.set_transition_duration(250);
    revealer.set_child(Some(&details));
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

    // Actualización cada segundo.
    glib::timeout_add_seconds_local(1, move || {
        let metrics = monitor.refresh();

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
