## 这就是 Gitu！—— 运行在 Emacs *之外* 的 Git porcelain
[![CI](https://github.com/altsem/gitu/actions/workflows/ci.yml/badge.svg)](https://github.com/altsem/gitu/actions/workflows/ci.yml)
[![codecov](https://codecov.io/gh/altsem/gitu/graph/badge.svg?token=5YWPU7GWFW)](https://codecov.io/gh/altsem/gitu)

[English](README.md) | 简体中文

一个 Git 的终端用户界面（TUI），灵感来自 Magit。

<img style="width: 720px" src="vhs/rec.gif"/>

### 功能
Gitu 的目标是逐步实现 Magit 的众多核心功能。
用过 Magit 的用户应该会感到熟悉。\
以下是目前已经支持的功能列表：
- **暂存/取消暂存** _（文件、块、行）_
- **查看** _（查看提交 / 在指定行打开 EDITOR）_
- **分支** _（checkout、checkout new）_
- **提交** _（commit、amend、fixup）_
- **拉取（Fetch）**
- **日志** _（当前、其他）_
- **拉取 / 推送** _与已配置的 upstream/pushDefault 之间_
- **变基（Rebase）** _（elsewhere、abort、continue、autosquash、interactive）_
- **重置（Reset）** _（soft、mixed、hard）_
- **还原（Revert）** _（commit）_
- **贮藏（Stash）** _（save、pop、apply、drop）_

### 快捷键
按键绑定在尽量模仿 Magit 的同时保持 Vim 风格。
按 `h` 键可以显示帮助菜单，也可以通过配置 `general.always_show_help.enabled = true` 来开启。

<img style="width: 720px" src="vhs/help.png"/>

### 配置
环境变量 `VISUAL`、`EDITOR`、`GIT_EDITOR`（按此顺序检查）决定 Gitu 会打开哪个编辑器。也就是说，例如提交信息会由 Git 在 `GIT_EDITOR` 中打开；但如果用户想用另一个编辑器来编辑实际文件，可以相应地设置 `VISUAL` 或 `EDITOR`。

配置还会从以下位置加载：
- Linux：  `~/.config/gitu/config.toml`
- macOS：  `~/.config/gitu/config.toml`
- Windows：`%USERPROFILE%\AppData\Roaming\gitu\config.toml`

具体内容请参考[默认配置](src/default_config.toml)。

### 安装 Gitu
请按照安装说明操作：[安装 Gitu](docs/installing.zh-CN.md)\
或者通过你的包管理器安装：

[![打包状态](https://repology.org/badge/vertical-allrepos/gitu.svg)](https://repology.org/project/gitu/versions)

Shell 补全可以用 `gitu completion <shell>` 生成，参见 [Shell 补全](docs/installing.zh-CN.md#shell-补全)。

### 贡献
在处理 issue/PR 这件事上，我的一部分想法是：有些可以早点关闭，以尊重贡献者的付出；但另一方面，代码的编写、测试和审查也都是我在业余时间自己做的。所以它必须对我保持有趣，而不能变成一件苦差事。Gitu 还有一些粗糙之处和缺失的功能，它永远不会成为一个完整的 Magit 克隆。虽然我并不反对提交 pull request，但我还是想把期望说清楚。
你随时都可以自由地 fork 和扩展这个项目，按你的想法尽情去做。
