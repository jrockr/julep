use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc;
use std::time::Duration;

use crate::backend::cleaner::human_size;
use crate::backend::debloat;
use adw::prelude::*;
use adw::{ActionRow, AlertDialog, ExpanderRow, PreferencesGroup, PreferencesPage};
use gtk::{Box, Button, CheckButton, Label, Orientation, ScrolledWindow, TextView, glib};

pub fn build() -> PreferencesPage {
    let page = PreferencesPage::new();

    let presets = PreferencesGroup::builder()
        .title("Presets")
        .description("Core desktop packages are protected and never removed. Preview every package before removing.")
        .build();
    page.add(&presets);

    let checks: Rc<RefCell<Vec<(String, CheckButton)>>> = Rc::new(RefCell::new(Vec::new()));

    for scan in debloat::scan_all() {
        let expander = ExpanderRow::builder()
            .title(glib::markup_escape_text(scan.name))
            .subtitle(glib::markup_escape_text(&format!(
                "{} · {} package(s) · {}",
                scan.description,
                scan.packages.len(),
                human_size(scan.total_size())
            )))
            .build();
        for (package, size) in &scan.packages {
            let row = ActionRow::builder().title(package).build();
            let check = CheckButton::new();
            check.set_active(true);
            check.set_valign(gtk::Align::Center);
            if !scan.conflicts.is_empty() {
                check.set_sensitive(false);
                check.set_active(false);
            }
            row.add_prefix(&check);
            let size_label = Label::new(Some(&human_size(*size)));
            size_label.add_css_class("dim-label");
            row.add_suffix(&size_label);
            expander.add_row(&row);
            checks.borrow_mut().push((package.clone(), check));
        }
        if !scan.conflicts.is_empty() {
            let row = ActionRow::builder()
                .title(format!("Would also remove: {}", scan.conflicts.join(", ")))
                .build();
            row.add_css_class("error");
            expander.add_row(&row);
        }
        presets.add(&expander);
    }

    let log_view = TextView::builder().editable(false).monospace(true).build();
    let log_scroll = ScrolledWindow::builder()
        .min_content_height(120)
        .child(&log_view)
        .build();
    let log_group = PreferencesGroup::builder().title("Log").build();
    log_group.add(&log_scroll);
    page.add(&log_group);

    let select_all = Button::with_label("Select all");
    select_all.add_css_class("pill");
    let select_none = Button::with_label("Select none");
    select_none.add_css_class("pill");
    let remove = Button::with_label("Remove selected");
    remove.add_css_class("destructive-action");
    remove.add_css_class("pill");
    let actions = Box::new(Orientation::Horizontal, 8);
    actions.set_halign(gtk::Align::End);
    actions.append(&select_all);
    actions.append(&select_none);
    actions.append(&remove);
    let action_group = PreferencesGroup::new();
    action_group.add(&actions);
    page.add(&action_group);

    select_all.connect_clicked({
        let checks = checks.clone();
        move |_| {
            for (_, check) in checks.borrow().iter() {
                if check.is_sensitive() {
                    check.set_active(true);
                }
            }
        }
    });

    select_none.connect_clicked({
        let checks = checks.clone();
        move |_| {
            for (_, check) in checks.borrow().iter() {
                check.set_active(false);
            }
        }
    });

    remove.connect_clicked({
        let checks = checks.clone();
        let buffer = log_view.buffer();
        move |_| {
            let packages: Vec<String> = checks
                .borrow()
                .iter()
                .filter(|(_, check)| check.is_active())
                .map(|(package, _)| package.clone())
                .collect();
            if packages.is_empty() {
                return;
            }
            let preview = packages
                .iter()
                .take(12)
                .cloned()
                .collect::<Vec<_>>()
                .join(", ");
            let more = if packages.len() > 12 { ", …" } else { "" };
            let dialog = AlertDialog::builder()
                .heading(format!("Remove {} package(s)?", packages.len()))
                .body(format!("{preview}{more}"))
                .build();
            dialog.add_response("cancel", "Cancel");
            dialog.add_response("remove", "Remove");
            dialog.set_response_appearance("remove", adw::ResponseAppearance::Destructive);
            dialog.set_close_response("cancel");

            let buffer = buffer.clone();
            dialog.choose(
                None::<&gtk::Window>,
                None::<&gtk::gio::Cancellable>,
                move |response| {
                    if response != "remove" {
                        return;
                    }
                    let packages = packages.clone();
                    let (tx, rx) = mpsc::channel::<Option<String>>();
                    std::thread::spawn(move || {
                        debloat::remove(&packages, &mut |line| {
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
