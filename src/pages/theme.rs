use adw::prelude::*;
use adw::{ActionRow, PreferencesGroup, PreferencesPage, SwitchRow};
use gtk::{Box, Button, Label, Orientation, ToggleButton};

use crate::backend::dconf::{self, ApplyOptions, Mode};

pub fn build() -> PreferencesPage {
    let page = PreferencesPage::new();

    // --- Appearance: dark/light choice
    let current = ActionRow::builder()
        .title("Current")
        .subtitle(format!("Current: {}", dconf::current_mode().theme()))
        .build();

    let appearance = PreferencesGroup::builder().title("Appearance").build();
    let cards = Box::new(Orientation::Horizontal, 0);
    cards.add_css_class("linked");
    let dark = ToggleButton::with_label("Dark");
    let light = ToggleButton::with_label("Light");
    light.set_group(Some(&dark));
    match dconf::current_mode() {
        Mode::Dark => dark.set_active(true),
        Mode::Light => light.set_active(true),
    }
    cards.append(&dark);
    cards.append(&light);
    appearance.add(&cards);
    appearance.add(&current);
    page.add(&appearance);

    // --- Sync switches
    let sync = PreferencesGroup::builder().title("Sync").build();
    let icons = SwitchRow::builder().title("Sync icons").active(true).build();
    let dock = SwitchRow::builder().title("Sync dock").active(true).build();
    let wallpaper = SwitchRow::builder().title("Sync wallpaper").active(true).build();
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

    apply.connect_clicked({
        let dark = dark.clone();
        let icons = icons.clone();
        let dock = dock.clone();
        let wallpaper = wallpaper.clone();
        let status = status.clone();
        let current = current.clone();
        move |_| {
            let mode = if dark.is_active() { Mode::Dark } else { Mode::Light };
            let opts = ApplyOptions {
                icons: icons.is_active(),
                dock: dock.is_active(),
                wallpaper: wallpaper.is_active(),
            };
            match dconf::apply(mode, &opts) {
                Ok(()) => status.set_text(&format!("Applied {}.", mode.theme())),
                Err(err) => status.set_text(&format!("Failed: {err}")),
            }
            current.set_subtitle(&format!("Current: {}", dconf::current_mode().theme()));
        }
    });

    page
}
