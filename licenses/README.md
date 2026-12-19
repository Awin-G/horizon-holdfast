# 许可与归属

Holdfast 自身以 **MIT** 许可发布（见 `Holdfast-MIT.txt`，根目录 `LICENSE` 为同一份）。

Holdfast 的动画数学与部分实现思路改编自以下作品：

| 作品 | 作者 / 版权 | 许可 | 在 Holdfast 中的使用 |
|---|---|---|---|
| **Hold My Items 5.1.1**（原版 Lua 动画脚本：`item_pose.lua` 等） | Hold My Items 原作者 | **CC0-1.0**（见 `Hold-My-Items-CC0-1.0.txt`） | 第一人称手部/物品动画数学、姿态与物理公式；`src/hmi.rs` 是其数学的独立重实现 |
| **Horizon-HoldMyItems**（Horizon 原生 Rust 移植） | Copyright (c) 2026 iuaititi；Horizon 原生适配 beyondbday69 | **MIT**（见 `Horizon-HoldMyItems-MIT.txt`） | 快速腾挪动画引擎结构、设置/检视/粒子/相机抖动的行为参考与部分移植；`src/hmi.rs` 顶部有来源说明 |

说明：

- Holdfast 没有包含、反编译或重分发 **Hold My Items 6.x** 的代码或资源；6.x 的 jar 仅用于了解行为/设置项，本项目只采纳 CC0 的 5.1.1 数学与 MIT 的 Horizon 移植。
- **Punchy!** 仅作为功能水准与交互设计（第一人称手感、检视、设置菜单、物品物理等）的参照；Holdfast 不包含 Punchy 的代码、动画数据或贴图，也不隶属于 Punchy 作者。
- 贴图、模型、音效与语言文本由游戏本体在运行时提供，Holdfast 不打包任何 Mojang 文件；`assets/`、`data/` 为空。
- 翻译表是本项目自己的 UI 文案翻译；常见词参考了游戏内既有译法（例如 Enabled/ON/OFF/Done/Reset 复用游戏自身的翻译键或词义），不复制游戏语言文件。
- Minecraft 是 Mojang Studios / Microsoft 的商标；Horizon、Holdfast 均与 Mojang/Microsoft 无关联。
