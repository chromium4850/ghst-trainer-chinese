# Contributor and agent guidance

## Project

- Repository: https://github.com/chromium4850/ghst-trainer-chinese
- Unofficial GPL-3.0-or-later derivative of yrndeen/ghst-trainer v0.4.6.
- Preserve upstream history, author credits, LICENSE, NOTICE and third-party notices.
- Communicate with the maintainer in Chinese. README.md is Simplified Chinese (the repository default); README.en.md is English. Keep both equivalent.

## Behavior to preserve

- Support Darner and Larp image recognition and mod loading.
- Keep Chinese official vehicle/weapon names keyed by internal ID; no weapon category suffixes.
- Keep Chinese IME, full-pinyin, initials, English and internal-ID search.
- Keep overlay stacking and host F10 input-yield fixes.
- Default action bindings are Ctrl+top-row 1–6; keep compiled defaults, example INI and both READMEs consistent.
- Larp F5/F6/F10 are host controls. Do not restore old trainer bindings on those keys.
- Menu-reserved numpad keys remain forbidden even with modifiers.
- Distinguish source compatibility, automated tests, installation and in-game validation.

## Verification and release

- Run `cargo +stable test --workspace --locked` after behavior changes.
- Run `cargo +stable clippy --workspace --all-targets --locked -- -D warnings` and release build before publishing.
- Use the Windows packaging script in tools/package-release.ps1.
- Binary packages include active INI, bilingual instructions, licenses and checksums.
- Release assets also include matching source. Keep binaries, logs, saves, caches and IDE state out of source commits.
- Use new derivative tags such as v0.4.6-cn.1; never rewrite upstream tags.
- Never replace a DLL in a running game. Do not publish or push without maintainer authorization.
- Preserve existing user changes and follow applicable machine-level work-directory instructions.
