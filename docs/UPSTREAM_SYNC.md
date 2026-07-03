# Upstream Sync

This repository vendors the upstream Qwerty Learner source under `qwerty-learner/` with `git subtree`.

The subtree exists only so this desktop fork can occasionally import upstream bug fixes and app changes. This project still does not maintain Qwerty Learner itself, its dictionaries, hosted deployments, community links, or product roadmap.

## One-Time Local Remote

Each local clone can add a convenience remote:

```bash
git remote add qwerty-upstream https://github.com/Kaiyiwing/qwerty-learner.git
```

If the remote already exists:

```bash
git remote set-url qwerty-upstream https://github.com/Kaiyiwing/qwerty-learner.git
```

## Pull Upstream Changes

Run this from the repository root:

```bash
git fetch qwerty-upstream
git subtree pull --prefix=qwerty-learner qwerty-upstream master --squash
```

If conflicts appear, resolve them with this fork's scope in mind:

- Keep Tauri desktop packaging.
- Keep startup window-size flags.
- Keep the compact TUI-like mode.
- Keep public docs clear that this is a small-window desktop fork.
- Do not reintroduce dictionary contribution/request flows in this repository.

After resolving conflicts:

```bash
cd qwerty-learner
npx yarn@1.22.22 lint
npx yarn@1.22.22 build
cd src-tauri
cargo test
cd ../../..
go test ./...
```

Then commit the merge result:

```bash
git add -A
git commit
```

## Current Baseline

The subtree was initialized from upstream `master` at:

```text
2498f753aaf955645f466664d3972c2c7d29dd55
```

The local desktop-fork changes are kept as ordinary commits on top of that subtree import.
