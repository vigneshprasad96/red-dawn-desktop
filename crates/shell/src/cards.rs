//! The day in large type and three cards, on the desktop below every window: how many notifications wait and
//! where, the music, and how the computer is doing. They let every click through to the desktop.
use crate::state::State;
use crate::ui::{count_text, letter, Ui};
use smooth_compose::{Align, Gfx, Painter};
use smooth_core::color::Color;
use smooth_core::date::Date;
use smooth_core::i18n::{capital, tr, weekday};
use smooth_core::{rect, Rect};
use smooth_platform::util::Monitor;
use windows::core::Result;

/// Laid out for a screen 1920 wide, and scaled to any other.
const W: f32 = 984.0;
const H: f32 = 480.0;
const TOP: f32 = 88.0;
const CARD: (f32, f32) = (304.0, 164.0);
const GAP: f32 = 16.0;

#[derive(Default)]
pub struct Cards {
    window: Option<isize>,
    /// What is on the screen: painting it again would be for nothing.
    seen: String,
}

impl Cards {
    pub fn refresh(&mut self, gfx: &Gfx, st: &State, m: Option<&Monitor>, on: bool) -> Result<()> {
        let Some(m) = m.filter(|_| on) else {
            self.hide();
            return Ok(());
        };
        let new = format!("{:?}{:?}{:?}", (m.x, m.y, m.w, m.h), st.pal.accent, words(st));
        if new == self.seen {
            return Ok(());
        }
        let k = m.w as f32 / 1920.0;
        let (w, h) = ((W * k) as u32, (H * k) as u32);
        let px = gfx.offscreen(w, h, k, |p| paint(p, st))?;
        let window = match self.window {
            Some(h) => h,
            None => *self.window.insert(crate::win::below()?),
        };
        crate::win::show_picture(window, (m.x + (m.w - w as i32) / 2, m.y + (TOP * k) as i32), (w as i32, h as i32), &px)?;
        self.seen = new;
        Ok(())
    }
    fn hide(&mut self) {
        if let Some(h) = self.window.take() {
            crate::win::destroy(h);
        }
        self.seen.clear();
    }
}
impl Drop for Cards {
    fn drop(&mut self) {
        self.hide();
    }
}

/// Everything the cards say.
#[derive(Debug, PartialEq)]
struct Words {
    day: String,
    date: String,
    /// Only the name of the app and the number: nobody's message is shown on the desktop.
    waiting: Vec<(String, usize)>,
    song: Option<(String, String, bool, bool)>,
    health: Vec<(&'static str, u32)>,
}
fn words(st: &State) -> Words {
    let today = Date::from_days(st.now.div_euclid(86400));
    let mut waiting: Vec<(String, usize)> = vec![];
    for n in &st.notes {
        let id = st.sender(n);
        let name = if st.app(&id).is_some() || n.app.is_empty() { st.app_name(&id) } else { n.app.clone() };
        match waiting.iter_mut().find(|w| w.0 == name) {
            Some(w) => w.1 += 1,
            None => waiting.push((name, 1)),
        }
    }
    if st.teams.count > 0 {
        let (name, count) = (st.app_name(st.teams_app()), st.waiting(st.teams_app()));
        waiting.retain(|w| w.0 != name);
        waiting.push((name, count));
    }
    waiting.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let percent = |v: f32| (v * 100.0).round().clamp(0.0, 100.0) as u32;
    let mut health = vec![(tr("Processor"), percent(st.stats.cpu))];
    if st.stats.mem_total > 0 {
        health.push((tr("Memory"), percent(st.stats.mem_used as f32 / st.stats.mem_total as f32)));
    }
    if let Some(b) = &st.battery {
        health.push((tr("Battery"), b.percent as u32));
    }
    Words {
        day: capital(weekday(today.weekday())),
        // The day is there in large type already.
        date: smooth_core::i18n::long_date(today).replace(weekday(today.weekday()), "").trim_matches([',', ' ', '.']).to_string(),
        waiting,
        song: st.track.as_ref().map(|t| (t.title.clone(), t.artist.clone(), t.playing, st.cover.is_some())),
        health,
    }
}

pub fn paint(p: &mut Painter, st: &State) {
    let (c, w) = (st.pal, words(st));
    let white = Color::WHITE;
    let text = |s: &str, r: Rect, size: f32, weight: u16, col: Color, align: Align| p.text(s, r, Ui::style(size, weight, col, align));
    text(&w.day, rect(0.0, 0.0, W, 170.0), 128.0, 600, white, Align::Center);
    text(&w.date, rect(0.0, 172.0, W, 36.0), 26.0, 400, white.alpha(0.88), Align::Center);
    let left = (W - CARD.0 * 3.0 - GAP * 2.0) / 2.0;
    let card = |n: usize| {
        let r = rect(left + n as f32 * (CARD.0 + GAP), 284.0, CARD.0, CARD.1);
        p.fill_gradient(r, 26.0, &[(0.0, c.tint.0.alpha(0.80)), (1.0, c.tint.1.alpha(0.88))], false);
        p.stroke(r, 26.0, 1.0, c.rim);
        r.inset(20.0, 16.0)
    };
    let line = |a: Rect, n: usize| rect(a.x, a.y + 32.0 + n as f32 * 33.0, a.w, 30.0);

    let a = card(0);
    text(tr("Notifications"), rect(a.x, a.y, a.w, 24.0), 15.0, 600, c.text, Align::Left);
    if w.waiting.is_empty() {
        text(tr("Nothing new"), line(a, 0), 15.0, 400, c.dim, Align::Left);
    }
    for (n, (name, count)) in w.waiting.iter().take(3).enumerate() {
        let r = line(a, n);
        text(name, rect(r.x, r.y, r.w - 50.0, r.h), 15.0, 400, c.text, Align::Left);
        let q = rect(r.right() - 36.0, r.cy() - 11.0, 36.0, 22.0);
        p.fill(q, 11.0, c.accent);
        text(&count_text(*count), q, 13.0, 700, c.on_accent, Align::Center);
    }

    let a = card(1);
    match &w.song {
        None => {
            text(tr("Music"), rect(a.x, a.y, a.w, 24.0), 15.0, 600, c.text, Align::Left);
            text(tr("Nothing is playing"), line(a, 0), 15.0, 400, c.dim, Align::Left);
        }
        Some((title, artist, playing, _)) => {
            let art = rect(a.x, a.y + 18.0, 96.0, 96.0);
            match &st.cover {
                Some((_, b, _)) => p.image(b, art, 14.0, 1.0),
                None => letter(p, &c, title, art),
            }
            let x = art.right() + 16.0;
            text(title, rect(x, art.y + 12.0, a.right() - x, 24.0), 16.0, 600, c.text, Align::Left);
            text(artist, rect(x, art.y + 36.0, a.right() - x, 22.0), 14.0, 400, c.dim, Align::Left);
            text(tr(if *playing { "Playing" } else { "Paused" }), rect(x, art.y + 62.0, a.right() - x, 22.0), 13.0, 400, c.accent, Align::Left);
        }
    }

    let a = card(2);
    text(tr("This PC"), rect(a.x, a.y, a.w, 24.0), 15.0, 600, c.text, Align::Left);
    for (n, (name, v)) in w.health.iter().enumerate() {
        let r = line(a, n);
        text(name, rect(r.x, r.y, 84.0, r.h), 14.5, 400, c.dim, Align::Left);
        let q = rect(r.x + 88.0, r.cy() - 2.5, r.w - 88.0 - 50.0, 5.0);
        p.fill(q, 2.5, c.track);
        p.fill(rect(q.x, q.y, (q.w * *v as f32 / 100.0).max(5.0), q.h), 2.5, c.accent);
        text(&format!("{v}%"), rect(r.right() - 46.0, r.y, 46.0, r.h), 14.5, 400, c.text, Align::Right);
    }
}
