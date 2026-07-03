# Qwerty Learner Frontend

This directory contains the React/Vite application and the Tauri desktop shell used by Qwerty Learner Desktop.

For the project overview, desktop usage, and release commands, start with the repository-level [README](../README.md).

## Common Commands

```bash
npx yarn@1.22.22 install
npx yarn@1.22.22 dev
npx yarn@1.22.22 lint
npx yarn@1.22.22 build
```

Tauri desktop commands:

```bash
npx yarn@1.22.22 desktop:dev -- -- --size 640x420
npx yarn@1.22.22 desktop:build:bin
npx yarn@1.22.22 desktop:build:deb
```

The desktop app supports startup flags such as `--size 520x420`, `--always-on-top`, and `--no-tui`.

## Notes

- TUI-like mode is available from the app UI and is enabled by default in the Tauri runtime.
- The browser build is emitted to `build/`.
- Tauri release artifacts are emitted under `src-tauri/target/release/`.
- Dictionary and learning-content maintenance is intentionally out of scope for this desktop fork.
