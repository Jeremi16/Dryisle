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

### Added (plan phases 02–06, not yet run on Windows)
- Taskbar detection (phase 02): the taskbar's slot found from `Shell_TrayWnd` and UI Automation; with
  `DRYISLE_DEBUG_SLOT=1`, red frames and `%LOCALAPPDATA%\Dryisle\taskbar.log`.
- The island docked in the taskbar as a pill (phase 03), its panel opening 8 px above the taskbar;
  `DRYISLE_TASKBAR=0` keeps Isle's island at the top of the screen.
- Taskbar interaction (phase 04): a click outside closes the island; Start, Search, Quick Settings and menus close
  it and hold alerts; the pill hides with an auto-hidden, full-screen or missing taskbar; middle click plays or
  pauses, the wheel changes the volume; "Position in taskbar" in the tray menu.
- Taskbar look (phase 05): hover lightens the pill, no aura or cover wash with high contrast or transparency off,
  the pill stowed when the taskbar is too short for it.
- Taskbar settings (phase 06): `"taskbar"` in `settings.json` (position, offset, maximum width, hide with an
  auto-hidden taskbar, fall back to the top), in Settings → Island → Taskbar, applied live.

### Added (plan phase 07)
- Signed updates: an update's setup must carry a minisign signature from a key in
  `packaging/windows/minisign.pub`, whose trusted comment names that setup's file and version; otherwise it is
  deleted and nothing runs. With no key in that file, every update is refused. The updater stays off by default
  (cargo feature `updater`).
- Dryisle's own setup, `packaging/windows/dryisle.iss` (`dryisle-<version>-windows-x64-setup.exe`): its own id in
  Installed apps, folder, mutex and Run value, so it never touches an Isle installed beside it.
- `.github/workflows/dryisle-ci.yml`: format, clippy (with and without `updater`), tests, a build and the setup's
  script, on Windows. `.github/workflows/dryisle-release.yml`: on a `v*` tag, builds and signs the setup and
  attaches it, with its `.sha256` and `.minisig`, to a draft release (published by hand).
- The setup has no Authenticode signature yet: SmartScreen warns once, and there is no identity package
  (notifications and calendars) in these releases.
