use adw::PreferencesPage;

pub fn build() -> PreferencesPage {
    super::placeholder(
        "System Info",
        "OS, kernel, CPU, GPU, memory, disk, battery and uptime at a glance.",
    )
}
