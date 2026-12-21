pub mod cleaner;
pub mod debloat;
pub mod drivers;
pub mod info;
pub mod setup;
pub mod theme;

use adw::prelude::*;
use adw::{PreferencesGroup, PreferencesPage};

/// A page with just a titled group - replaced by the real content per feature.
pub(crate) fn placeholder(title: &str, description: &str) -> PreferencesPage {
    let page = PreferencesPage::new();
    let group = PreferencesGroup::builder()
        .title(title)
        .description(description)
        .build();
    page.add(&group);
    page
}
