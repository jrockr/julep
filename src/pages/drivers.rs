use std::sync::mpsc;
use std::time::Duration;

use adw::prelude::*;
use adw::{ActionRow, PreferencesGroup, PreferencesPage};
use gtk::{Box, Button, Label, Orientation, ScrolledWindow, TextView, glib};

use crate::backend::compat;
use crate::backend::drivers::{self, State};

fn state_class(state: State) -> &'static str {
    match state {
        State::Ok => "success",
        State::Info => "accent",
        State::Warn => "warning",
        State::Missing => "error",
    }
}

pub fn build() -> PreferencesPage {
    let page = PreferencesPage::new();

    let group = PreferencesGroup::builder()
        .title(glib::markup_escape_text("Devices & drivers"))
        .build();
    for row in drivers::collect() {
        let action = ActionRow::builder()
            .title(row.name)
            .subtitle(glib::markup_escape_text(&row.detail))
            .build();
        let dot = Label::new(Some("●"));
        dot.add_css_class(state_class(row.state));
        action.add_prefix(&dot);
        group.add(&action);
    }
    page.add(&group);

    let log_view = TextView::builder().editable(false).monospace(true).build();
    let log_scroll = ScrolledWindow::builder()
        .min_content_height(120)
        .child(&log_view)
        .build();
    let log_group = PreferencesGroup::builder().title("Log").build();
    log_group.add(&log_scroll);
    page.add(&log_group);

    let check = Button::with_label("Check firmware updates");
    check.add_css_class("pill");
    if !compat::fwupd_available() {
        check.set_sensitive(false);
        check.set_tooltip_text(Some("fwupdmgr is not installed"));
    }
    let actions = Box::new(Orientation::Horizontal, 8);
    actions.set_halign(gtk::Align::End);
    actions.append(&check);
    let action_group = PreferencesGroup::new();
    action_group.add(&actions);
    page.add(&action_group);

    check.connect_clicked({
        let buffer = log_view.buffer();
        move |_| {
            let buffer = buffer.clone();
            crate::pages::confirm(
                "Check firmware updates?",
                "Runs fwupdmgr with administrator rights.",
                move || {
                    let (tx, rx) = mpsc::channel::<Option<String>>();
                    std::thread::spawn(move || {
                        drivers::fwupd_check(&mut |line| {
                            let _ = tx.send(Some(line));
                        });
                        let _ = tx.send(None);
                    });
                    let buffer = buffer.clone();
                    glib::timeout_add_local(Duration::from_millis(100), move || {
                        while let Ok(message) = rx.try_recv() {
                            match message {
                                Some(line) => {
                                    buffer.insert(&mut buffer.end_iter(), &format!("{line}\n"));
                                }
                                None => return glib::ControlFlow::Break,
                            }
                        }
                        glib::ControlFlow::Continue
                    });
                },
            );
        }
    });

    page
}
