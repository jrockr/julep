use std::rc::Rc;

use adw::prelude::*;
use adw::{ActionRow, PreferencesGroup, PreferencesPage};
use gtk::{Box, Button, Label, Orientation, ScrolledWindow, TextView, glib};

use crate::backend::compat;
use crate::backend::setup::{self, Status};
use crate::pages::confirm;

pub fn build() -> PreferencesPage {
    let page = PreferencesPage::new();

    let components = PreferencesGroup::builder()
        .title("Components")
        .description("The MacTahoe look on this machine")
        .build();
    page.add(&components);

    let compatibility = PreferencesGroup::builder()
        .title("Compatibility")
        .description("Features grey out when their environment is missing")
        .build();
    for check in compat::checks() {
        let row = ActionRow::builder()
            .title(check.feature)
            .subtitle(glib::markup_escape_text(&check.detail))
            .build();
        let badge = Label::new(Some(if check.ok { "supported" } else { "limited" }));
        badge.add_css_class(if check.ok { "success" } else { "warning" });
        row.add_suffix(&badge);
        compatibility.add(&row);
    }
    page.add(&compatibility);

    let rows: Rc<Vec<(ActionRow, Label)>> = Rc::new(
        setup::check_all()
            .into_iter()
            .map(|component| {
                let row = ActionRow::builder()
                    .title(glib::markup_escape_text(component.name))
                    .subtitle(glib::markup_escape_text(&component.description))
                    .build();
                let badge = Label::new(None);
                row.add_suffix(&badge);
                components.add(&row);
                (row, badge)
            })
            .collect(),
    );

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

    let populate: Rc<dyn Fn()> = Rc::new({
        let rows = rows.clone();
        let status = status.clone();
        move || {
            let components = setup::check_all();
            let mut applied = 0;
            for ((row, badge), component) in rows.iter().zip(&components) {
                let (text, class) = match component.status {
                    Status::Applied => {
                        applied += 1;
                        ("applied", "success")
                    }
                    Status::Missing => ("missing", "warning"),
                    Status::NotInstalled => ("not installed", "error"),
                };
                for existing in ["success", "warning", "error"] {
                    badge.remove_css_class(existing);
                }
                badge.add_css_class(class);
                badge.set_text(text);
                row.set_subtitle(&glib::markup_escape_text(&component.description));
            }
            status.set_text(&format!("{applied}/{} applied", components.len()));
        }
    });
    populate();

    check.connect_clicked({
        let populate = populate.clone();
        move |_| populate()
    });

    refresh.connect_clicked({
        let populate = populate.clone();
        let log_view = log_view.clone();
        move |_| {
            let buffer = log_view.buffer();
            let populate = populate.clone();
            confirm(
                "Re-apply the MacTahoe look?",
                "Theme, panel, menu, dock and launcher will be re-applied.",
                move || {
                    for line in setup::apply_all() {
                        buffer.insert(&mut buffer.end_iter(), &format!("{line}\n"));
                    }
                    populate();
                },
            );
        }
    });

    page
}
