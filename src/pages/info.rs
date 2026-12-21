use adw::prelude::*;
use adw::{ActionRow, PreferencesGroup, PreferencesPage};
use gtk::glib;

use crate::backend::system;

pub fn build() -> PreferencesPage {
    let page = PreferencesPage::new();
    let group = PreferencesGroup::builder().title("System").build();
    for entry in system::collect() {
        let row = ActionRow::builder()
            .title(entry.label)
            .subtitle(glib::markup_escape_text(&entry.value))
            .build();
        group.add(&row);
    }
    page.add(&group);
    page
}
