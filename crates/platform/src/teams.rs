//! Microsoft Teams keeps its notifications to itself. What it shows can still be read, the way it is read out to
//! those who cannot see the screen: its list of chats says which are unread, and its pop-ups say who wrote what.
//! From the list only the number is kept. A message goes to the pill, and nowhere else.
use crate::util::{id, thread};
use crate::Post;
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, GetForegroundWindow, GetWindowLongW, IsWindowVisible, GWL_EXSTYLE, WS_EX_TOOLWINDOW};

/// What Teams calls itself, for when its window is put away.
pub const APP: &str = "MSTeams_8wekyb3d8bbwe!MSTeams";
/// The class of all its windows, pop-ups too.
pub const CLASS: &str = "TeamsWebView";
/// Close its pop-ups about messages, because the pill says the same.
pub static CLOSE: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Unread {
    pub window: isize,
    pub count: usize,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Unread(Unread),
    Message { title: String, body: String },
}

/// "Unread message Chat …". Only known for Teams in English.
fn unread(label: &str) -> bool {
    label.split_whitespace().next() == Some("Unread")
}

/// How many chats are unread. Teams does not bring its list up to date while it is minimised, so what its pop-ups
/// say is added until the list moves again.
#[derive(Default)]
struct Tally {
    list: usize,
    since: HashSet<String>,
}
impl Tally {
    fn list(&mut self, now: usize, in_front: bool) {
        if in_front || now != self.list {
            self.since.clear();
        }
        self.list = now;
    }
    /// Several from the same person are one chat.
    fn message(&mut self, from: &str) {
        self.since.insert(from.into());
    }
    fn count(&self) -> usize {
        self.list + self.since.len()
    }
}

/// One thing in a pop-up, in the order of the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Text,
    Button,
    Other,
}
#[derive(Debug, PartialEq)]
enum Popup {
    /// Not filled in yet.
    Empty,
    /// It rings or asks something. It has to stay.
    Leave,
    Message { title: String, body: String, dismiss: usize },
}
fn understand(parts: &[(Kind, String)]) -> Popup {
    const DISMISS: &str = "Dismiss notification";
    /// Any other button is taken for one that matters, such as those of a call.
    const HARMLESS: [&str; 5] = ["Dismiss notification", "More options", "Send", "Reply", "Send a quick reply"];
    if parts.iter().any(|(k, s)| *k == Kind::Button && !s.trim().is_empty() && !HARMLESS.contains(&s.trim())) {
        return Popup::Leave;
    }
    let Some(dismiss) = parts.iter().position(|(k, s)| *k == Kind::Button && s.trim() == DISMISS) else { return Popup::Empty };
    let mut words = parts[dismiss..].iter().filter(|(k, s)| *k == Kind::Text && !s.trim().is_empty()).map(|(_, s)| s.trim().to_string());
    let Some(title) = words.next() else { return Popup::Empty };
    Popup::Message { title, body: words.collect::<Vec<_>>().join("\n"), dismiss }
}

/// The window that is no pop-up, whatever it shows.
fn main_window() -> isize {
    let class = HSTRING::from(CLASS);
    let mut last = None;
    while let Ok(h) = unsafe { FindWindowExW(None, last, &class, None) } {
        if unsafe { IsWindowVisible(h).as_bool() && GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 == 0 } {
            return id(h);
        }
        last = Some(h);
    }
    0
}

struct Reader {
    ui: IUIAutomation,
    any: IUIAutomationCondition,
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
            labels.AddProperty(UIA_ControlTypePropertyId)?;
            Ok(Self { any: ui.CreateTrueCondition()?, trees: of(UIA_TreeControlTypeId)?, rows: of(UIA_TreeItemControlTypeId)?, labels, ui, known: None })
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
            let class = HSTRING::from(CLASS);
            let mut open = vec![];
            let mut last = None;
            while let Ok(h) = FindWindowExW(None, last, &class, None) {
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
    fn parts(&self, popup: isize) -> Result<(IUIAutomationElementArray, Vec<(Kind, String)>)> {
        unsafe {
            let all = self.ui.ElementFromHandle(HWND(popup as _))?.FindAllBuildCache(TreeScope_Descendants, &self.any, &self.labels)?;
            let mut out = vec![];
            for i in 0..all.Length()? {
                let e = all.GetElement(i)?;
                let kind = match e.CachedControlType()? {
                    k if k == UIA_TextControlTypeId => Kind::Text,
                    k if k == UIA_ButtonControlTypeId => Kind::Button,
                    _ => Kind::Other,
                };
                out.push((kind, e.CachedName().map(|s| s.to_string()).unwrap_or_default()));
            }
            Ok((all, out))
        }
    }
    /// The message in a pop-up that has just come up. It is filled in a moment after that. `before` is what the last
    /// one said, which can still be there.
    fn message(&self, popup: isize, before: &(String, String)) -> Option<(String, String)> {
        let mut found = None;
        for _ in 0..12 {
            if let Ok((all, parts)) = self.parts(popup) {
                match understand(&parts) {
                    Popup::Leave => return None,
                    Popup::Message { title, body, dismiss } => {
                        // The same for a while is the same thing said again, and not what was left over.
                        let settled = found.as_ref() == Some(&(title.clone(), body.clone()));
                        found = Some((title, body));
                        if settled || found.as_ref() != Some(before) {
                            if CLOSE.load(Relaxed) {
                                // Its own button, so that Teams knows. If that fails the pop-up stays, and nothing is lost.
                                let _ = unsafe { all.GetElement(dismiss as i32).and_then(|b| b.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)).and_then(|p| p.Invoke()) };
                            }
                            return found;
                        }
                    }
                    Popup::Empty => {}
                }
            }
            std::thread::sleep(Duration::from_millis(60));
        }
        None
    }
}

/// Reports every change. Send it the window of a pop-up as soon as there is one.
pub fn watch(post: Post<Event>) -> Sender<isize> {
    let (to, popups) = channel();
    thread("teams", move || {
        let Ok(mut r) = Reader::new() else { return };
        let (mut tally, mut last, mut window) = (Tally::default(), Unread::default(), 0);
        let mut before = ((String::new(), String::new()), Instant::now());
        loop {
            // While the list is not on show, the last number stands.
            match r.read() {
                Some(now) => {
                    window = now.window;
                    tally.list(now.count, window != 0 && id(unsafe { GetForegroundWindow() }) == window);
                }
                None => window = main_window(),
            }
            let now = Unread { window, count: if window == 0 { 0 } else { tally.count() } };
            if now != last {
                last = now;
                post(Event::Unread(now));
            }
            // Searching the whole window costs more than looking at a list that is known.
            match popups.recv_timeout(Duration::from_secs(if r.known.is_some() { 4 } else { 12 })) {
                Ok(popup) => {
                    if let Some(m) = r.message(popup, &before.0) {
                        // Showing itself twice in a row is not a second message.
                        if m != before.0 || before.1.elapsed() > Duration::from_secs(2) {
                            tally.message(&m.0);
                            post(Event::Message { title: m.0.clone(), body: m.1.clone() });
                        }
                        before = (m, Instant::now());
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    });
    to
}

#[cfg(test)]
mod tests {
    use super::*;
    fn parts(v: &[(Kind, &str)]) -> Vec<(Kind, String)> {
        v.iter().map(|(k, s)| (*k, s.to_string())).collect()
    }
    #[test]
    fn only_the_first_word_counts() {
        assert!(unread("Unread message Chat Ada Nowak"));
        assert!(!unread("Chat Ada Nowak: Unread books are the best"));
        assert!(!unread(""));
    }
    #[test]
    fn a_message_is_understood_and_a_call_is_left_alone() {
        use Kind::*;
        let head = [(Text, "Ada Nowak said hello"), (Text, "Microsoft Teams"), (Button, "More options"), (Button, "Dismiss notification"), (Other, "")];
        let mut v = parts(&head);
        assert_eq!(understand(&v), Popup::Empty, "still to be filled in");
        v.extend(parts(&[(Text, "Ada Nowak"), (Text, "Hello"), (Text, "there")]));
        assert_eq!(understand(&v), Popup::Message { title: "Ada Nowak".into(), body: "Hello\nthere".into(), dismiss: 3 });
        for b in ["Accept with audio", "Decline", "Join"] {
            let mut call = v.clone();
            call.push((Button, b.into()));
            assert_eq!(understand(&call), Popup::Leave, "{b}");
        }
        assert_eq!(understand(&[]), Popup::Empty);
    }
    #[test]
    fn messages_count_until_the_list_moves() {
        let mut t = Tally::default();
        t.list(1, false);
        t.message("Ada");
        t.message("Ada");
        t.message("Ben");
        assert_eq!(t.count(), 3);
        // Minimised: the list says what it said.
        t.list(1, false);
        assert_eq!(t.count(), 3);
        t.list(3, false);
        assert_eq!(t.count(), 3);
        t.message("Cy");
        // Everything has been read.
        t.list(0, true);
        assert_eq!(t.count(), 0);
    }
    /// Needs Teams.
    #[test]
    #[ignore]
    fn teams_answers() {
        let _ = unsafe { windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED) };
        let mut r = Reader::new().unwrap();
        for _ in 0..3 {
            let t = Instant::now();
            println!("{:?} list known {} in {:?}", r.read(), r.known.is_some(), t.elapsed());
        }
    }
}
