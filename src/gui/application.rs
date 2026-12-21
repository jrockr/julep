use adw::prelude::*;
use gtk::glib;

use crate::gui::window;

pub fn run() -> glib::ExitCode {
    let app = adw::Application::builder()
        .application_id("org.julep.Toolbox")
        .build();
    app.connect_activate(|app| {
        gtk::Window::set_default_icon_name("julep");
        let window = window::new_window(app);
        window.present();
    });
    app.run()
}
