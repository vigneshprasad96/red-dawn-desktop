//! The banners of Windows in the corner of the screen. While the pill says the same, they are switched off app by
//! app, the way the settings of Windows do it: a notification still gets into the list, where the pill finds it.
//! What was changed is written down first, so that it can be undone even after a crash.
use crate::util::{reg_delete, reg_keys, reg_set_u32, reg_u32};
use std::collections::BTreeSet;
use std::path::Path;
use windows::Win32::System::Registry::HKEY_CURRENT_USER;

const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings";
const VALUE: &str = "ShowBanner";
/// They ask something, ring, or are about safety: the pill has no buttons for that, and is gone after a moment.
const KEEP: [&str; 9] = [
    "Defender",
    "BthQuickPair",
    "PinConsent",
    "AppInitiatedDownload",
    "BackgroundAccess",
    "AutoPlay",
    "WindowsAlarms",
    "IntuneManagementExtension",
    "YourPhone",
];

fn stays(app: &str) -> bool {
    app.is_empty() || KEEP.iter().any(|k| app.contains(k))
}
fn list(file: &Path) -> BTreeSet<String> {
    std::fs::read_to_string(file).unwrap_or_default().lines().filter(|l| !l.is_empty()).map(String::from).collect()
}

/// Switch them off for every app Windows knows, and for these. What the user has decided stays as it is.
pub fn hide(file: &Path, senders: &[String]) {
    let mut ours = list(file);
    let new: BTreeSet<String> = reg_keys(HKEY_CURRENT_USER, KEY)
        .into_iter()
        .chain(senders.iter().cloned())
        .filter(|a| !stays(a))
        .filter(|a| {
            let k = format!("{KEY}\\{a}");
            // A key without anything of its own may only be there for those below it, and does no harm.
            reg_u32(HKEY_CURRENT_USER, &k, VALUE).is_none() && reg_u32(HKEY_CURRENT_USER, &k, "Enabled") != Some(0)
        })
        .collect();
    if new.is_empty() {
        return;
    }
    ours.extend(new.iter().cloned());
    let text: String = ours.iter().map(|a| format!("{a}\n")).collect();
    if smooth_core::store::write_atomic(file, text.as_bytes()).is_err() {
        return;
    }
    for a in new {
        let _ = reg_set_u32(HKEY_CURRENT_USER, &format!("{KEY}\\{a}"), VALUE, 0);
    }
}

/// Give Windows its banners back.
pub fn show(file: &Path) {
    for a in list(file) {
        let k = format!("{KEY}\\{a}");
        // Somebody may have switched them on again meanwhile.
        if reg_u32(HKEY_CURRENT_USER, &k, VALUE) == Some(0) {
            reg_delete(HKEY_CURRENT_USER, &k, VALUE);
        }
    }
    let _ = std::fs::remove_file(file);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_asks_something_keeps_its_banner() {
        assert!(stays("Windows.Defender.SecurityCenter") && stays("Windows.SystemToast.BthQuickPair") && stays(""));
        assert!(!stays("Microsoft.OutlookForWindows_8wekyb3d8bbwe!Microsoft.OutlookforWindows"));
    }
    #[test]
    fn everything_is_undone() {
        const APP: &str = "RedDawnDesktop.Test";
        let file = std::env::temp_dir().join(format!("banners-{}.txt", std::process::id()));
        let k = format!("{KEY}\\{APP}");
        // Only the one app: the others belong to whoever runs the tests.
        std::fs::write(&file, format!("{APP}\n")).unwrap();
        reg_set_u32(HKEY_CURRENT_USER, &k, VALUE, 0).unwrap();
        show(&file);
        assert_eq!(reg_u32(HKEY_CURRENT_USER, &k, VALUE), None);
        assert!(!file.exists());
        crate::util::reg_delete_tree(HKEY_CURRENT_USER, &k);
    }
}
