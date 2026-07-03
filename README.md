# Qwerty Learner Desktop

English | [简体中文](README.zh-CN.md)

Qwerty Learner Desktop packages Qwerty Learner as a compact desktop app for vocabulary practice, typing muscle-memory training, and small-window "moyu" sessions.

This is a personal desktop-focused fork for running Qwerty Learner in a small, low-friction window. It is not an upstream maintenance project for Qwerty Learner itself; bug reports and feature requests about the original learning app, dictionaries, and content should go to the upstream project.

## Features

- Desktop app powered by Tauri 2.
- Startup window sizing with `--size`, `--width`, and `--height`.
- Optional always-on-top mode for a small floating practice window.
- TUI-like compact theme, enabled by default in the desktop build.
- Browser build remains available through Vite.
- Legacy Go wrapper can serve the built web app as a standalone local binary.
- Existing Qwerty Learner dictionaries and typing practice workflows, redistributed as-is.

## Intended Use

Use this project when you want Qwerty Learner as a local desktop app, especially for quick practice sessions in a small window while keeping the main screen free.

This project is not a hosted sync service and does not provide account, cloud storage, or shared-user backend features. Practice data is stored locally by the web app runtime.

This fork does not maintain Qwerty Learner's dictionary catalog, learning content, online deployments, community operations, or browser-first product roadmap.

## Quick Start

Install Node.js, Rust, Cargo, and Go. This repository currently uses Yarn 1 through `npx yarn@1.22.22`, so a global Yarn install is optional.

Install frontend dependencies:

```bash
cd qwerty-learner
npx yarn@1.22.22 install
```

Run the browser app:

```bash
npx yarn@1.22.22 dev
```

Run the desktop app in development mode:

```bash
npx yarn@1.22.22 desktop:dev -- -- --size 640x420
```

Build the desktop binary:

```bash
npx yarn@1.22.22 desktop:build:bin
```

Build a Debian package:

```bash
npx yarn@1.22.22 desktop:build:deb
```

Build the browser bundle:

```bash
npx yarn@1.22.22 build
```

## Desktop Usage

After `desktop:build:bin`, the Linux binary is written to:

```bash
qwerty-learner/src-tauri/target/release/qwerty-learner
```

Examples:

```bash
./qwerty-learner/src-tauri/target/release/qwerty-learner --size 520x420
./qwerty-learner/src-tauri/target/release/qwerty-learner --width 700 --height 500
./qwerty-learner/src-tauri/target/release/qwerty-learner --size 480x360 --always-on-top
./qwerty-learner/src-tauri/target/release/qwerty-learner --size 900x650 --no-tui
```

Supported desktop flags:

- `--size 640x420` or `--size=640x420`
- `--width 700` or `--width=700`
- `--height 500` or `--height=500`
- `--tui`
- `--no-tui`
- `--always-on-top`
- `--normal-window`

Window sizes are clamped to a usable range so the app cannot start as an invisible or impractically tiny window.

## Legacy Go Wrapper

The Go wrapper embeds `webdist/` and serves the browser build as a local standalone binary.

```bash
cd qwerty-learner
npx yarn@1.22.22 build
cd ..
rm -rf webdist/build
cp -r qwerty-learner/build webdist/
go build -o qwerty-learner-desktop ./...
./qwerty-learner-desktop
```

The Tauri app is the preferred desktop distribution path. The Go wrapper is kept for compatibility and quick local serving.

## Repository Layout

- `qwerty-learner/` - React/Vite app and Tauri desktop shell.
- `qwerty-learner/src-tauri/` - Tauri 2 Rust application.
- `internal/`, `main.go`, `webdist/` - legacy Go wrapper for serving the built web app.
- `scripts/` - helper scripts inherited from the Go wrapper distribution.
- `qwerty-learner/docs/` - inherited screenshots and lightweight documentation links.

## Development

Common checks:

```bash
cd qwerty-learner
npx yarn@1.22.22 lint
npx yarn@1.22.22 build
cd src-tauri
cargo test
```

To verify the Go wrapper after rebuilding `webdist/build`:

```bash
go test ./...
go build ./...
```

See [CONTRIBUTING.md](CONTRIBUTING.md) for the narrow contribution scope of this fork.

Upstream Qwerty Learner source is included through `git subtree` under `qwerty-learner/`. Maintainer notes for occasional upstream imports are in [docs/UPSTREAM_SYNC.md](docs/UPSTREAM_SYNC.md).

## Security And Privacy

The app is designed for local practice. It does not require credentials for normal use. Avoid committing local build artifacts, generated packages, browser profiles, exported practice data, or any personal dictionary files that contain private content.

If you report a security issue, please avoid posting private data in a public issue. Open a minimal issue first and arrange a private handoff with the maintainer.

## Attribution

This repository builds on:

- [Qwerty Learner](https://github.com/Kaiyiwing/qwerty-learner), the original typing and vocabulary practice application.
- [go-qwerty-learner](https://github.com/no-src/go-qwerty-learner), the original Go standalone wrapper.

## License

AGPL-3.0-or-later. See [LICENSE](LICENSE).
