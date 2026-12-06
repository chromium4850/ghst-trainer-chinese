# GHST Trainer Chinese

简体中文 | [English](README.en.md)

基于 [yrndeen/ghst-trainer](https://github.com/yrndeen/ghst-trainer) **v0.4.6** 的非官方中文衍生版，使用 Rust 编写，支持 **Darner 和 Larp** 的 Windows x64 修改器加载方式。

项目地址：https://github.com/chromium4850/ghst-trainer-chinese

保留上游 Git 历史、原作者及贡献者署名，继续采用 **GPL-3.0-or-later**。本项目的中文化、搜索和兼容性修改始于 2026-12-06。不是原作者的官方中文版；不包含游戏文件。

## 功能与兼容范围

- 简体中文菜单；车辆、武器按内部 ID 对应官方名称，武器名称不附加分类后缀。
- 搜索中文显示名、英文名和内部 ID；支持全拼、首字母以及 Windows 中文输入法。
- 保留玩家、角色、武器、车辆、船只、飞机、传送、世界和设置页面。
- 支持 `darner-image-*.dll` 和 `larp-image-*.dll` 游戏映像识别。
- 修复菜单被游戏窗口遮挡的层级问题；为 Larp F10 设置菜单让出输入。

**验证状态：** Larp v1.1.8 已安装此前中文搜索版；当前源码的自动测试和构建不等于全部功能已在游戏中验证。Darner 加载接口与映像识别有源码支持，但本次中文搜索版尚未完成 Darner 游戏内实测。中文输入法候选窗、控制器和不同运行器版本需要实际验证；不保证任意未来版本兼容。

## 下载

在 [Releases](https://github.com/chromium4850/ghst-trainer-chinese/releases) 下载 `ghst-trainer-chinese-版本-windows-x64.zip`，解压后应包含：

```text
ghst-trainer.dll
ghst-trainer.ini                 可直接使用的默认配置
ghst-trainer.example.ini         配置参考
README.md / README.en.md
LICENSE / NOTICE.md / THIRD_PARTY.md / LICENSE-pinyin.txt
SHA256SUMS.txt
```

Release 另附对应源码 ZIP。GitHub 的 “Code → Download ZIP” 是源码，不含已编译 DLL。尚无 Release 时，可使用 Actions 成功构建的产物（下载通常需登录）或自行编译。

## Darner 安装

1. 退出 Darner 和游戏。
2. 按 Win+R，输入 `%LOCALAPPDATA%\darner\mods`。不存在则创建 `mods`。
3. 将包内 `ghst-trainer.dll` 和 `ghst-trainer.ini` 放入该目录，保留包内许可证文件。
4. 启动 Darner，进入游戏后按 **F4**。

```text
%LOCALAPPDATA%\darner\mods\
  ghst-trainer.dll
  ghst-trainer.ini
```

加载日志应显示 GHST 已加载，DLL 旁的 `ghst-trainer.log` 可用于诊断。不要把 DLL 放进游戏内容归档。

## Larp 安装

1. 退出 Larp 和游戏。
2. 找到 Larp 程序目录。常见布局是 `Larp\bin\larp.exe`。
3. 把 `ghst-trainer.dll` 和 `ghst-trainer.ini` 放到 **`Larp\mods`**：

```text
Larp\
  bin\larp.exe
  mods\
    ghst-trainer.dll
    ghst-trainer.ini
```

4. 正常启动 Larp，进入游戏后按 **F4**。

根据 Larp v1.1.8 源码，依次扫描 EXE 上一级的 `mods`、EXE 同目录的 `mods`、`%LOCALAPPDATA%\larp\mods`。非标准目录布局可使用后者。只选一个安装点，避免旧副本或不同文件名的重复 DLL；`LARP_NO_MODS=1` 会禁用模组加载。Larp 的存档目录与模组目录是两个概念，即使共享 Darner 存档也不代表共享模组。

## 菜单与游戏快捷键

以下是本衍生版**源码默认值及附带配置**。已有 INI 会覆盖默认值；升级时检查 `[keys]` 并重启游戏。

| 键盘 | 手柄 | 功能 |
|---|---|---|
| F4 | RB + 十字键左 | 打开／关闭菜单 |
| ↑ / ↓ 或小键盘 8 / 2 | 十字键上／下 | 移动选项 |
| ← / → 或小键盘 4 / 6 | 十字键左／右 | 调整值；长列表翻页 |
| Enter 或小键盘 5 | A | 确认／开关 |
| Tab 或小键盘 9 | 松开 RB | 下一分类 |
| Shift+Tab 或小键盘 7 | LB | 上一分类 |
| Backspace 或小键盘 0 | B | 删除搜索末字；空搜索时返回 |
| Ctrl+F（搜索页） | — | 打开中文输入框 |
| F1 / F10 | — | 让出宿主菜单输入 |
| — | Y | 长列表按首字母组跳转 |

| 动作快捷键 | 功能 |
|---|---|
| Ctrl+1 | 生成配置车辆，默认 `sanchez` |
| Ctrl+2 | 获取配置武器 |
| Ctrl+3 | 清除通缉 |
| Ctrl+4 | 切换永不通缉 |
| Ctrl+5 | 切换无敌 |
| Ctrl+6 | 生成同伴 |
| F11 | 生成道具 |
| F12 | 检查状态并写日志 |
| Shift+F12 | 检查视线目标 |

数字 1～6 指**主键盘**，不是小键盘。组合键修饰符必须准确匹配。动作快捷键可在 `[keys]` 改绑或设为 `off`；菜单保留键及 F1/F2/F3/F7/F8/F9/F10/`[`/`]` 不可用于动作绑定，增加 Ctrl 也不能绕过保留键检查。

**Larp 冲突说明：** F5 是强制步行模式（可能导致车辆 W/S 无效），F6 是鼠标捕获，F10 是设置。不要使用旧版 GHST 的 F5/F6 绑定。若同时使用 WorldSmith，可将其菜单设为 F2、提示动作设为 F3；这是建议配置，并非 GHST 自动修改。

搜索页会截获字母、数字等输入，包括 WASD；操作角色前先关闭菜单。动作快捷键不会自动屏蔽游戏或其他修改器对同一按键的响应。

## 中文／拼音搜索

进入车辆、武器或角色等带搜索栏的页面：

- 直接输入 `jingche` 或 `jc` 可匹配“警车”等名称。
- **Ctrl+F** 打开系统输入框，用中文输入法或粘贴输入文字；选词完成后再按 **Enter** 应用，**Esc** 取消。
- 输入框清空后 Enter 可清除过滤；菜单内 Backspace 按字符删除。
- 全拼、首字母使用字典默认读音，多音字尚未按上下文消歧；匹配取决于实际显示名称，不提供任意同义词搜索。

## 更新、卸载与排查

更新前退出游戏并备份旧 DLL/INI；覆盖 DLL，按需合并新配置。旧配置不会因更新 DLL 自动改键。
卸载时删除安装目录内的 GHST DLL；INI 和日志可选删除。无需修改存档。

- F4 无反应：确认加载目录、只有一份 GHST、未禁用模组，查看 `ghst-trainer.log` 与运行器日志。
- 菜单打开后 WASD 无效：搜索页会捕获字母，按 F4 关闭菜单后再试。
- 旧热键仍触发：检查实际加载 DLL 旁的 INI，修改后重启。
- 某个功能不可用：菜单仍保留上游未验证或待实现项目，不代表所有项目都可用。

## 编译与发布

Windows x64，安装 Rust stable 和 Visual Studio C++ Build Tools（MSVC、Windows SDK）：

```powershell
cargo +stable test --workspace --locked
cargo +stable build --release --locked --target x86_64-pc-windows-msvc -p ghst-trainer
```

产物是 `target\x86_64-pc-windows-msvc\release\ghst_trainer.dll`，安装名改为 `ghst-trainer.dll`。设置 `CARGO_TARGET_DIR` 时改用对应目录。

仓库 Actions 在 main 推送、PR 或手动触发时执行测试、Clippy、构建、打包。维护者推送新标签（例如 `v0.4.6-cn.1`）后，工作流发布 Release，附带 DLL、安装 ZIP、对应源码 ZIP 和 SHA-256。必须使用新标签，不移动上游已有标签。DLL 放 Releases，不提交到源码 Git 历史。

## 许可证和来源

原项目：[yrndeen/ghst-trainer](https://github.com/yrndeen/ghst-trainer)。保留原作者和所有贡献者版权声明。详见 [LICENSE](LICENSE)、[NOTICE.md](NOTICE.md)、[THIRD_PARTY.md](THIRD_PARTY.md)。拼音库使用 MIT 许可证，全文在 `LICENSE-pinyin.txt`。分发 DLL 时同时提供该版本对应的完整源码和构建文件。
