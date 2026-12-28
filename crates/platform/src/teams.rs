//! How much is unread in Microsoft Teams. It does not use the notifications of Windows, but its buttons say
//! the number for those who have the screen read out to them. Nothing but these two buttons is looked at.
use crate::util::{id, thread};
use crate::Post;
use std::time::Duration;
use windows::core::*;
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::WindowsAndMessaging::FindWindowExW;

/// What Teams calls itself, for when its window is put away.
pub const APP: &str = "MSTeams_8wekyb3d8bbwe!MSTeams";
const CLASS: PCWSTR = w!("TeamsWebView");
/// The buttons for the chats and the activity, the same in every language.
const BUTTONS: [&str; 2] = ["3b64df9d-7e97-4d9c-ac5c-2e0a5d8e6f40", "14d6962d-6eeb-4f48-8890-de55454bb136"];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Unread {
    pub window: isize,
    pub count: usize,
}

/// The number in what a button says: not the one of a shortcut such as "(Ctrl+2)".
fn number(s: &str) -> Option<usize> {
    s.split_whitespace().map(|t| t.trim_matches(|c: char| "().,:;[]".contains(c))).find_map(|t| match t.strip_suffix('+') {
        Some(t) => t.parse::<usize>().ok().map(|n| n + 1),
        None => t.parse().ok(),
    })
}

struct Reader {
    ui: IUIAutomation,
    any: IUIAutomationCondition,
    /// The window and its buttons, so that they are not searched for each time.
    known: Option<(isize, Vec<IUIAutomationElement>)>,
}
impl Reader {
    fn new() -> Result<Self> {
        unsafe {
            let ui: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
            Ok(Self { any: ui.CreateTrueCondition()?, ui, known: None })
        }
    }
    fn count(&self, b: &IUIAutomationElement) -> Result<usize> {
        unsafe {
            if let Some(n) = number(&b.CurrentName()?.to_string()) {
                return Ok(n);
            }
            let inside = b.FindAll(TreeScope_Descendants, &self.any)?;
            for i in 0..inside.Length()? {
                if let Some(n) = number(&inside.GetElement(i)?.CurrentName()?.to_string()) {
                    return Ok(n);
                }
            }
            Ok(0)
        }
    }
    /// `None` while Teams has nothing to say, for example because it is still starting.
    fn read(&mut self) -> Option<Unread> {
        unsafe {
            let mut open = vec![];
            let mut last = None;
            while let Ok(h) = FindWindowExW(None, last, CLASS, None) {
                open.push(h);
                last = Some(h);
            }
            if open.is_empty() {
                self.known = None;
                return Some(Unread::default());
            }
            if let Some((window, buttons)) = self.known.take().filter(|k| open.iter().any(|h| id(*h) == k.0)) {
                // A mention is in both places, so the numbers are not added up.
                if let Ok(all) = buttons.iter().map(|b| self.count(b)).collect::<Result<Vec<_>>>() {
                    self.known = Some((window, buttons));
                    return Some(Unread { window, count: all.into_iter().max().unwrap_or(0) });
                }
            }
            for h in open {
                let Ok(root) = self.ui.ElementFromHandle(h) else { continue };
                let find = |name: &str| root.FindFirst(TreeScope_Descendants, &self.ui.CreatePropertyCondition(UIA_AutomationIdPropertyId, &VARIANT::from(name))?);
                let buttons: Vec<_> = BUTTONS.iter().filter_map(|b| find(b).ok()).collect();
                if !buttons.is_empty() {
                    let count = buttons.iter().filter_map(|b| self.count(b).ok()).max().unwrap_or(0);
                    self.known = Some((id(h), buttons));
                    return Some(Unread { window: id(h), count });
                }
            }
            None
        }
    }
}

/// Reports every change.
pub fn watch(post: Post<Unread>) {
    thread("teams", move || {
        crate::util::low_priority();
        let Ok(mut r) = Reader::new() else { return };
        let mut last = Unread::default();
        loop {
            if let Some(now) = r.read().filter(|n| *n != last) {
                last = now;
                post(now);
            }
            std::thread::sleep(Duration::from_secs(4));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_number_is_found_in_what_the_button_says() {
        assert_eq!(number("Chat"), None);
        assert_eq!(number("Chat (Ctrl+2)"), None);
        assert_eq!(number("Chat (Ctrl+2) 3 unread"), Some(3));
        assert_eq!(number("Activity, 12 new notifications."), Some(12));
        assert_eq!(number("99+"), Some(100));
    }
    /// Needs Teams.
    #[test]
    #[ignore]
    fn teams_answers() {
        let _ = unsafe { windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED) };
        let mut r = Reader::new().unwrap();
        for _ in 0..3 {
            let t = std::time::Instant::now();
            println!("{:?} buttons {:?} in {:?}", r.read(), r.known.as_ref().map(|k| k.1.len()), t.elapsed());
        }
    }
}
