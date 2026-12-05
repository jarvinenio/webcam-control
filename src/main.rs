mod camera;
mod ui;

use gtk::prelude::*;
use std::rc::Rc;

fn main() -> gtk::glib::ExitCode {
    let app = gtk::Application::builder()
        .application_id("io.github.webcam_control")
        .build();
    app.connect_activate(|app| {
        ui::install_css();
        let window = gtk::ApplicationWindow::builder()
            .application(app)
            .title("Webcam Control")
            .default_width(620)
            .default_height(600)
            .build();
        window.set_child(Some(&ui::build(Rc::new(camera::V4lBackend))));
        window.present();
    });
    app.run()
}
