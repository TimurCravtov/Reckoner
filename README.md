<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/logo-lockup-dark.png">
  <img src="docs/assets/logo-lockup-light.png" alt="Reckoner: a folder with mountains rising out of it" height="72">
</picture>

**Reckoner :: Making your Computer OK**

[![platforms](https://img.shields.io/badge/platforms-Windows%20%C2%B7%20macOS%20%C2%B7%20Linux%20%C2%B7%20Android-3c73ad?style=flat-square&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSJ3aGl0ZSIgc3Ryb2tlLXdpZHRoPSIyIiBzdHJva2UtbGluZWNhcD0icm91bmQiIHN0cm9rZS1saW5lam9pbj0icm91bmQiPjxyZWN0IHg9IjIiIHk9IjQiIHdpZHRoPSIxNCIgaGVpZ2h0PSIxMCIgcng9IjEuNSIvPjxwYXRoIGQ9Ik02IDE4aDZNOSAxNHY0Ii8%2BPHJlY3QgeD0iMTciIHk9IjkiIHdpZHRoPSI1LjUiIGhlaWdodD0iMTEiIHJ4PSIxLjIiLz48L3N2Zz4%3D)](#android)
[![includes](https://img.shields.io/badge/includes-Files%20%C2%B7%20ZIP%20%C2%B7%20Task%20manager-2d2d2d?style=flat-square&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSJ3aGl0ZSIgc3Ryb2tlLXdpZHRoPSIyIiBzdHJva2UtbGluZWNhcD0icm91bmQiIHN0cm9rZS1saW5lam9pbj0icm91bmQiPjxwYXRoIGQ9Ik0zIDZhMiAyIDAgMCAxIDItMmg1bDIgMmg3YTIgMiAwIDAgMSAyIDJ2MTBhMiAyIDAgMCAxLTIgMkg1YTIgMiAwIDAgMS0yLTJ6Ii8%2BPC9zdmc%2B)](#features)
[![previews](https://img.shields.io/badge/previews-Pictures%20%C2%B7%20SVG%20%C2%B7%20PDF-3c73ad?style=flat-square&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSJ3aGl0ZSIgc3Ryb2tlLXdpZHRoPSIyIiBzdHJva2UtbGluZWNhcD0icm91bmQiIHN0cm9rZS1saW5lam9pbj0icm91bmQiPjxwYXRoIGQ9Ik0yIDEyczMuNS02IDEwLTYgMTAgNiAxMCA2LTMuNSA2LTEwIDZTMiAxMiAyIDEyeiIvPjxjaXJjbGUgY3g9IjEyIiBjeT0iMTIiIHI9IjMiLz48L3N2Zz4%3D)](#features)
[![built with](https://img.shields.io/badge/built%20with-Rust%20%C2%B7%20Tauri%20%C2%B7%20Svelte-2d2d2d?style=flat-square&logo=rust&logoColor=white)](#built-with)

Tabs and split view · previews pictures and PDFs · opens ZIPs like folders · built-in task manager
<br>[Features](#features) · [Shortcuts](#shortcuts) · [Android](docs/android.md) · [Developing](#developing) · [Changelog](CHANGELOG.md)

</div>

## Contents

- [About](#about)
- [Features](#features)
- [Shortcuts](#shortcuts)
- [Android](#android)
- [Developing](#developing)
- [Layout](#layout)
- [Built with](#built-with)

## About

Reckoner is a small file explorer and task manager for computers and Android phones, built with Rust,
[Tauri](https://tauri.app) and [Svelte](https://svelte.dev). It puts your folders, drives, cloud storage and running
programs in one window, with tabs, split view, side-panel previews and ZIP support built in. It is a sample project.

## Features

- **Home and navigation:** a Home page with your usual folders, drives and their free space, and the folders you opened
  last; This PC for every drive; Back, Forward, Up, mouse side buttons, and a clickable path bar you can also type into.
- **Tabs and split view:** open folders in tabs, close one with the mouse wheel, or `Alt` + click a tab to give it a
  pane of its own (and again to bring it back). Drag tabs into another order, into another pane, or to the side of a
  pane to split it.
- **Selecting and managing:** drag a box over files and folders (`Ctrl` + drag adds more), `Ctrl` + click,
  `Shift` + click and `Ctrl+A`. Make folders, rename, delete (to the recycle bin on a computer), and open a file in the
  app the system has for it — on Windows, each file carries that app's icon on its corner.
- **Icon sets:** six looks for Home, folders, drives and files, to choose or mix in **Settings → Icons**.
- **Right-click menus:** on Windows, **Open with** and its apps, cut, copy and paste (also to and from Explorer), copy as
  path, shortcuts and properties. **Show more options** opens Windows' own full menu, with what other programs add to it.
- **Previews:** click a picture (PNG, JPG, GIF, WebP, AVIF, BMP, ICO, SVG), video, PDF, web page, or text or source code
  file to see it on the right. Pictures zoom with the mouse wheel, pan by dragging and double-click to fit; PDFs show
  clickable sections and links; Markdown is shown rendered or raw; Word, PowerPoint and Excel files are drawn by
  Office itself, if it is installed (Windows); web pages are shown without scripts or anything from the internet. Turn the panel on or
  off under **View → Preview on click**.
- **Search:** find files by name in the open folder and everything inside it, or on all your drives from Home and This PC.
  Turn on hidden items to search those too.
- **ZIP files:** open `.zip` files like folders, open or preview files inside them, extract all or only what is selected
  without replacing existing files, and compress files or folders into new ones with live progress.
- **Views, zoom and folder sizes:** details or large icons per tab, sortable and reorderable columns, `Ctrl` + mouse
  wheel (or `Ctrl` with `+`, `-` or `0`) to zoom the list, hidden items on or off, and light or dark mode. Selecting a
  folder shows how much room it takes in the status bar; **View → Folder sizes** counts every folder in the list.
- **Cloud shortcuts:** Google Drive, OneDrive, Dropbox and iCloud Drive get their own place in the sidebar and on Home
  automatically if their app is installed.
- **Widgets:** put a clock, CPU and memory graphs, an internet speed test, notes and pinned files and folders on Home. Drag
  them anywhere, resize them by the corner, and right-click one for more. They close up gaps by themselves, unless you
  turn that off under **Add**. The speed test uses Cloudflare's servers and
  only runs when you start it.
- **Task manager:** see CPU, memory and disk use of every running program, and end a task when needed.
- **Island (Windows):** a small pill at the edge of the screen with the time, or the music that plays in any app. Click it
  to play, pause, skip or seek, to start your favorite apps, to look at a calendar, to run your own Go, Python and Bash scripts, and to set Wi-Fi, Bluetooth, sound and brightness. Drag it to any edge of any screen, with a
  right-click on the way to put it in the middle of the nearest one, or onto the **×** to remove it; the button beside Reckoner's name or **Settings** brings it back. Right-click it for its own settings:
  background, transparency, accent colour, size, which tabs it has and in what order, tabs of your own with the widgets you pick, how many apps it shows, and what it shows while it is closed.
  It hides during full-screen films and games.
- **Always ready (Windows):** `Win + Alt + E` opens Reckoner from anywhere. Closing the window leaves it in the tray so
  the shortcut keeps working without keeping the window in memory; right-click the tray icon to turn the shortcut off,
  start with Windows, or quit.
- **Show in folder (Windows):** turn it on in **Settings**, and a file that Firefox or another app shows in its folder
  comes up in Reckoner instead of Explorer. It works while Reckoner is in the tray.

## Shortcuts

| Shortcut | What it does |
| --- | --- |
| `Win + Alt + E` | Open Reckoner from anywhere (Windows) |
| `Ctrl + T` / `Ctrl + W` | New tab / close tab |
| `Ctrl + Tab` / `Ctrl + Shift + Tab` | Next / previous tab |
| `Alt + click` on a tab | Open or leave split view |
| Middle click | Open a folder or ZIP in a new tab; close a tab |
| `Alt + Left` / `Right` / `Up` | Back, Forward, Up (`Backspace` also goes back) |
| `Ctrl + L` or `Alt + D` | Type a path in the address bar |
| `Ctrl + F` or `F3` | Search |
| Hold `Ctrl` in the task manager | Stop updating the list, as **Pause** does |
| `Ctrl + Shift + N` | New folder |
| `F2` / `Delete` / `F5` (`Ctrl + R`) | Rename / delete / refresh |
| `Ctrl + A` | Select all |
| `Ctrl + C` / `Ctrl + X` / `Ctrl + V` | Copy / cut / paste files |
| `Ctrl + Shift + C` | Copy as path |
| `Alt + Enter` | Properties |
| `Shift + F10` | Windows' own full menu |
| `Ctrl + wheel`, `Ctrl +` `+` / `-` / `0` | Zoom the file list in, out, or back to normal |

## Android

On Android, Reckoner asks for **All files access** to browse shared storage (Phone, Downloads, Documents, Camera and
Pictures). Phones have no recycle bin, so a delete cannot be undone, and a folder can only be deleted once it is empty.

For running on a phone with hot reload and building an APK, see [`docs/android.md`](docs/android.md).

## Developing

Needs Node 22.18 or later, Rust, and the [Tauri prerequisites](https://tauri.app/start/prerequisites/).

```sh
npm install
npm run app       # the desktop app, with hot reload
npm run check     # type check
npm test          # the TypeScript tests
cargo test --manifest-path src-tauri/Cargo.toml
npm run tauri build
```

For the phone, see [`docs/android.md`](docs/android.md).

## Layout

| Path | What is there |
| --- | --- |
| `src/` | The Svelte client |
| `src/lib/backend` | The calls into Rust |
| `src/lib/explorer` | The toolbar, sidebar, tabs, file list, jobs and navigation |
| `src/lib/preview` | The preview panel |
| `src/lib/isle` | The island at the edge of the screen |
| `src/lib/tasks` | The task manager |
| `src/lib/platform` | What differs on a phone |
| `src/lib/settings`, `src/lib/ui` | Theme and options; shared pieces |
| `src-tauri/src` | The Rust commands (`files.rs`, `places.rs`, `sizes.rs`, `zips.rs`, `search.rs`, `tasks.rs`, `pick.rs`, `shell.rs`, `apps.rs`, `ready.rs`, `stops.rs`) |
| `src-tauri/gen/android` | The Android app |
| `scripts/` | Tests |

## Built with

[Tauri 2](https://tauri.app) and Rust, [Svelte 5](https://svelte.dev), [pdf.js](https://mozilla.github.io/pdf.js/) for
PDF previews, [marked](https://github.com/markedjs/marked) for Markdown, [zip](https://github.com/zip-rs/zip2) for archives, [sysinfo](https://github.com/GuillaumeGomez/sysinfo)
for the task manager, [trash](https://github.com/Byron/trash-rs) for the recycle bin on computers,
[fs4](https://github.com/al8n/fs4-rs) for drive space, and the Windows Shell APIs via `windows-rs` for drive names and
default-app icons on Windows.
