//! How many chats are unread in Microsoft Teams. It does not use the notifications of Windows, but its list of
//! chats says which are unread, for those who have the screen read out to them. Only the number is kept: the
//! labels of the list are looked at for their first word and forgotten.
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

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Unread {
    pub window: isize,
    pub count: usize,
}

/// "Unread message Chat …". Only known for Teams in English.
fn unread(label: &str) -> bool {
    label.split_whitespace().next() == Some("Unread")
}

struct Reader {
    ui: IUIAutomation,
    trees: IUIAutomationCondition,
    rows: IUIAutomationCondition,
    /// Fetches all labels at once.
    labels: IUIAutomationCacheRequest,
    /// The window and its list, so that it is not searched for each time.
    known: Option<(isize, IUIAutomationElement)>,
}
impl Reader {
    fn new() -> Result<Self> {
        unsafe {
            let ui: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
            let of = |kind: UIA_CONTROLTYPE_ID| ui.CreatePropertyCondition(UIA_ControlTypePropertyId, &VARIANT::from(kind.0));
            let labels = ui.CreateCacheRequest()?;
            labels.AddProperty(UIA_NamePropertyId)?;
            Ok(Self { trees: of(UIA_TreeControlTypeId)?, rows: of(UIA_TreeItemControlTypeId)?, labels, ui, known: None })
        }
    }
    /// `None` for a list without rows: it is gone, or not there yet.
    fn count(&self, tree: &IUIAutomationElement) -> Option<usize> {
        unsafe {
            let rows = tree.FindAllBuildCache(TreeScope_Descendants, &self.rows, &self.labels).ok()?;
            let n = rows.Length().ok().filter(|n| *n > 0)?;
            Some((0..n).filter(|i| rows.GetElement(*i).and_then(|r| r.CachedName()).is_ok_and(|s| unread(&s.to_string()))).count())
        }
    }
    /// `None` while Teams has nothing to say: it is starting, or shows something else than the chats.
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
            if let Some((window, tree)) = self.known.take().filter(|k| open.iter().any(|h| id(*h) == k.0)) {
                if let Some(count) = self.count(&tree) {
                    self.known = Some((window, tree));
                    return Some(Unread { window, count });
                }
            }
            for h in open {
                let Ok(tree) = self.ui.ElementFromHandle(h).and_then(|root| root.FindFirst(TreeScope_Descendants, &self.trees)) else { continue };
                if let Some(count) = self.count(&tree) {
                    self.known = Some((id(h), tree));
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
            // While the list is not on show, the last number stands.
            if let Some(now) = r.read().filter(|n| *n != last) {
                last = now;
                post(now);
            }
            // Searching the whole window costs more than looking at a list that is known.
            std::thread::sleep(Duration::from_secs(if r.known.is_some() { 4 } else { 12 }));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_first_word_counts() {
        assert!(unread("Unread message Chat Ada Nowak"));
        assert!(!unread("Chat Ada Nowak: Unread books are the best"));
        assert!(!unread(""));
    }
    /// Needs Teams.
    #[test]
    #[ignore]
    fn teams_answers() {
        let _ = unsafe { windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED) };
        let mut r = Reader::new().unwrap();
        for _ in 0..3 {
            let t = std::time::Instant::now();
            println!("{:?} list known {} in {:?}", r.read(), r.known.is_some(), t.elapsed());
        }
    }
}
