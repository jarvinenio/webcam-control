use crate::camera::{Backend, Kind};
use gtk::prelude::*;
use std::rc::Rc;

pub fn install_css() {
    let provider = gtk::CssProvider::new();
    provider.load_from_data(
        r#"
        window {
            background-color: @theme_bg_color;
        }

        #root {
            background-color: @theme_bg_color;
        }

        .kicker {
            color: alpha(@theme_fg_color, 0.58);
            font-size: 0.78em;
            font-weight: 500;
        }

        .page-title {
            font-size: 1.85em;
            font-weight: 500;
        }

        .header-meta {
            color: alpha(@theme_fg_color, 0.58);
            font-size: 0.82em;
        }

        .panel-title {
            font-size: 1.05em;
            font-weight: 500;
        }

        .panel-caption {
            color: alpha(@theme_fg_color, 0.62);
            font-size: 0.86em;
        }

        .muted {
            color: alpha(@theme_fg_color, 0.62);
        }

        .surface {
            background: @theme_base_color;
            border: 1px solid alpha(@theme_fg_color, 0.1);
            border-radius: 14px;
        }

        .device-panel {
            padding: 16px;
        }

        .device-mark {
            color: #d7a24a;
            font-size: 1.15em;
            font-weight: 600;
        }

        .control-row {
            min-height: 44px;
            padding: 6px 16px;
            border-radius: 8px;
        }

        .control-row + .control-row {
            border-top: 1px solid alpha(@theme_fg_color, 0.08);
        }

        .control-row:hover {
            background-color: alpha(@theme_fg_color, 0.04);
        }

        .control-name {
            font-size: 0.96em;
        }

        .control-value {
            min-width: 128px;
        }

        .controls-panel {
            padding: 8px 0;
        }

        .controls-heading {
            padding: 0 4px 8px;
            color: alpha(@theme_fg_color, 0.62);
            font-size: 0.82em;
            font-weight: 500;
        }

        .status {
            padding: 10px 14px;
            border-radius: 8px;
            background-color: alpha(@theme_fg_color, 0.05);
            font-size: 0.86em;
        }

        .error {
            color: @error_color;
            background-color: alpha(@error_color, 0.12);
        }

        .empty-state {
            padding: 48px 32px;
        }

        .empty-mark {
            color: alpha(@theme_fg_color, 0.48);
            font-size: 2em;
        }

        button.suggested-action {
            background-color: #d7a24a;
            color: #201a12;
        }

        button.suggested-action:hover {
            background-color: #e2b15c;
        }
        "#,
    );
    if let Some(display) = gtk::gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

pub fn build(backend: Rc<dyn Backend>) -> gtk::Box {
    let root = gtk::Box::new(gtk::Orientation::Vertical, 24);
    root.set_widget_name("root");
    root.set_margin_top(32);
    root.set_margin_bottom(32);
    root.set_margin_start(32);
    root.set_margin_end(32);

    let header = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    header.set_vexpand(false);
    let title_block = gtk::Box::new(gtk::Orientation::Vertical, 4);
    let kicker = gtk::Label::new(Some("Webcam control"));
    kicker.add_css_class("kicker");
    kicker.set_xalign(0.0);
    title_block.append(&kicker);
    let title = gtk::Label::new(Some("Tune your camera"));
    title.set_widget_name("page-title");
    title.add_css_class("page-title");
    title.set_xalign(0.0);
    title_block.append(&title);
    header.append(&title_block);
    let meta = gtk::Label::new(Some("Linux · V4L2"));
    meta.add_css_class("header-meta");
    meta.set_valign(gtk::Align::Center);
    meta.set_halign(gtk::Align::End);
    meta.set_hexpand(true);
    header.append(&meta);
    root.append(&header);

    let device_section = gtk::Box::new(gtk::Orientation::Vertical, 12);
    device_section.add_css_class("surface");
    device_section.add_css_class("device-panel");
    let device_header = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let device_mark = gtk::Label::new(Some("◉"));
    device_mark.add_css_class("device-mark");
    device_header.append(&device_mark);
    let device_title = gtk::Label::new(Some("Camera source"));
    device_title.add_css_class("panel-title");
    device_title.set_xalign(0.0);
    device_header.append(&device_title);
    let device_caption = gtk::Label::new(Some("Select the device to adjust"));
    device_caption.add_css_class("panel-caption");
    device_caption.set_halign(gtk::Align::End);
    device_caption.set_hexpand(true);
    device_header.append(&device_caption);
    device_section.append(&device_header);

    let toolbar = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    let devices = gtk::DropDown::from_strings(&[]);
    devices.set_widget_name("devices");
    devices.set_hexpand(true);
    devices.set_tooltip_text(Some("Select a camera"));
    let refresh = gtk::Button::from_icon_name("view-refresh-symbolic");
    refresh.set_label("Refresh cameras");
    refresh.add_css_class("suggested-action");
    refresh.set_tooltip_text(Some("Refresh cameras"));
    toolbar.append(&devices);
    toolbar.append(&refresh);
    device_section.append(&toolbar);
    root.append(&device_section);

    let status = gtk::Label::new(None);
    status.set_widget_name("status");
    status.add_css_class("status");
    status.add_css_class("muted");
    status.set_wrap(true);
    status.set_xalign(0.0);
    root.append(&status);

    let scroll = gtk::ScrolledWindow::builder().vexpand(true).build();
    scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    let controls = gtk::Box::new(gtk::Orientation::Vertical, 16);
    controls.set_widget_name("controls");
    scroll.set_child(Some(&controls));
    root.append(&scroll);

    let paths = Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
    {
        let paths = paths.clone();
        let backend = backend.clone();
        let controls = controls.downgrade();
        let status = status.downgrade();
        devices.connect_selected_notify(move |devices| {
            if let (Some(controls), Some(status)) = (controls.upgrade(), status.upgrade()) {
                let path = paths.borrow().get(devices.selected() as usize).cloned();
                show_controls(&controls, &status, backend.clone(), path.as_deref(), None);
            }
        });
    }
    {
        let devices = devices.downgrade();
        let status = status.downgrade();
        let controls = controls.downgrade();
        let paths = paths.clone();
        let backend = backend.clone();
        refresh.connect_clicked(move |_| {
            if let (Some(devices), Some(status), Some(controls)) =
                (devices.upgrade(), status.upgrade(), controls.upgrade())
            {
                load_devices(&devices, &controls, &status, &paths, backend.clone());
            }
        });
    }
    load_devices(&devices, &controls, &status, &paths, backend);
    root
}

fn clear(container: &gtk::Box) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
}

fn load_devices(
    devices: &gtk::DropDown,
    controls: &gtk::Box,
    status: &gtk::Label,
    paths: &std::cell::RefCell<Vec<String>>,
    backend: Rc<dyn Backend>,
) {
    let previous = paths.borrow().get(devices.selected() as usize).cloned();
    match backend.cameras() {
        Ok(cameras) => {
            let labels: Vec<String> = cameras
                .iter()
                .map(|c| format!("{} ({})", c.name, c.path))
                .collect();
            let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
            *paths.borrow_mut() = cameras.iter().map(|c| c.path.clone()).collect();
            let model = gtk::StringList::new(&labels);
            devices.set_model(Some(&model));
            let selected = previous
                .and_then(|path| cameras.iter().position(|c| c.path == path))
                .unwrap_or(0);
            if cameras.is_empty() {
                show_controls(controls, status, backend, None, None);
            } else {
                devices.set_selected(selected as u32);
                show_controls(
                    controls,
                    status,
                    backend,
                    Some(&cameras[selected].path),
                    None,
                );
            }
        }
        Err(error) => {
            paths.borrow_mut().clear();
            devices.set_model(Some(&gtk::StringList::new(&[])));
            clear(controls);
            status.set_text(&format!("Could not find video devices: {error}"));
        }
    }
}

fn show_controls(
    container: &gtk::Box,
    status: &gtk::Label,
    backend: Rc<dyn Backend>,
    path: Option<&str>,
    message: Option<String>,
) {
    clear(container);
    let Some(path) = path else {
        status.set_text("No video device selected. Connect a webcam and refresh.");
        status.add_css_class("muted");
        status.remove_css_class("error");
        let empty = gtk::Box::new(gtk::Orientation::Vertical, 12);
        empty.add_css_class("surface");
        empty.add_css_class("empty-state");
        let mark = gtk::Label::new(Some("◌"));
        mark.add_css_class("empty-mark");
        mark.set_halign(gtk::Align::Center);
        empty.append(&mark);
        let title = gtk::Label::new(Some("No camera selected"));
        title.add_css_class("page-title");
        title.set_halign(gtk::Align::Center);
        title.set_xalign(0.5);
        let details = gtk::Label::new(Some(
            "Connect a webcam, then use Refresh to discover available devices.",
        ));
        details.add_css_class("muted");
        details.set_wrap(true);
        details.set_justify(gtk::Justification::Center);
        empty.append(&title);
        empty.append(&details);
        container.append(&empty);
        return;
    };
    match backend.controls(path) {
        Ok(controls) => {
            status.remove_css_class("error");
            status.add_css_class("muted");
            status.set_text(message.as_deref().unwrap_or(if controls.is_empty() {
                "No supported controls found on this device."
            } else {
                "Changes apply immediately. Available controls depend on the camera."
            }));
            let heading = gtk::Label::new(Some("Camera controls"));
            heading.add_css_class("controls-heading");
            heading.set_xalign(0.0);
            container.append(&heading);

            let section = gtk::Box::new(gtk::Orientation::Vertical, 0);
            section.add_css_class("surface");
            section.add_css_class("controls-panel");
            let no_controls = controls.is_empty();
            for control in controls {
                let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
                row.add_css_class("control-row");
                let label = gtk::Label::new(Some(&control.name));
                label.add_css_class("control-name");
                label.set_xalign(0.0);
                label.set_hexpand(true);
                label.set_width_chars(20);
                row.append(&label);
                let can_edit = control.writable && control.value.is_some();
                let write = {
                    let container = container.downgrade();
                    let status = status.downgrade();
                    let backend = backend.clone();
                    let path = path.to_owned();
                    let control = control.clone();
                    move |value| {
                        let error = backend
                            .set(&path, &control, value)
                            .err()
                            .map(|error| format!("Could not change {}: {error}", control.name));
                        if let (Some(container), Some(status)) =
                            (container.upgrade(), status.upgrade())
                        {
                            show_controls(&container, &status, backend.clone(), Some(&path), error);
                        }
                    }
                };
                match &control.kind {
                    Kind::Integer { min, max, step }
                        if *min >= -(1_i64 << 53) && *max <= (1_i64 << 53) && min <= max =>
                    {
                        let spin =
                            gtk::SpinButton::with_range(*min as f64, *max as f64, *step as f64);
                        spin.set_widget_name(&format!("control-{}", control.id));
                        spin.add_css_class("control-value");
                        spin.set_value(control.value.unwrap_or(*min) as f64);
                        spin.set_sensitive(can_edit);
                        spin.connect_value_changed(move |spin| write(spin.value() as i64));
                        row.append(&spin);
                    }
                    Kind::Boolean => {
                        let toggle = gtk::Switch::new();
                        toggle.set_widget_name(&format!("control-{}", control.id));
                        toggle.add_css_class("control-value");
                        toggle.set_active(control.value == Some(1));
                        toggle.set_sensitive(can_edit);
                        toggle.connect_active_notify(move |toggle| {
                            write(i64::from(toggle.is_active()))
                        });
                        row.append(&toggle);
                    }
                    Kind::Menu(items) => {
                        let names: Vec<&str> =
                            items.iter().map(|(_, name)| name.as_str()).collect();
                        let menu = gtk::DropDown::from_strings(&names);
                        menu.set_widget_name(&format!("control-{}", control.id));
                        menu.add_css_class("control-value");
                        let selected = control
                            .value
                            .and_then(|value| items.iter().position(|(id, _)| *id == value));
                        menu.set_selected(
                            selected
                                .map(|index| index as u32)
                                .unwrap_or(gtk::INVALID_LIST_POSITION),
                        );
                        menu.set_sensitive(can_edit && selected.is_some());
                        let items = items.clone();
                        menu.connect_selected_notify(move |menu| {
                            if let Some((value, _)) = items.get(menu.selected() as usize) {
                                write(*value);
                            }
                        });
                        row.append(&menu);
                    }
                    _ => {
                        let unsupported = gtk::Label::new(Some("Unsupported"));
                        unsupported.add_css_class("muted");
                        row.append(&unsupported);
                    }
                }
                if control.value.is_none() {
                    let unavailable = gtk::Label::new(Some("Unavailable"));
                    unavailable.add_css_class("muted");
                    row.append(&unavailable);
                }
                section.append(&row);
            }
            if no_controls {
                let empty =
                    gtk::Label::new(Some("This camera does not expose supported controls."));
                empty.add_css_class("muted");
                empty.set_xalign(0.0);
                section.append(&empty);
            }
            container.append(&section);
        }
        Err(error) => {
            status.remove_css_class("muted");
            status.add_css_class("error");
            status.set_text(&format!(
                "Could not open {path}: {error}. Check device permissions and availability."
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::{Camera, Control};
    use std::{cell::RefCell, io};

    #[derive(Default)]
    struct Mock {
        writes: RefCell<Vec<(u32, i64)>>,
    }

    impl Backend for Mock {
        fn cameras(&self) -> io::Result<Vec<Camera>> {
            Ok(vec![Camera {
                path: "/mock/video0".into(),
                name: "Test camera".into(),
            }])
        }
        fn controls(&self, _: &str) -> io::Result<Vec<Control>> {
            Ok(vec![
                Control {
                    id: 1,
                    name: "Auto".into(),
                    kind: Kind::Boolean,
                    value: Some(1),
                    writable: true,
                },
                Control {
                    id: 2,
                    name: "Sharpness".into(),
                    kind: Kind::Integer {
                        min: 0,
                        max: 10,
                        step: 1,
                    },
                    value: Some(3),
                    writable: true,
                },
                Control {
                    id: 3,
                    name: "Mode".into(),
                    kind: Kind::Menu(vec![(0, "Auto".into()), (3, "Manual".into())]),
                    value: Some(0),
                    writable: true,
                },
                Control {
                    id: 4,
                    name: "Unavailable".into(),
                    kind: Kind::Boolean,
                    value: None,
                    writable: false,
                },
            ])
        }
        fn set(&self, _: &str, control: &Control, value: i64) -> io::Result<()> {
            self.writes.borrow_mut().push((control.id, value));
            if control.id == 3 {
                Err(io::Error::other("test error"))
            } else {
                Ok(())
            }
        }
    }

    struct Unavailable(bool);

    impl Backend for Unavailable {
        fn cameras(&self) -> io::Result<Vec<Camera>> {
            Ok(if self.0 {
                vec![Camera {
                    path: "/mock/video0".into(),
                    name: "Inaccessible camera".into(),
                }]
            } else {
                vec![]
            })
        }

        fn controls(&self, _: &str) -> io::Result<Vec<Control>> {
            Err(io::Error::new(io::ErrorKind::PermissionDenied, "denied"))
        }

        fn set(&self, _: &str, _: &Control, _: i64) -> io::Result<()> {
            panic!("Unavailable devices must not be written")
        }
    }

    fn find(widget: &gtk::Widget, name: &str) -> Option<gtk::Widget> {
        if widget.widget_name() == name {
            return Some(widget.clone());
        }
        let mut child = widget.first_child();
        while let Some(current) = child {
            if let Some(found) = find(&current, name) {
                return Some(found);
            }
            child = current.next_sibling();
        }
        None
    }

    #[test]
    fn renders_controls_and_applies_user_changes_without_initial_writes() {
        gtk::init().expect("GUI tests require a display (use xvfb-run)");
        let mock = Rc::new(Mock::default());
        let root = build(mock.clone());
        let widget = root.upcast_ref::<gtk::Widget>();
        assert!(mock.writes.borrow().is_empty());
        let disabled = find(widget, "control-4").unwrap();
        assert!(!disabled.is_sensitive());
        let spin = find(widget, "control-2")
            .unwrap()
            .downcast::<gtk::SpinButton>()
            .unwrap();
        spin.set_value(5.0);
        assert_eq!(&*mock.writes.borrow(), &[(2, 5)]);
        let toggle = find(widget, "control-1")
            .unwrap()
            .downcast::<gtk::Switch>()
            .unwrap();
        toggle.set_active(false);
        assert_eq!(&*mock.writes.borrow(), &[(2, 5), (1, 0)]);
        let menu = find(widget, "control-3")
            .unwrap()
            .downcast::<gtk::DropDown>()
            .unwrap();
        menu.set_selected(1);
        assert_eq!(&*mock.writes.borrow(), &[(2, 5), (1, 0), (3, 3)]);
        let status = find(widget, "status")
            .unwrap()
            .downcast::<gtk::Label>()
            .unwrap();
        assert!(status.text().contains("test error"));

        let empty = build(Rc::new(Unavailable(false)));
        let status = find(empty.upcast_ref(), "status")
            .unwrap()
            .downcast::<gtk::Label>()
            .unwrap();
        assert!(status.text().contains("No video device"));

        let inaccessible = build(Rc::new(Unavailable(true)));
        let status = find(inaccessible.upcast_ref(), "status")
            .unwrap()
            .downcast::<gtk::Label>()
            .unwrap();
        assert!(status.text().contains("denied"));
    }
}
