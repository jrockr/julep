use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;
use adw::{ActionRow, PreferencesGroup, PreferencesPage};
use gtk::glib;
use gtk::{Box, Button, Label, Orientation, ScrolledWindow, TextView};

use crate::backend::setup::{self, Status};

pub fn build() -> PreferencesPage {
    let page = PreferencesPage::new();

    let components = PreferencesGroup::builder()
        .title("Components")
        .description("The MacTahoe look on this machine")
        .build();
    page.add(&components);

    let log_view = TextView::builder().editable(false).monospace(true).build();
    let log_scroll = ScrolledWindow::builder()
        .min_content_height(120)
        .child(&log_view)
        .build();
    let log_group = PreferencesGroup::builder().title("Log").build();
    log_group.add(&log_scroll);
    page.add(&log_group);

    let status = Label::new(None);
    status.add_css_class("dim-label");
    let check = Button::with_label("Check");
    check.add_css_class("pill");
    let refresh = Button::with_label("Refresh");
    refresh.add_css_class("suggested-action");
    refresh.add_css_class("pill");

    let actions = Box::new(Orientation::Horizontal, 8);
    actions.set_halign(gtk::Align::End);
    actions.append(&status);
    actions.append(&check);
    actions.append(&refresh);
    let action_group = PreferencesGroup::new();
    action_group.add(&actions);
    page.add(&action_group);

    let rows: Rc<RefCell<Vec<ActionRow>>> = Rc::new(RefCell::new(Vec::new()));
    let populate: Rc<dyn Fn()> = Rc::new({
        let components = components.clone();
        let rows = rows.clone();
        move || {
            for row in rows.borrow_mut().drain(..) {
                components.remove(&row);
            }
            for component in setup::check_all() {
                let row = ActionRow::builder()
                    .title(glib::markup_escape_text(component.name))
                    .subtitle(glib::markup_escape_text(&component.description))
                    .build();
                let (text, class) = match component.status {
                    Status::Applied => ("applied", "success"),
                    Status::Missing => ("missing", "warning"),
                    Status::NotInstalled => ("not installed", "error"),
                };
                let badge = Label::new(Some(text));
                badge.add_css_class(class);
                row.add_suffix(&badge);
                components.add(&row);
                rows.borrow_mut().push(row);
            }
        }
    });
    populate();

    check.connect_clicked({
        let populate = populate.clone();
        move |_| populate()
    });

    refresh.connect_clicked({
        let populate = populate.clone();
        let buffer = log_view.buffer();
        let status = status.clone();
        move |_| {
            for line in setup::apply_all() {
                buffer.insert(&mut buffer.end_iter(), &format!("{line}\n"));
            }
            status.set_text("Refreshed");
            populate();
        }
    });

    page
}
