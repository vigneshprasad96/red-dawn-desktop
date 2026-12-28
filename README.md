<p align="center"><img src="docs/images/banner.webp" width="100%" alt="Smooth Desktop: the glass of the bar takes the colours of four wallpapers"></p>
<h1 align="center">Red Dawn Desktop</h1>
<p align="center">A changed version of <a href="https://github.com/laroping/smooth-desktop">Smooth Desktop</a>, with unread counts, a button for all desktops and cards on the desktop.<br>In the program itself, and below, it still goes by that name.</p>
<p align="center">A calm, fast desktop for Windows 11: a floating glass bar, Start, quick search, a file explorer and a task manager.<br>One file. Everything is undone the moment you quit.</p>
<p align="center">
  <img src="https://img.shields.io/badge/Windows%2011-x64-5aa8ff" alt="Windows 11, x64">
  <img src="https://img.shields.io/badge/written%20in-Rust-f07a5a" alt="Written in Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-GPL--3.0-35d6b4" alt="GPL 3.0"></a>
</p>
<p align="center"><a href="../../releases/latest"><b>Download</b></a> · <a href="#what-is-better-here">What is better</a> · <a href="#what-it-costs">What it costs</a> · <a href="#quit-and-it-is-gone">Quit, and it is gone</a> · <a href="CHANGELOG.md">Changes</a></p>

![Dark theme: quick settings, home panel and Start above the bar](docs/images/dark.webp)

Smooth Desktop takes the place of the taskbar, Start, Alt+Tab, quick settings, File Explorer, Task Manager and the menu of the desktop.
It is one native program written in Rust, drawn by the compositor that Windows itself uses. No browser engine, no service, no account.

<table>
<tr>
<td width="33%" valign="top"><b>Smooth</b><br>Everything moves on springs at the refresh rate of your screen, and can be interrupted at any moment. Even the text cursor glides.</td>
<td width="33%" valign="top"><b>Light</b><br>The bar rests at 0.02–0.05 % of the processor and about 40 MB of memory. An open folder window takes 11 MB. Nothing runs while nothing happens.</td>
<td width="33%" valign="top"><b>Fast</b><br>A folder window is on the screen in 115–135 ms, whatever drives are plugged in, and nothing stalls after that.</td>
</tr>
<tr>
<td width="33%" valign="top"><b>Reversible</b><br>Choose <i>Quit</i> and the taskbar, Explorer and Task Manager of Windows are back at once. No system file is ever touched.</td>
<td width="33%" valign="top"><b>Complete</b><br>Bar, Start, search, clipboard, screenshots, explorer, task manager. All in one exe, with nothing beside it.</td>
<td width="33%" valign="top"><b>Up to date</b><br>New versions install themselves, silently, while you are away. One switch turns that off.</td>
</tr>
</table>

## What this version adds

- **Unread counts.** Every app on the bar shows how many notifications wait. Microsoft Teams keeps its notifications to itself, so its unread
  chats are counted in its own list, and what its pop-ups say goes to the pill. Nothing of that is written down or leaves the computer.
- **Everything is said once.** While the pill shows notifications, the banners of Windows are off, and they are back when you quit. Those that ask something
  or are about safety stay. *Settings → Notifications* has the switch.
- **Desktops.** A button on the bar says which virtual desktop of Windows is on the screen, and shows them all: go to one, add, rename or close them, or drag
  windows from one to another.
- **Cards on the desktop.** The day in large type, what is unread, the music and how the computer is doing. *Settings → Appearance* has the switch.
- **[RustyFiles](https://github.com/gelenmedya/rustyfiles)** opens folders when it is installed. Without it, the built-in explorer does.
- Builds with the MinGW toolchain too, and updates come from this repository.

## See it

<table>
<tr>
<td width="50%" valign="top"><img src="docs/images/files.webp" alt="The file explorer with a folder of pictures"><br><sub><b>Explorer</b> · tabs, thumbnails, archives, a look into any file with <kbd>Space</kbd></sub></td>
<td width="50%" valign="top"><img src="docs/images/tasks.webp" alt="The performance page of the task manager"><br><sub><b>Task Manager</b> · processes, performance, startup, services, rules</sub></td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/images/clipboard.webp" alt="The clipboard list with a preview"><br><sub><b>What you copied</b> · <kbd>Win</kbd>+<kbd>V</kbd>, with pictures you can actually see</sub></td>
<td width="50%" valign="top"><img src="docs/images/settings.webp" alt="The appearance page of the settings"><br><sub><b>Settings</b> · every change applies at once</sub></td>
</tr>
</table>

## What is better here

Smooth Desktop grew out of two good projects: [Smooth](https://github.com/fursonek/smooth), a glass bar with Start and panels, and
[WinRust](https://github.com/HuhDept/WinRust), a set of tools with a file manager and a task manager. Here they are **one program with one look**, and
most of the work went into what you feel rather than what you can list:

- **Motion.** Tabs, hover, menus, dialogs, lists and the caret all follow exact time instead of a coarse timer, so nothing jumps and nothing drags on.
- **Opening a folder never waits for a drive.** Names and free space of all drives are read in the background. A sleeping USB stick used to freeze the window for up
  to a second; now it opens in 115–135 ms.
- **Details.** Icons sit exactly in the middle of their highlight. Gaps are equal. Cut files fade the moment you press <kbd>Ctrl</kbd>+<kbd>X</kbd>, even while another
  program holds the clipboard. The glass never shows what it should not.
- **Close to zero at rest.** Closed windows do not run, open ones sleep between events, and the memory needed for starting is given back.
- **One exe instead of many.** No installer, no administrator rights, no scheduled jobs of its own apart from *Start with Windows*, if you want it.
- **Leaving is one click.** Not an uninstaller that restores a list of changes: the changes only hold while the program runs.

## What it does

**The bar** has one island per thing: apps, date and weather, memory, processor, disks, network, GitHub activity, screen time, wallpaper. Drag islands and apps to
reorder them. Icons grow under the pointer, windows show live previews that can be dragged to where the window should go, a program that wants you turns amber.
It appears on every screen, at the bottom or at the top, and can hide by itself.

**The pill** in the middle shows what matters now: the music with a live sound wave, a running timer, the next event, a notification, a volume change, a
microphone or camera in use, a login code to copy. Click it and it becomes the home panel: a player, timer and focus mode, the last things you copied, files you
dropped there, to-dos, notifications and a calendar. “Dentist at 3 pm tomorrow” is enough to add an event.

**Start and search** open with the Windows key: apps, Steam games, settings, files, sums, a few words with a meaning of their own (`timer 10`, `yt lo-fi`,
`gh rust`), and the web.

![Quick search over the wallpaper](docs/images/search.webp)

**Quick search** opens with <kbd>Alt</kbd>+<kbd>Space</kbd> in any program: one line, the best answer on top, and the rest sorted into apps, commands, files and the web.

**The explorer** opens with <kbd>Win</kbd>+<kbd>E</kbd> and wherever a folder is opened. It has tabs, a tidy side pane, thumbnails, folder sizes, search, renaming of many
files at once, and undo. <kbd>Space</kbd> shows a look into the selected file: pictures, Photoshop files, and music and videos that play. ZIP archives open
like folders and are packed and unpacked without another program. The same menu, and pasting, work on the desktop.

**The task manager** opens with <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Esc</kbd>: processes, performance with graphs for every disk, network and graphics card, app
history, startup, users, services, and rules that a program keeps after a restart.

**What you copied** opens with <kbd>Win</kbd>+<kbd>V</kbd>: texts, links, colours, files and pictures. Type to search, and <kbd>Enter</kbd> puts it right where you were typing.
**A screenshot** flies into the pill and waits there for a few seconds. Drag it straight into a chat or a folder.

**Alt+Tab** shows live windows: type to filter, press a number to jump, <kbd>Delete</kbd> to close. **Quick settings** hold Wi-Fi, Bluetooth, sound output, a volume for every app,
brightness (external monitors too), power mode, a colour picker and the icons other programs keep in the notification area.

![Light theme: weather, home panel and Start](docs/images/light.webp)

Colours follow the wallpaper. There is a dark and a light theme, keyboard control everywhere, names and values for screen readers, and no movement when Windows is told to
show no animations. **16 languages:** English, Čeština, Deutsch, Español, Français, Italiano, Magyar, Polski, Português, Tiếng Việt, Türkçe, Русский, 日本語, 简体中文, 繁體中文, 한국어.

<details>
<summary><b>All keys</b></summary>

| Keys | |
|---|---|
| <kbd>Win</kbd> or <kbd>Ctrl</kbd>+<kbd>Esc</kbd> | Start and search |
| <kbd>Alt</kbd>+<kbd>Space</kbd> | quick search |
| <kbd>Win</kbd>+<kbd>E</kbd> | explorer |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Esc</kbd> | task manager |
| <kbd>Win</kbd>+<kbd>1</kbd>…<kbd>9</kbd> | that app on the bar; with <kbd>Shift</kbd> a new window |
| <kbd>Win</kbd>+<kbd>A</kbd> | quick settings |
| <kbd>Win</kbd>+<kbd>N</kbd> | notifications in the home panel |
| <kbd>Win</kbd>+<kbd>Ctrl</kbd>+<kbd>V</kbd> | volume of each app, and where the sound goes |
| <kbd>Win</kbd>+<kbd>B</kbd> | the notification-area icons, with the arrows |
| <kbd>Win</kbd>+<kbd>V</kbd> | what you copied; <kbd>Ctrl</kbd>+<kbd>Enter</kbd> copies it without pasting, <kbd>Ctrl</kbd>+<kbd>P</kbd> keeps it |
| <kbd>Alt</kbd>+<kbd>Tab</kbd> | windows |
| middle click on an app | a new window, or close it: *Settings → Bar → Apps* |
| drag a window's preview | move the window there, also to another screen; <kbd>Esc</kbd> puts it back |
| <kbd>Shift</kbd>+right click on a tray icon | pin it, unpin it or end its program |

Each of these can be handed back to Windows in the settings.

</details>

## Getting it

1. Download [`smooth-desktop.exe`](../../releases/latest) and put it in a folder where it can stay.
2. Start it. That is all.

It is not signed, so Windows SmartScreen may ask the first time: *More info → Run anyway*. The release page shows the SHA-256 of the file; compare it with
`Get-FileHash smooth-desktop.exe` if you like to be sure.

```
smooth-desktop.exe              the real thing
smooth-desktop.exe --try        beside the Windows taskbar, no keys taken
smooth-desktop.exe --install    copies it to your programs, with a shortcut
smooth-desktop.exe --quit       ends it
smooth-desktop.exe --restore    brings the taskbar of Windows back, whatever happened
```

Needs Windows 11 on x64.

### Updates

*Settings → About → Auto-update* is on by default. Every six hours the program asks GitHub whether there is a newer release. If there is one:

1. it is downloaded in the background, and thrown away unless its size and SHA-256 match what GitHub published;
2. it has to start and say its version before anything is replaced;
3. it takes over once you have not touched the computer for two minutes, and no game, film, open panel or timer is running. No question, no window;
4. the old version watches the first seconds of the new one. If it does not come up, the old one takes its place again and that release is not tried a second time.

Switch it off and nothing is looked for. *Check now* and *Install now* in the same place do it by hand.

## Quit, and it is gone

Replacing a part of the system is only acceptable if it can never leave you without one.

- **Settings → About → Quit**, or `--quit`: the taskbar, Explorer, Task Manager and all keys are those of Windows again, at once.
- What the taskbar was like is written down **before** it is hidden.
- A second, tiny process waits for the first. When Smooth Desktop crashes or is killed, even together with its process tree, that one puts the taskbar back.
- No system file is touched, nothing is injected into other programs, no administrator rights are needed.

To remove it for good, switch off *Start with Windows* if you had it on, quit, and delete the file. If you used `--install`, use *Installed apps* in Windows or
`--uninstall`. Settings and lists live in `%LOCALAPPDATA%\Smooth Desktop` and stay unless you delete them.

## What it costs

Measured with the release build on an ordinary desktop with 8 cores (16 threads) and Windows 11, December 2026. Processor time is that of the whole computer:

| | Processor at rest | Private memory |
|---|---|---|
| The bar, with memory, processor and disk islands on | 0.02–0.05 % | 36–42 MB, up to 60 MB after an hour of real use |
| The menu of the desktop, kept ready | 0 % | 11 MB |
| An open explorer window | 0–0.05 % | 11–12 MB |
| The open task manager, refreshing its list | 0.1–0.2 % | 14–15 MB |
| The guard that brings the taskbar back | 0 % | 3 MB |

| | |
|---|---|
| From opening a folder to seeing the window | 115–135 ms |
| Program file | 10.8 MB, nothing beside it |

The interface sleeps between events, and the compositor moves things without it. Processor time at rest comes from reading the load for the islands
every two seconds.

## Privacy

No telemetry and no account. It talks to the network only for this:

| | |
|---|---|
| Auto-update | asks GitHub for the latest release. Nothing about you is sent. Can be switched off |
| Weather | what you type to find your town, then its coordinates, to [Open-Meteo](https://open-meteo.com), once you switch it on |
| GitHub activity | your public contributions page, once you enter a user name |
| Calendars | the `.ics` addresses you add |

Login codes are found by looking at notifications on your computer, stay there, and are never written to the disk unless you pin one. The clipboard list is a folder on your
computer and nothing else. It can be switched off, and leaves out what password managers mark as private.

## Known limits

- The view with all virtual desktops is that of Windows, the same as Win+Tab.
- For Teams it is the number of unread chats, not of messages, and only with Teams in English. While Teams is minimised its list stands still, so the
  senders of new pop-ups are added until it is opened. Its pop-ups about calls and meetings, and any with an unknown button, stay as they are.
- While a program that runs as administrator is in front, Windows keeps its keys from normal programs. `smooth-desktop --keys-install` sets up a small helper with
  administrator rights that passes them on; `--keys-remove` takes it away. It is not updated by itself.
- Archives other than ZIP open in the program you have for them.
- Not tried: touch screens, ARM64.

## Building it

Get [Rust](https://rustup.rs) and the Visual Studio C++ build tools, then:

```
cargo build --release -p smooth-shell       target\release\smooth-desktop.exe
cargo test --workspace
```

| | |
|---|---|
| [`crates/shell`](crates/shell) | the program: bar, panels, settings, updates |
| [`crates/files`](crates/files) | the explorer and the desktop |
| [`crates/tasks`](crates/tasks) | the task manager |
| [`crates/picker`](crates/picker), [`crates/common`](crates/common) | what those two share |
| [`crates/core`](crates/core) | everything decided without asking Windows; fully unit-tested |
| [`crates/platform`](crates/platform) | windows, sound, media, notifications, network, taskbar |
| [`crates/compose`](crates/compose), [`crates/motion`](crates/motion), [`crates/shapes`](crates/shapes) | glass and text on the compositor, springs, colours |

[docs/DESIGN.md](docs/DESIGN.md) explains how it works and why. [CONTRIBUTING.md](CONTRIBUTING.md) says how to change it.

### Releasing

Raise `version` in [Cargo.toml](Cargo.toml), then push a tag such as `v1.2.0`. GitHub builds the program and publishes it, and every computer that has it
installed updates itself. The tag and the version have to be the same.

## Licence and thanks

Free software under the [GNU GPL, version 3](LICENSE). Red Dawn Desktop is [Smooth Desktop](https://github.com/laroping/smooth-desktop) by laroping (GPL-3.0),
changed on 28 December 2026 and later; [CHANGELOG.md](CHANGELOG.md) lists what is different. Smooth Desktop is a changed version of [Smooth](https://github.com/fursonek/smooth) by fursonek and its contributors
(GPL-3.0), changed since December 2026. The explorer, the task manager and what they share come from [WinRust](https://github.com/HuhDept/WinRust), © 2026 Lemxy, MIT or
Apache-2.0 ([licenses/winrust](licenses/winrust)), and are changed as well. Thank you all. Problems with this version belong
[here](../../issues), not there.

`motion`, `shapes` and `compose` can be used in anything, under MIT or Apache 2.0. Weather data by [Open-Meteo](https://open-meteo.com), CC BY 4.0.

An independent project, not affiliated with or endorsed by Microsoft. Windows is a trademark of Microsoft.
