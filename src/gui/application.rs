use adw::prelude::*;
use gtk::glib;

use crate::gui::window;

pub fn run() -> glib::ExitCode {
    gtk::Window::set_default_icon_name("julep");
    let app = adw::Application::builder()
        .application_id("org.julep.Toolbox")
        .build();
    app.connect_activate(|app| {
        let window = window::new_window(app);
        window.present();
    });
    app.run()
}
