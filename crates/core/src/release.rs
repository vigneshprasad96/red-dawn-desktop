//! New versions: what GitHub says about the newest one, and what is remembered from one run to the next.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt;

/// Where releases come from. Never the project this one is based on: its releases would replace this version.
/// GitHub fills in its own name when it builds a release. In any other build it is not known, and nothing is looked for.
pub const REPO: &str = match option_env!("GITHUB_REPOSITORY") {
    Some(name) => name,
    None => "red-dawn-desktop/not-published-yet",
};
pub fn published() -> bool {
    !REPO.ends_with("/not-published-yet")
}
/// The file of a release that is the program.
const FILE: &str = "smooth-desktop.exe";
/// Nothing this program has a reason to be bigger than.
pub const LARGEST: u64 = 64 << 20;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub u32, pub u32, pub u32);
impl Version {
    /// `1.2.0`, also with a `v` in front. A beta has more after that and is not for everybody, so it is none.
    pub fn parse(s: &str) -> Option<Version> {
        let mut n = s.trim().trim_start_matches('v').split('.').map(|p| p.parse::<u32>().ok().filter(|_| p.bytes().all(|b| b.is_ascii_digit())));
        let v = Version(n.next()??, n.next()??, n.next()??);
        n.next().is_none().then_some(v)
    }
    /// The one that is running.
    pub fn own() -> Version {
        Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or_default()
    }
}
impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: Version,
    pub url: String,
    pub size: u64,
    /// SHA-256 in small hexadecimal letters.
    pub sum: String,
}

/// The answer of `/repos/…/releases/latest`. A release that lacks anything needed to check the file is none.
pub fn read(json: &str) -> Option<Release> {
    let v: Value = serde_json::from_str(json).ok()?;
    let text = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    if ["draft", "prerelease"].iter().any(|k| v.get(k).and_then(Value::as_bool).unwrap_or(false)) {
        return None;
    }
    let file = v.get("assets")?.as_array()?.iter().find(|a| text(a, "name") == FILE)?;
    let r = Release {
        version: Version::parse(&text(&v, "tag_name"))?,
        url: text(file, "browser_download_url"),
        size: file.get("size")?.as_u64()?,
        sum: text(file, "digest").to_lowercase().strip_prefix("sha256:")?.into(),
    };
    let ours = r.url.starts_with(&format!("https://github.com/{REPO}/releases/download/"));
    let whole = r.sum.len() == 64 && r.sum.bytes().all(|b| b.is_ascii_hexdigit()) && (1..=LARGEST).contains(&r.size);
    (ours && whole).then_some(r)
}

/// Kept in `update.json`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Memory {
    /// The version that ran last.
    pub ran: String,
    /// One that did not start here and was taken back. It is not tried again.
    pub failed: String,
}
impl Memory {
    /// Called once at every start. `true` when another version ran before this one.
    pub fn begin(&mut self, own: Version) -> bool {
        let was = std::mem::replace(&mut self.ran, own.to_string());
        !was.is_empty() && was != self.ran
    }
    /// Whether this release is one to put in place.
    pub fn wants(&self, own: Version, r: &Release) -> bool {
        r.version > own && Version::parse(&self.failed) != Some(r.version)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(change: impl Fn(&mut Value)) -> Option<Release> {
        let mut v = serde_json::json!({
            "tag_name": "v1.3.0", "draft": false, "prerelease": false,
            "assets": [{
                "name": "smooth-desktop.exe", "size": 3000000, "digest": "sha256:BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD",
                "browser_download_url": format!("https://github.com/{REPO}/releases/download/v1.3.0/smooth-desktop.exe"),
            }],
        });
        change(&mut v);
        read(&v.to_string())
    }

    #[test]
    fn versions() {
        let v = |s| Version::parse(s);
        assert_eq!(v("v0.2.10"), Some(Version(0, 2, 10)));
        assert!(v("0.2.10") > v("0.2.9") && v("1.0.0") > v("0.99.99"));
        for bad in ["", "v", "1.2", "1.2.3.4", "0.3.0-beta", "1.+2.3", "1.2.99999999999"] {
            assert_eq!(v(bad), None, "{bad}");
        }
        assert_eq!(Version::own().to_string(), env!("CARGO_PKG_VERSION"));
    }
    #[test]
    fn a_release() {
        let r = answer(|_| {}).unwrap();
        assert_eq!((r.version, r.size), (Version(1, 3, 0), 3_000_000));
        assert!(r.sum.starts_with("ba7816bf"));
    }
    /// Whatever cannot be checked, or comes from somewhere else, is not taken.
    #[test]
    fn not_a_release() {
        assert_eq!(answer(|v| v["prerelease"] = true.into()), None);
        assert_eq!(answer(|v| v["draft"] = true.into()), None);
        assert_eq!(answer(|v| v["assets"][0]["name"] = "smooth-desktop-arm64.exe".into()), None);
        assert_eq!(answer(|v| v["assets"][0]["digest"] = Value::Null), None);
        assert_eq!(answer(|v| v["assets"][0]["digest"] = "sha256:12".into()), None);
        assert_eq!(answer(|v| v["assets"][0]["size"] = (1u64 << 40).into()), None);
        assert_eq!(answer(|v| v["assets"][0]["browser_download_url"] = format!("https://github.com/{REPO}-x/releases/download/v1.3.0/smooth-desktop.exe").into()), None);
        assert_eq!(answer(|v| v["assets"][0]["browser_download_url"] = format!("http://github.com/{REPO}/releases/download/v1.3.0/smooth-desktop.exe").into()), None);
        assert_eq!(read(r#"{"message": "Not Found"}"#), None);
    }
    #[test]
    fn only_newer_ones_and_none_twice() {
        let (r, mut m) = (answer(|_| {}).unwrap(), Memory::default());
        assert!(m.wants(Version(1, 2, 9), &r) && !m.wants(Version(1, 3, 0), &r) && !m.wants(Version(2, 0, 0), &r));
        m.failed = "1.3.0".into();
        assert!(!m.wants(Version(1, 2, 9), &r));
        m.failed = "1.2.8".into();
        assert!(m.wants(Version(1, 2, 9), &r));
    }
    #[test]
    fn after_an_update() {
        let mut m = Memory::default();
        // The very first start is no update.
        assert!(!m.begin(Version(1, 0, 0)));
        assert!(m.begin(Version(1, 1, 0)) && !m.begin(Version(1, 1, 0)));
    }
}
