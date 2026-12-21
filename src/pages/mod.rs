pub mod cleaner;
pub mod debloat;
pub mod drivers;
pub mod info;
pub mod setup;
pub mod theme;

use adw::prelude::*;
use adw::AlertDialog;
use gtk::gio;

/// Ask before executing an action. Runs `action` only when the user confirms.
pub(crate) fn confirm(heading: &str, body: &str, action: impl FnOnce() + 'static) {
    let dialog = AlertDialog::builder().heading(heading).body(body).build();
    dialog.add_response("cancel", "Cancel");
    dialog.add_response("go", "Continue");
    dialog.set_response_appearance("go", adw::ResponseAppearance::Suggested);
    dialog.set_close_response("cancel");
    let mut action = Some(action);
    dialog.choose(
        None::<&gtk::Window>,
        None::<&gio::Cancellable>,
        move |response| {
            if response == "go"
                && let Some(action) = action.take()
            {
                action();
            }
        },
    );
}
