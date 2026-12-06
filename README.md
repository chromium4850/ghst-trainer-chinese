# GHST Trainer Chinese

English | [简体中文](README.zh-CN.md)

An **unofficial derivative** of [yrndeen/ghst-trainer](https://github.com/yrndeen/ghst-trainer) **v0.4.6**, written in Rust, supporting the Windows x64 mod loaders in **Darner and Larp**.

Repository: https://github.com/chromium4850/ghst-trainer-chinese

Original Git history, author/contributor credits and **GPL-3.0-or-later** licensing are preserved. Chinese localization, search and compatibility modifications started on 2026-12-06. This is not an official upstream Chinese edition. No game files are included.

## Features and compatibility

- Simplified Chinese menus and official vehicle/weapon names mapped by internal ID; no category suffixes on weapon names.
- Search Chinese labels, English names and internal IDs; full pinyin, initials and Windows Chinese IME input.
- Player, Character, Weapons, Vehicles, Boats, Aircraft, Teleport, World and Settings pages.
- Recognizes `darner-image-*.dll` and `larp-image-*.dll`.
- Overlay stacking fix; yields input to Larp's F10 settings panel.

**Validation:** the earlier Chinese-search DLL was installed on Larp v1.1.8. Automated tests and successful builds do not establish that every feature works in-game. Darner loader/image recognition is supported in source, but this Chinese-search version has not completed in-game validation on Darner. IME candidates, controller interactions and other runner versions still require runtime testing. Compatibility with arbitrary future versions is not guaranteed.

## Download

Download `ghst-trainer-chinese-VERSION-windows-x64.zip` from [Releases](https://github.com/chromium4850/ghst-trainer-chinese/releases). Contents:

```text
ghst-trainer.dll
ghst-trainer.ini                 ready-to-use defaults
ghst-trainer.example.ini         configuration reference
README.md / README.zh-CN.md
LICENSE / NOTICE.md / THIRD_PARTY.md / LICENSE-pinyin.txt
SHA256SUMS.txt
```

A matching source ZIP is attached separately. GitHub's “Code → Download ZIP” contains source, not a compiled DLL. If no release exists yet, use a successful Actions artifact (usually requires login) or build locally.

## Install on Darner

1. Exit the game and Darner.
2. Press Win+R and open `%LOCALAPPDATA%\darner\mods`. Create `mods` if needed.
3. Copy `ghst-trainer.dll` and `ghst-trainer.ini` there. Keep the supplied license notices.
4. Launch Darner normally, enter the game and press **F4**.

```text
%LOCALAPPDATA%\darner\mods\
  ghst-trainer.dll
  ghst-trainer.ini
```

The loader should report GHST loaded. Check `ghst-trainer.log` beside the DLL for diagnostics. Do not place the DLL inside game content archives.

## Install on Larp

1. Exit the game and Larp.
2. Locate the runner, commonly `Larp\bin\larp.exe`.
3. Copy `ghst-trainer.dll` and `ghst-trainer.ini` into **`Larp\mods`**:

```text
Larp\
  bin\larp.exe
  mods\
    ghst-trainer.dll
    ghst-trainer.ini
```

4. Start Larp normally, enter the game and press **F4**.

Larp v1.1.8 source scans the parent-of-EXE-directory's `mods`, the EXE directory's `mods`, then `%LOCALAPPDATA%\larp\mods`. The last path is an alternative for nonstandard layouts. Choose one location; remove stale/renamed duplicate GHST DLLs. `LARP_NO_MODS=1` disables mod loading. Sharing Darner save data does not imply sharing its mod directory.

## Menu and gameplay controls

These are this derivative's **compiled defaults and packaged configuration**. An existing INI overrides defaults: review `[keys]` and restart after upgrading.

| Keyboard | Controller | Action |
|---|---|---|
| F4 | RB + d-pad left | Open / close menu |
| Up / Down or numpad 8 / 2 | d-pad up / down | Move selection |
| Left / Right or numpad 4 / 6 | d-pad left / right | Change value; page through long lists |
| Enter or numpad 5 | A | Select / toggle |
| Tab or numpad 9 | RB on release | Next tab |
| Shift+Tab or numpad 7 | LB | Previous tab |
| Backspace or numpad 0 | B | Delete last search character; back when empty |
| Ctrl+F on searchable pages | — | Open IME-capable search dialog |
| F1 / F10 | — | Yield input to host menus |
| — | Y | Jump to next initial-letter group |

| Action hotkey | Action |
|---|---|
| Ctrl+1 | Spawn configured vehicle (default `sanchez`) |
| Ctrl+2 | Give configured weapons |
| Ctrl+3 | Clear wanted level |
| Ctrl+4 | Toggle never wanted |
| Ctrl+5 | Toggle invincibility |
| Ctrl+6 | Spawn companion |
| F11 | Spawn prop |
| F12 | Inspect state and write log |
| Shift+F12 | Inspect the object you are looking at |

Use **top-row digits**, not numpad digits. Modifiers must match exactly. Action bindings can be changed or set to `off` in `[keys]`. Menu-reserved keys and F1/F2/F3/F7/F8/F9/F10/`[`/`]` are refused even with Ctrl.

**Larp conflicts:** F5 toggles forced on-foot mode (which can disable vehicle W/S), F6 toggles mouse capture, and F10 opens settings. Do not restore old GHST F5/F6 bindings. When using WorldSmith too, F2 for its menu and F3 for its prompt action are suggested settings; GHST does not configure WorldSmith automatically.

Search pages capture letters/digits, including WASD. Close the menu before controlling your character. Action hotkeys do not suppress the same keys in the game or other mods.

## Chinese and pinyin search

On a searchable vehicle, weapon or character page:

- Type full pinyin or initials directly, e.g. `jingche` / `jc` for a matching “警车” label.
- Press **Ctrl+F**, type with a Chinese IME or paste text. After selecting an IME candidate, press **Enter** again to apply. **Esc** cancels.
- Apply an empty dialog to clear the filter; Backspace in the menu deletes one character.
- Pinyin uses dictionary-default pronunciations, without contextual disambiguation of polyphonic characters. Search matches actual names, not arbitrary synonyms.

## Update, uninstall and troubleshooting

Exit before updating; back up the old DLL/INI, replace the DLL and merge settings as needed. Replacing a DLL does not rewrite old hotkeys in an existing INI. To uninstall, remove the GHST DLL; optionally remove its INI and log. No save changes are needed.

- No F4 menu: verify the loading path, a single GHST copy, enabled mods, `ghst-trainer.log` and runner logs.
- WASD stops while browsing: searchable pages capture letters; close the menu with F4.
- Old hotkeys still fire: inspect the INI beside the loaded DLL, then restart.
- A feature is unavailable: upstream unverified/pending entries remain; not every menu entry is fully working.

## Build and publish

Windows x64, Rust stable and Visual Studio C++ Build Tools (MSVC and Windows SDK):

```powershell
cargo +stable test --workspace --locked
cargo +stable build --release --locked --target x86_64-pc-windows-msvc -p ghst-trainer
```

Output: `target\x86_64-pc-windows-msvc\release\ghst_trainer.dll`; rename it to `ghst-trainer.dll` for installation. If `CARGO_TARGET_DIR` is set, use that directory instead.

Actions runs tests, Clippy, builds and packaging on main pushes, PRs or manual dispatch. Pushing a new tag such as `v0.4.6-cn.1` publishes a Release with the DLL, installation ZIP, matching source ZIP and SHA-256 checksums. Use a new tag; do not move upstream tags. Distribute binaries through Releases rather than committing them to source history.

## License and attribution

Original project: [yrndeen/ghst-trainer](https://github.com/yrndeen/ghst-trainer). Original author and contributor notices are retained. See [LICENSE](LICENSE), [NOTICE.md](NOTICE.md) and [THIRD_PARTY.md](THIRD_PARTY.md). The pinyin dependency is MIT licensed; its full notice is in `LICENSE-pinyin.txt`. Distribute the matching complete source and build files with each binary release.
