# Contributing

Thanks for helping improve Qwerty Learner Desktop.

This repository is intentionally narrow. It exists to package Qwerty Learner as a small-window desktop app for local practice. It does not maintain Qwerty Learner itself, its dictionaries, hosted deployments, community links, or product roadmap.

## Development Setup

Install Node.js, Rust, Cargo, and Go. Use Yarn 1 through `npx yarn@1.22.22`.

```bash
cd qwerty-learner
npx yarn@1.22.22 install
```

## Common Checks

Frontend and desktop shell:

```bash
cd qwerty-learner
npx yarn@1.22.22 lint
npx yarn@1.22.22 build
cd src-tauri
cargo test
```

Go wrapper:

```bash
go test ./...
go build -o qwerty-learner-desktop ./...
```

## Desktop Development

Run the Tauri development build with an app-size argument:

```bash
cd qwerty-learner
npx yarn@1.22.22 desktop:dev -- -- --size 640x420
```

Build release artifacts:

```bash
npx yarn@1.22.22 desktop:build:bin
npx yarn@1.22.22 desktop:build:deb
```

## Pull Request Guidelines

- Keep changes focused and explain the user-visible behavior.
- Include tests or targeted verification for bug fixes and shared behavior changes.
- Keep contributions focused on desktop packaging, startup-window behavior, the compact theme, dependency upkeep, or local wrapper fixes.
- Send dictionary additions, content corrections, and upstream app feature requests to the original Qwerty Learner project instead of this fork.
- Do not commit generated build output, local packages, exported user data, credentials, or personal dictionaries with private content.
- For UI changes, check both the normal browser layout and the compact TUI-like mode.
- For Tauri changes, include the startup arguments you tested.

## Code Of Conduct

Be respectful and constructive. Prefer clear reproduction steps, small reviewable changes, and direct discussion of tradeoffs.
