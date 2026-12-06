# GHST Trainer Chinese

基于 [yrndeen/ghst-trainer](https://github.com/yrndeen/ghst-trainer) v0.4.6 的本地中文定制项目，使用 Rust 编写。
保留上游 GPL-3.0-or-later 许可证及第三方声明。

## 当前改动

- 简体中文菜单，按游戏内部 ID 匹配官方车辆和武器名称。
- Larp 的 `larp-image-*.dll` 识别和 F10 设置菜单让出处理。
- 修复 GHST 悬浮菜单被游戏窗口遮挡的问题。
- 中文、全拼和首字母搜索，同时保留英文名称及内部 ID 搜索。
- 搜索页面按 Ctrl+F 打开原生 Windows 输入框，支持中文输入法和粘贴。
  选词后按 Enter 应用，Esc 取消；也可在菜单搜索页直接输入拼音。

中文搜索版通过 128 项相关测试；实际输入法和游戏交互仍需运行验证。
多音字当前使用字典默认读音。

## 构建

需要 Rust stable 和 Windows MSVC 工具链。
如需将构建产物存到项目外，可自行设置 `CARGO_TARGET_DIR`。

```powershell
cargo +stable test -p leonida-menu -p ghst-trainer --locked
cargo +stable build -p ghst-trainer --release --locked
```

产物默认为 `target\release\ghst_trainer.dll`（设置 `CARGO_TARGET_DIR` 时在指定目录下），
安装时命名为 `ghst-trainer.dll`，复制到运行器的 `mods` 目录。
替换前退出游戏，并保留现有配置和旧 DLL 备份。

## Larp 快捷键配置

F4 打开 GHST。Larp 本身占用 F5/F6，建议在 DLL 旁放置 `ghst-trainer.ini`：

```ini
[keys]
spawn_vehicle = Ctrl+1
give_weapons = Ctrl+2
clear_wanted = Ctrl+3
never_wanted = Ctrl+4
invincible = Ctrl+5
spawn_companion = Ctrl+6
```

这里是主键盘数字，部分小键盘键被 GHST 菜单保留，不能用于上述绑定。

## 来源

本项目是 [yrndeen/ghst-trainer](https://github.com/yrndeen/ghst-trainer) 的非官方衍生版。
保留官方完整 Git 历史，以 v0.4.6 为基点，中文定制改动作为其后的独立提交（2026-12-06）。
原作者及贡献者的版权与署名予以保留；本项目继续按 GPL-3.0-or-later 发布。
上游使用说明见 [README.md](README.md)，第三方声明见 [THIRD_PARTY.md](THIRD_PARTY.md)。
