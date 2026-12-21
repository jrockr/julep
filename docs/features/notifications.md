# Notifications

Desktop notifications for long-running actions.

- Sent through `gio::Application::send_notification` with the app id
  `org.julep.Toolbox`, so the notification carries the Julep name and icon
- Currently used by the Cleaner when an optimization completes:

  > **Julep** - Optimization complete
  > Recovered 2.4 GB of disk space

- The same summary is shown in the page status line, and the target list is
  re-scanned afterwards

Requires the app's desktop file (`data/org.julep.Toolbox.desktop`) to be
installed for name/icon branding; from the .deb it is.

Code: `src/pages/cleaner.rs` (`Msg::Done`).
