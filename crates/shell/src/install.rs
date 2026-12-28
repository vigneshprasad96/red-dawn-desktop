//! Everything written outside the data folder: starting with Windows and the installed copy.
//! All of it belongs to the current user and can be undone.
use crate::win::{call, Call};
use smooth_core::i18n::tr;
use smooth_core::{APP, WAS};
use smooth_platform::{apps, task, taskbar, util};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;
use windows::core::{w, Error, HSTRING};
use windows::Win32::Foundation::E_FAIL;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::System::Registry::HKEY_CURRENT_USER;
use windows::Win32::System::Threading::CREATE_NO_WINDOW;
use windows::Win32::UI::WindowsAndMessaging::*;

type Done = windows::core::Result<()>;

/// Where the entry was before there was a task, and still is where tasks are not allowed.
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Task Manager's switch for it.
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const REMOVE: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Smooth Desktop";

fn exe() -> PathBuf {
    std::env::current_exe().unwrap_or_default()
}
fn wrong(m: impl std::fmt::Display) -> Error {
    Error::new(E_FAIL, m.to_string())
}

/// It was called Smooth before: the settings and the start with Windows go on under the new name.
/// Call it before anything reads the settings.
pub fn renamed() {
    if std::env::var_os("SMOOTH_HOME").is_none() {
        let (from, to) = (folder("LOCALAPPDATA", WAS), folder("LOCALAPPDATA", APP));
        move_folder(&from, &to);
    }
}
/// All of `from` to `to`, where one of our windows may have been first and left a few files. Settings already there stay.
fn move_folder(from: &std::path::Path, to: &std::path::Path) {
    if !from.is_dir() || to.join("config.toml").exists() || std::fs::rename(from, to).is_ok() {
        return;
    }
    for e in std::fs::read_dir(from).into_iter().flatten().flatten() {
        let _ = std::fs::rename(e.path(), to.join(e.file_name()));
    }
    let _ = std::fs::remove_dir(from); // only when it is empty
}
/// The same for starting with Windows, which may take a moment.
pub fn renamed_autostart() {
    let entry = util::reg_text(HKEY_CURRENT_USER, RUN, WAS).is_some();
    if (task::on(WAS) || entry) && start_with_windows(&exe().to_string_lossy()).is_ok() {
        let _ = task::remove(WAS);
        util::reg_delete(HKEY_CURRENT_USER, RUN, WAS);
        util::reg_delete(HKEY_CURRENT_USER, APPROVED, WAS);
    }
}

pub fn autostart() -> bool {
    task::on(APP) || listed()
}
fn listed() -> bool {
    let off = util::reg_bytes(HKEY_CURRENT_USER, APPROVED, APP).is_some_and(|b| b.first().is_some_and(|b| b & 1 != 0));
    !off && util::reg_text(HKEY_CURRENT_USER, RUN, APP).is_some()
}
pub fn set_autostart(on: bool) -> Done {
    if on {
        start_with_windows(&exe().to_string_lossy())
    } else {
        unlist();
        task::remove(APP)
    }
}
fn unlist() {
    util::reg_delete(HKEY_CURRENT_USER, APPROVED, APP);
    util::reg_delete(HKEY_CURRENT_USER, RUN, APP);
}
fn start_with_windows(path: &str) -> Done {
    if task::add(APP, path).is_ok() {
        unlist();
        return Ok(());
    }
    util::reg_delete(HKEY_CURRENT_USER, APPROVED, APP);
    util::reg_set_text(HKEY_CURRENT_USER, RUN, APP, &format!("\"{path}\""))
}
/// An entry from before becomes a task, for the same file.
pub fn hurry_autostart() {
    if !listed() {
        return;
    }
    if let Some(line) = util::reg_text(HKEY_CURRENT_USER, RUN, APP) {
        let _ = start_with_windows(line.trim().trim_matches('"'));
    }
}

// The helper for keys over programs that run as administrator. It has their rights, so its file lies where
// only an administrator can change it.

const KEYS: &str = "Smooth keys";
fn keys_file() -> PathBuf {
    folder("ProgramFiles", r"Smooth\smooth-keys.exe")
}
/// Start it, where it has been set up.
pub fn keys_run() {
    if keys_file().exists() {
        util::thread("keys above", || {
            let _ = task::run(KEYS);
        });
    }
}
/// Both of these need an administrator.
pub fn keys_install() -> Done {
    let to = keys_file();
    keys_end();
    std::fs::create_dir_all(to.parent().unwrap_or(&to)).map_err(wrong)?;
    std::fs::copy(exe(), &to).map_err(wrong)?;
    task::add_high(KEYS, &to.to_string_lossy(), "--keys")?;
    task::run(KEYS)
}
pub fn keys_remove() -> Done {
    keys_end();
    crate::instead::give();
    task::remove(KEYS)?;
    let to = keys_file();
    if to.exists() {
        std::fs::remove_file(&to).map_err(wrong)?;
    }
    let _ = std::fs::remove_dir(to.parent().unwrap_or(&to));
    Ok(())
}
fn keys_end() {
    let _ = Command::new("taskkill.exe").args(["/F", "/IM", "smooth-keys.exe"]).creation_flags(CREATE_NO_WINDOW.0).status();
    std::thread::sleep(Duration::from_millis(300));
}

fn folder(var: &str, rest: &str) -> PathBuf {
    PathBuf::from(std::env::var_os(var).unwrap_or_default()).join(rest)
}
fn home() -> PathBuf {
    folder("LOCALAPPDATA", r"Programs\Smooth Desktop")
}
fn shortcut() -> PathBuf {
    folder("APPDATA", r"Microsoft\Windows\Start Menu\Programs\Smooth Desktop.lnk")
}

/// Ask the running copy to leave, and wait until its file is free.
fn stop(file: &Path) -> Done {
    call(Call::Quit);
    for _ in 0..60 {
        if !file.exists() || std::fs::OpenOptions::new().write(true).open(file).is_ok() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Err(wrong(tr("Smooth Desktop is still running")))
}

/// Copy this program to the user's programs, with a shortcut and an entry in Installed apps.
pub fn install() -> Done {
    // Shortcuts are written by a COM object.
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };
    let (from, to) = (exe(), home().join("smooth-desktop.exe"));
    if from != to {
        stop(&to)?;
        std::fs::create_dir_all(home()).map_err(wrong)?;
        std::fs::copy(&from, &to).map_err(wrong)?;
    }
    let path = to.to_string_lossy();
    apps::write_link(&shortcut(), &path, "", tr("A shell for Windows 11"))?;
    let size = to.metadata().map(|m| m.len() / 1024).unwrap_or(0) as u32;
    for (k, v) in [
        ("DisplayName", APP),
        ("DisplayVersion", env!("CARGO_PKG_VERSION")),
        ("Publisher", env!("CARGO_PKG_AUTHORS")),
        ("DisplayIcon", &path),
        ("InstallLocation", &home().to_string_lossy()),
        ("UninstallString", &format!("\"{path}\" --uninstall")),
    ] {
        util::reg_set_text(HKEY_CURRENT_USER, REMOVE, k, v)?;
    }
    for (k, v) in [("EstimatedSize", size), ("NoModify", 1), ("NoRepair", 1)] {
        util::reg_set_u32(HKEY_CURRENT_USER, REMOVE, k, v)?;
    }
    if from != to {
        // From now on Windows starts the installed copy, not the downloaded one.
        if autostart() {
            start_with_windows(&path)?;
        }
        Command::new(&to).spawn().map_err(wrong)?;
    }
    Ok(())
}

/// Another version runs from the same file now: Installed apps should say so.
pub fn updated() {
    if exe() == home().join("smooth-desktop.exe") && util::reg_text(HKEY_CURRENT_USER, REMOVE, "DisplayVersion").is_some() {
        let _ = util::reg_set_text(HKEY_CURRENT_USER, REMOVE, "DisplayVersion", env!("CARGO_PKG_VERSION"));
    }
}

/// Undo all of it. Settings and lists are deleted only when the user says so.
pub fn uninstall() -> Done {
    let ask = |text: &str, kind| unsafe { MessageBoxW(None, &HSTRING::from(text), &HSTRING::from(APP), kind | MB_SETFOREGROUND) };
    if ask(tr("Remove Smooth Desktop from this computer?"), MB_YESNO | MB_ICONQUESTION) != IDYES {
        return Ok(());
    }
    let to = home().join("smooth-desktop.exe");
    call(Call::Quit);
    std::thread::sleep(Duration::from_millis(1500));
    crate::app::give_banners();
    crate::parts::give_folders();
    taskbar::restore();
    set_autostart(false)?;
    if keys_file().exists() {
        util::run(&exe().to_string_lossy(), "--keys-remove", true);
        // Our own file may be about to go.
        std::thread::sleep(Duration::from_secs(2));
    }
    let _ = std::fs::remove_file(shortcut());
    util::reg_delete_tree(HKEY_CURRENT_USER, REMOVE);
    // A folder chosen by a variable may hold more than our files.
    let ours = std::env::var_os("SMOOTH_HOME").is_none() && util::data_dir().exists();
    if ours && ask(tr("Delete your settings, notes and lists too?"), MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2) == IDYES {
        let _ = std::fs::remove_dir_all(util::data_dir());
    } else if ours {
        smooth_core::store::forget(&util::data_dir());
    }
    ask(tr("Smooth Desktop has been removed."), MB_OK | MB_ICONINFORMATION);
    if exe() == to {
        // A running program cannot delete itself, so a command does it a moment later:
        // this one file, and its folder if nothing else is in it.
        let line = format!("/C ping -n 4 127.0.0.1 >nul & del /q \"{}\" & rmdir \"{}\"", to.display(), home().display());
        Command::new("cmd.exe").raw_arg(line).current_dir(std::env::temp_dir()).creation_flags(CREATE_NO_WINDOW.0).spawn().map_err(wrong)?;
    } else {
        let _ = std::fs::remove_file(&to);
        let _ = std::fs::remove_dir(home());
    }
    Ok(())
}

pub fn failed(e: &Error) {
    if std::env::var_os("SMOOTH_TEST").is_some() {
        return eprintln!("{e}");
    }
    unsafe {
        MessageBoxW(None, &HSTRING::from(e.message()), w!("Smooth Desktop"), MB_OK | MB_ICONERROR);
    }
}
