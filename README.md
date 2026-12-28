# Reckoner

A small file explorer for computers and Android phones, built with Rust, [Tauri](https://tauri.app) and
[Svelte](https://svelte.dev). It is a sample project.

## Features

- Browse folders, with Back, Forward, Up and a clickable path
- Shortcuts to the usual folders and drives
- Open a file in the app the system has for it
- Make a folder, rename, delete (to the recycle bin on a computer)
- Hidden files on or off, light and dark

On Android, Reckoner asks for "All files access". Phones have no recycle bin, so a delete cannot be undone, and a
folder can only be deleted once it is empty.

## Developing

Needs Node 22.18 or later, Rust, and the [Tauri prerequisites](https://tauri.app/start/prerequisites/).

```
npm install
npm run app       # the desktop app, with hot reload
npm run check     # type check
npm test          # the TypeScript tests
cargo test --manifest-path src-tauri/Cargo.toml
npm run tauri build
```

For the phone, see [docs/android.md](docs/android.md).

## Layout

| Path | What is there |
|---|---|
| `src/` | The Svelte client |
| `src/lib/backend` | The calls into Rust |
| `src/lib/explorer` | The toolbar, sidebar, file list and navigation |
| `src/lib/platform` | What differs on a phone |
| `src/lib/settings`, `src/lib/ui` | Theme and options; shared pieces |
| `src-tauri/src` | The Rust commands (`files.rs`, `places.rs`) |
| `src-tauri/gen/android` | The Android app |
| `scripts/` | Tests |
