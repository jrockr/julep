use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc;
use std::time::Duration;

use adw::prelude::*;
use adw::{ActionRow, AlertDialog, PreferencesGroup, PreferencesPage};
use gtk::{Box, Button, CheckButton, Label, Orientation, ScrolledWindow, TextView, glib};

use crate::backend::cleaner::{self, TargetId};
use crate::backend::compat;

enum Msg {
    Line(String),
    Done(u64),
}

pub fn build() -> PreferencesPage {
    let page = PreferencesPage::new();

    let targets = PreferencesGroup::builder()
        .title("Targets")
        .description("Scan first - nothing is removed without a confirmation.")
        .build();
    page.add(&targets);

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
    let scan_button = Button::with_label("Scan");
    scan_button.add_css_class("pill");
    let clean_button = Button::with_label("Clean");
    clean_button.add_css_class("destructive-action");
    clean_button.add_css_class("pill");
    clean_button.set_sensitive(false);

    let actions = Box::new(Orientation::Horizontal, 8);
    actions.set_halign(gtk::Align::End);
    actions.append(&status);
    actions.append(&scan_button);
    actions.append(&clean_button);
    let action_group = PreferencesGroup::new();
    action_group.add(&actions);
    page.add(&action_group);

    let rows: Rc<RefCell<Vec<ActionRow>>> = Rc::new(RefCell::new(Vec::new()));
    let checks: Rc<RefCell<Vec<(TargetId, CheckButton)>>> = Rc::new(RefCell::new(Vec::new()));

    let populate: Rc<dyn Fn()> = Rc::new({
        let targets = targets.clone();
        let rows = rows.clone();
        let checks = checks.clone();
        let clean_button = clean_button.clone();
        move || {
            for row in rows.borrow_mut().drain(..) {
                targets.remove(&row);
            }
            checks.borrow_mut().clear();
            for result in cleaner::scan() {
                let row = ActionRow::builder()
                    .title(result.name)
                    .subtitle(&result.description)
                    .build();
                let check = CheckButton::new();
                check.set_active(result.size_bytes > 0);
                check.set_valign(gtk::Align::Center);
                if !compat::target_available(result.id) {
                    check.set_sensitive(false);
                    check.set_active(false);
                    row.set_sensitive(false);
                }
                row.add_prefix(&check);
                let size = Label::new(Some(&cleaner::human_size(result.size_bytes)));
                size.add_css_class("dim-label");
                row.add_suffix(&size);
                targets.add(&row);
                rows.borrow_mut().push(row);
                checks.borrow_mut().push((result.id, check));
            }
            clean_button.set_sensitive(true);
        }
    });

    scan_button.connect_clicked({
        let populate = populate.clone();
        let status = status.clone();
        move |_| {
            populate();
            status.set_text("Scanned");
        }
    });

    clean_button.connect_clicked({
        let checks = checks.clone();
        let populate = populate.clone();
        let clean_button = clean_button.clone();
        let buffer = log_view.buffer();
        let status = status.clone();
        move |_| {
            let ids: Vec<TargetId> = checks
                .borrow()
                .iter()
                .filter(|(_, check)| check.is_active())
                .map(|(id, _)| *id)
                .collect();
            if ids.is_empty() {
                return;
            }
            let dialog = AlertDialog::builder()
                .heading("Clean selected targets?")
                .body("Targets marked as root will ask for your password.")
                .build();
            dialog.add_response("cancel", "Cancel");
            dialog.add_response("clean", "Clean");
            dialog.set_response_appearance("clean", adw::ResponseAppearance::Destructive);
            dialog.set_close_response("cancel");
            dialog.set_default_response(Some("clean"));

            let populate = populate.clone();
            let clean_button = clean_button.clone();
            let buffer = buffer.clone();
            let status = status.clone();
            dialog.choose(
                None::<&gtk::Window>,
                None::<&gtk::gio::Cancellable>,
                move |response| {
                    if response != "clean" {
                        return;
                    }
                    let ids = ids.clone();
                    let (tx, rx) = mpsc::channel::<Msg>();
                    std::thread::spawn(move || {
                        let summary = cleaner::clean(&ids, &mut |line| {
                            let _ = tx.send(Msg::Line(line));
                        });
                        let _ = tx.send(Msg::Done(summary.bytes));
                    });

                    let buffer = buffer.clone();
                    let populate = populate.clone();
                    let clean_button = clean_button.clone();
                    let status = status.clone();
                    clean_button.set_sensitive(false);
                    glib::timeout_add_local(Duration::from_millis(100), move || {
                        while let Ok(message) = rx.try_recv() {
                            match message {
                                Msg::Line(line) => {
                                    buffer.insert(&mut buffer.end_iter(), &format!("{line}\n"));
                                }
                                Msg::Done(bytes) => {
                                    let body = format!(
                                        "Recovered {} of disk space",
                                        cleaner::human_size(bytes)
                                    );
                                    status.set_text(&body);
                                    let notification = gtk::gio::Notification::new("Julep");
                                    notification.set_title("Optimization complete");
                                    notification.set_body(Some(&body));
                                    if let Some(app) = gtk::gio::Application::default() {
                                        app.send_notification(Some("julep-clean"), &notification);
                                    }
                                    populate();
                                    return glib::ControlFlow::Break;
                                }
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
