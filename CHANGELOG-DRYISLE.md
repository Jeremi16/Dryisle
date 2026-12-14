# Dryisle changelog

Dryisle's own changes and the Isle versions merged in. Isle's own changelog stays in `CHANGELOG.md`, untouched,
so merging upstream does not conflict there.

## Unreleased (0.1.0)

### Upstream
- Merged Isle `main` at `6d86c17` (Isle 1.8.6), from https://github.com/zickrian/isle, with its full history.

### Changed (plan phase 01)
- Workspace builds only `isle-assistant`, `isle-core` and `isle-windows`. The GNOME crates stay in the tree, unbuilt.
- The program is `dryisle.exe` (crate folder unchanged), version `0.1.0`.
- Its own identity, so it runs beside Isle: data in `%APPDATA%\Dryisle` and `%LOCALAPPDATA%\Dryisle`, its own
  single-instance mutex, window classes, agents pipe, startup entry and identity package name (`Jeremi16.Dryisle`).
- Updates are off (cargo feature `updater`, off by default): the app never asks GitHub for a new version and never
  runs a setup. Its addresses already point at Jeremi16/Dryisle.
- Bug reports, links and the lyrics service's User-Agent point at Jeremi16/Dryisle.
- Isle's CI and release jobs run only in Isle's repository; the Rust job (format, clippy, tests) runs here too.
