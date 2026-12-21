use adw::prelude::*;
use adw::{ActionRow, ComboRow, PreferencesGroup, PreferencesPage, SwitchRow};
use gtk::{Button, Label, StringList};

use crate::backend::compat;
use crate::backend::dconf::{self, ApplyOptions};
use crate::pages::confirm;

pub fn build() -> PreferencesPage {
    let page = PreferencesPage::new();

    let variants = dconf::installed_modes();
    let names: Vec<String> = variants.iter().map(|mode| mode.theme()).collect();

    let current = ActionRow::builder()
        .title("Current")
        .subtitle(format!("Current: {}", dconf::current_mode().theme()))
        .build();

    let appearance = PreferencesGroup::builder().title("Appearance").build();
    let combo = ComboRow::builder()
        .title("Theme")
        .model(&StringList::new(
            &names.iter().map(String::as_str).collect::<Vec<_>>(),
        ))
        .build();
    if let Some(index) = variants
        .iter()
        .position(|mode| *mode == dconf::current_mode())
    {
        combo.set_selected(index as u32);
    }
    appearance.add(&combo);
    appearance.add(&current);
    page.add(&appearance);

    // --- Sync switches
    let sync = PreferencesGroup::builder().title("Sync").build();
    let icons = SwitchRow::builder()
        .title("Sync icons")
        .active(true)
        .build();
    let dock = SwitchRow::builder().title("Sync dock").active(true).build();
    let wallpaper = SwitchRow::builder()
        .title("Sync wallpaper")
        .active(true)
        .build();
    sync.add(&icons);
    sync.add(&dock);
    sync.add(&wallpaper);
    page.add(&sync);

    // --- Apply
    let action = PreferencesGroup::new();
    let apply = Button::with_label("Apply");
    apply.add_css_class("suggested-action");
    apply.add_css_class("pill");
    let status = Label::new(None);
    status.add_css_class("dim-label");
    action.add(&apply);
    action.add(&status);
    page.add(&action);

    // Compatibility: grey out what this machine cannot do
    if variants.is_empty() {
        combo.set_sensitive(false);
        apply.set_sensitive(false);
        status.set_text("MacTahoe theme not installed");
    }
    if !compat::plank_available() {
        dock.set_sensitive(false);
    }
    if !compat::mactahoe_icons_available() {
        icons.set_sensitive(false);
    }

    apply.connect_clicked({
        let variants = variants.clone();
        let combo = combo.clone();
        let icons = icons.clone();
        let dock = dock.clone();
        let wallpaper = wallpaper.clone();
        let status = status.clone();
        let current = current.clone();
        move |_| {
            let Some(mode) = variants.get(combo.selected() as usize).copied() else {
                return;
            };
            let opts = ApplyOptions {
                icons: icons.is_active(),
                dock: dock.is_active(),
                wallpaper: wallpaper.is_active(),
            };
            let status = status.clone();
            let current = current.clone();
            confirm(
                "Apply theme?",
                &format!("Switch the desktop to {}?", mode.theme()),
                move || {
                    match dconf::apply(mode, &opts) {
                        Ok(()) => status.set_text(&format!("Applied {}.", mode.theme())),
                        Err(err) => status.set_text(&format!("Failed: {err}")),
                    }
                    current.set_subtitle(&format!("Current: {}", dconf::current_mode().theme()));
                },
            );
        }
    });

    page
}
