use adw::prelude::*;
use adw::{AboutDialog, ApplicationWindow, HeaderBar, ToolbarView};
use gtk::{
    Box, Image, Label, ListBox, ListBoxRow, MenuButton, Orientation, SelectionMode, Separator,
    Stack, gio,
};

use crate::pages;

pub fn new_window(app: &adw::Application) -> ApplicationWindow {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("Julep")
        .default_width(960)
        .default_height(640)
        .build();

    let header = HeaderBar::new();

    let about = gio::SimpleAction::new("about", None);
    about.connect_activate({
        let window = window.clone();
        move |_, _| {
            let dialog = AboutDialog::builder()
                .application_name("Julep")
                .application_icon("julep")
                .version(env!("CARGO_PKG_VERSION"))
                .comments("Mac-inspired desktop toolbox for Linux Mint")
                .developer_name("Joydeep Majumdar")
                .license_type(gtk::License::MitX11)
                .build();
            dialog.present(Some(&window));
        }
    });
    window.add_action(&about);

    let menu = gio::Menu::new();
    menu.append(Some("About Julep"), Some("win.about"));
    let menu_button = MenuButton::builder()
        .icon_name("open-menu-symbolic")
        .menu_model(&menu)
        .build();
    header.pack_end(&menu_button);

    let stack = Stack::builder()
        .transition_type(gtk::StackTransitionType::Crossfade)
        .hexpand(true)
        .vexpand(true)
        .build();

    let sidebar = ListBox::builder()
        .selection_mode(SelectionMode::Single)
        .width_request(220)
        .build();
    sidebar.add_css_class("navigation-sidebar");

    let entries: [(&str, &str, adw::PreferencesPage); 6] = [
        (
            "Theme",
            "preferences-desktop-theme-symbolic",
            pages::theme::build(),
        ),
        (
            "Setup",
            "applications-system-symbolic",
            pages::setup::build(),
        ),
        ("Cleaner", "user-trash-symbolic", pages::cleaner::build()),
        ("Debloat", "edit-delete-symbolic", pages::debloat::build()),
        (
            "System Info",
            "dialog-information-symbolic",
            pages::info::build(),
        ),
        (
            "Drivers",
            "applications-engineering-symbolic",
            pages::drivers::build(),
        ),
    ];

    for (i, (name, icon, page)) in entries.iter().enumerate() {
        let row = ListBoxRow::new();
        let hbox = Box::new(Orientation::Horizontal, 12);
        hbox.append(&Image::from_icon_name(icon));
        hbox.append(&Label::new(Some(name)));
        row.set_child(Some(&hbox));
        sidebar.append(&row);
        stack.add_titled(page, Some(&format!("page{i}")), name);
    }

    sidebar.connect_row_selected({
        let stack = stack.clone();
        move |_, row| {
            if let Some(row) = row {
                stack.set_visible_child_name(&format!("page{}", row.index()));
            }
        }
    });
    // Start page: first by default; JULEP_PAGE selects one (used for screenshots).
    let start = std::env::var("JULEP_PAGE")
        .ok()
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(0);
    if let Some(row) = sidebar.row_at_index(start) {
        sidebar.select_row(Some(&row));
    }

    let content = Box::new(Orientation::Horizontal, 0);
    content.append(&sidebar);
    content.append(&Separator::new(Orientation::Vertical));
    content.append(&stack);

    let toolbar = ToolbarView::new();
    toolbar.add_top_bar(&header);
    toolbar.set_content(Some(&content));
    window.set_content(Some(&toolbar));

    window
}
