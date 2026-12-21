use adw::PreferencesPage;

pub fn build() -> PreferencesPage {
    super::placeholder(
        "Drivers",
        "NVIDIA/AMD driver state, asus-wmi, firmware updates and connected devices.",
    )
}
