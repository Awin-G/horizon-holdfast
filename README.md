# Holdfast

> 仓库：<https://github.com/Awin-G/horizon-holdfast> · MIT
>
> Horizon 26.3 原生客户端模组 · `id = holdfast` · `0.2.1` · MIT
>
> Punchy 水准的第一人称手臂与手持物品动画：挥砍、挖掘、放置、进食、弓弩、盾、物品物理、3D 手持方块、检视与 F8 设置菜单。

![中文设置菜单](review/final/menu-zh_cn.png)

Holdfast 是 **Horizon** 的原生 Rust 模组（`side = "client"`，API 0.2）。动画数学改编自 **Hold My Items 5.1.1**（CC0）与 **Horizon-HoldMyItems**（MIT，© 2026 iuaititi / beyondbday69），详见 [`licenses/README.md`](licenses/README.md)。不是 Punchy 的移植，不包含 Punchy 的代码、动画数据或贴图；不隶属于 Mojang/Microsoft。

## 功能

- **第一人称手臂与物品动画**：攻击/挖掘/放置/使用时的挥动，行走/疾跑/潜行/跳跃/落地的惯性、装备与切换物品、副手与双手持握、盾与三叉戟姿态、弓拉弦与弩上弦/装填、进食分阶段咬痕、饮用、望远镜（交给原版遮罩）、持有填充地图（交给原版手部）、检视（默认按住 `C`）。
- **长矛**：待机与左键刺击使用 Holdfast 的 HMI 姿态；**右键蓄力**使用游戏原版第一人称长矛动画——举起后随蓄力加速旋转/摆动，伤害窗口结束后自动回到普通握姿（原版行为，蓄力期间双手交给原版，HMI 不叠加）。
- **物理/手感参数**：HMI 的摆动、弹簧、相机晃动（`camera_shake`）、切换物品音效（`switch_sounds`）、剑的交替挥砍方向（`sword_counter_attack`）、挥动时长（`swing_speed`，单位 tick）。
- **3D 手持方块**：方块物品会以方块模型拿在手上；火把、灯笼、青蛙卵等有单独的缩放/位置调整（`block_render_3d`）。可在菜单关闭退回平面贴图。
- **手部粒子**（`hand_particles`）：手持发光物品时有彩色柔光（火把/灯笼/铜灯笼/酿造台为暖橙，灵魂火把/灵魂灯笼为青蓝，红石火把为红，岩浆桶为橙）；挥动 `pink_petals` / `wildflowers` / `leaf_litter` 时迸出对应颜色花瓣/落叶与萤火粒子（带重力和透明度衰减）。Minecraft 26.3 移除了旧的 `orange_glow`/`pink_petals_*` 等粒子贴图，Holdfast 改用 26.3 的 `particle/glow`（染色）、`cherry_*`、`poplar_*`、`leaf_*`、`firefly` 贴图，并按 26.3 手持模型微调了灯笼光晕位置。**用户已验收通过。**
- **设置菜单**：`F8` 打开自绘面板（7 行，宽度最多 420 GUI 像素、随屏幕缩放自适应，行高按 GUI 高度收缩），即改即存；`Esc`/`F8`/`Done` 关闭；`Reset` 恢复默认。
- **配置持久化**：`<game dir>/config/holdfast.txt`（JSON）；启动时读取，缺失或损坏时回退默认值。
- **物品策略**（默认全部套用 + 豁免/白名单前缀）：默认对 `minecraft:` 与一般内容模组物品都启用 Holdfast；`skip_namespaces`、`skip_items` 列出要交回原版手部的模组前缀/物品（如已知无动作或自带动画的模组）；`only_namespaces` 非空时改为只对名单内物品启用。命中豁免时整对手部都交回原版（公共 hand hooks 无法一手 HMI 一手原版）。
- **完整本地化**：菜单、键位标签与分类支持 Minecraft 26.3 的全部 145 个可用语言（146 个语言文件除去 `deprecated`）：英语变体用英文，其余 135 个语言各有自己的翻译表，缺项回退 `en_us`。已人工校对/修正中文（简/繁/港/文言）与主要语言（en、de、fr、es、it、pt、ru、uk、pl、nl、tr、ja、ko、ar、hi、id、vi 等）；其余小语种与特殊/玩笑语言为机器辅助翻译，可能生硬，欢迎指出具体条目。运行时切换语言会即时生效。
- **键位**：`key.holdfast.inspect`（默认 `C`，按住检视）、`key.holdfast.menu`（默认 `F8`，打开设置），分类 `Holdfast`；都在“选项 → 控制 → 按键绑定”里，可改键、可搜索到 Holdfast。
- **点击触发规则**：与游戏一致——任何物品正在使用（举盾、拉弓、进食、上弩、望远镜等，`local_item_use` 有值）或攻击冷却未结束时，左键不会播出挥砍；右键放置方块（按住连发也算）会触发主手挥动。

## 已验证 / 未完成

**已实测验证**

- 自验（隔离副本 + 离屏客户端）：中文/德文/英文菜单与切换语言；按键绑定标签；举盾时点左键不挥剑；右键连续放泥土时方块逐次放置且手/3D 泥土挥动；F8 开关 Enabled 后回原版手部、恢复后正常；改速度、Reset、Done、Esc/F8 关屏；重启后从 `config/holdfast.txt` 读取（如 `enabled:false`、`swing_speed:14`）；**8 个 HMI 独立单元测试通过**。
- 用户实测：菜单各项（Enabled、挥动时长、3D 方块、镜头晃动、切换音效、交替挥剑、重置）均生效且可持久化；中文界面可读；左键不误挥、放方块挥动、中文菜单/按键名通过。
- 2026-12-20 P1/P2 自验（隔离世界 + 离屏客户端）：
  - 7 行中文菜单完整显示，新布局在 1280×720（GUI 464×261）下不溢出；点击“手部粒子”开关即时写盘并生效。
  - 火把/灵魂火把/灯笼可见对应颜色的星形柔光；关掉 `hand_particles` 后消失、重开恢复；`lava_bucket` 的橙色光晕可见。
  - `pink_petals`、`wildflowers`、`leaf_litter` 左键挥动时迸出粉色花瓣、橙/黄/红花瓣、落叶与白色萤火粒子。
  - `skip_namespaces: ["minecraft"]`：铁剑回原版手部，火把/灯笼仍走 Holdfast；`skip_items: ["minecraft:iron_sword"]` + `only_namespaces: ["minecraft"]`：铁剑回原版，火把/灯笼仍 HMI 并带光晕。
  - 旧配置里的 `dynamic_lights` / `enchanted_outlines` 被忽略；菜单任意保存一次后从文件移除，不影响其他设置。
  - 0.2.1 长矛蓄力自验：铁矛右键全程与“Enabled 关（纯原版）”逐帧对照一致（0.3s 举起 → 1–10s 旋转/摆动 → 约 12.05s 回到普通握姿且继续按住不变）；松手后回到 Holdfast 待机握姿，无闪回。截图 `review/final/spear-charge-*.png`。
  - P3 状态自验（隔离世界新搭平台，离屏截图）：行走/疾跑/潜行/跳跃/下落/游泳（入水、前进+冲刺）；脚手架攀爬（新增 `living_is_climbing` 接入，`climbing` 不再是常量 false）；左手模式（剑在左、盾在右镜像正确）；空手；旁观模式无手部；主手盾格挡（`using` 激活）。截图 `review/final/p3-*.png`。
  - 此前已验证：剑挥砍、镐连续挖掘、苹果进食、弓拉弦、弩上弦、`C` 检视、3D 泥土/火把、盾与副手火把同显、望远镜、三叉戟、喝牛奶、填充地图回原版。
- **用户验收**：手部粒子（发光 / 花叶迸发 / 开关）通过；P3 状态（行走/疾跑/潜行/跳跃下落/游泳/攀爬/左手模式/空手/旁观/主手盾/弓弩/三叉戟/矛/刷子/山羊角/进食饮用等）“所有的动作看起来都是合理的”通过；滑翔/乘船/骑乘不做专门姿态确认；动态光源驳回并移除。
- 已知行为（非 bug，不修）：创造模式投掷三叉戟后下一把立即回到手上，会打断投掷后摇；在创造无限物品下合理。
- 留档截图见 [`review/final/`](review/final/)（`menu-de_de.png`/`menu-en_us.png` 是 6 行旧菜单，最新为 `menu-7rows-zh_cn.png`；更早的原型 GIF 已清理）。验收清单见 [`docs/ACCEPTANCE.md`](docs/ACCEPTANCE.md)，路线图见 [`docs/PLAN.md`](docs/PLAN.md)，版本记录见 [`CHANGELOG.md`](CHANGELOG.md)。

**未实现 / 已知限制**

1. **动态光源与附魔描边：不做（已移除）**。动态光源（`dynamic_lights`）曾实现，用户判定超出本模组范围且易与光影/着色器冲突，已**移除且不再实现**；`enchanted_outlines` 同为未实现的额外视觉层，一并从配置/菜单/代码中移除。旧配置文件里的这两个键会被忽略，保存后清除。范围规则：不主动添加未明确要求的渲染层或全局视觉/光照效果。
2. **粒子混合限制**：公共 hand `draw.quad` 不提供逐顶点 alpha 与 additive 混合，所以发光粒子用 `unlit` 全亮 + 贴图自身 alpha（不是真正的加色发光）；粒子淡出按贴图/生命周期近似，最后 0.1 生命周期不做透明度渐隐。`particle/glow` 的 26.3 贴图是四角星形，光晕观感比 HMI 原版“柔光团”更硬一些。用户已接受该效果。
3. **`item_model.lua` 逐 quad 动画未移植**：鱼桶、船、部分特殊物品的精细 HMI 动画没有；这些物品走通用 `draw.item`。基础使用姿态/挥动仍由 HMI 数学驱动。**是否补做待用户明确要求**（避免再次超纲）。
4. **地图、望远镜与长矛蓄力有意回退原版**：持有填充地图、使用望远镜，或长矛正在右键蓄力时，`evaluate_both` 返回 `None`，手部由原版绘制，避免与地图/遮罩冲突，并让长矛得到原版的加速旋转与伤害结束回握姿；蓄力期间 HMI 粒子/手部风格不生效。长矛待机与左键刺击仍由 Holdfast 绘制。
5. **移动/游泳/攀爬/骑乘/滑翔等状态**：行走/疾跑/潜行/跳跃/下落/游泳/脚手架攀爬/左手模式/空手/旁观/主手盾/弓弩/三叉戟/矛/刷/山羊角/进食/饮用等**用户验收通过**；`climbing` 由 `living_is_climbing` 接入。**滑翔 / 乘船 / 骑乘不做专门姿态**（用户确认：不属 Holdfast 持物/手部范围）；这些情况只有通用速度/摆动或游戏自身处理。
6. **3D 方块细节**：普通方块用 `draw.block`，火把/灯笼/青蛙卵单独调了缩放；楼梯、台阶、箱子、门等没有单独调参，比例/朝向可能与手工调校的 HMI 有差别。
7. **声音与相机晃动**：离屏测试禁音，切换音效、镜头晃动强度未做音频/画面专项验收（用户实测开关生效）。
8. **物品策略限制**：豁免命中时整对手部回退原版（公共 hand hooks 无法逐手混合）；`only_namespaces` 非空时是严格白名单；模板/通配仅支持命名空间（`create`）与尾部 `*` 前缀（`minecraft:iron*`），不支持正则；`skip_namespaces` 对非 `minecraft` 命名空间的实测受当前 scratch 环境无其他物品模组限制，已由单元测试覆盖（`create`/`create2`、`minecraft:shield`、`tacz:gun*`、`farmersdelight*`）。
9. **非 mixin 实现**：`cargo horizon-mod build` 不走 mixin，全部用公共 hooks 近似；动画触发根据点击输入、`local_item_use`、`miss_time`、放置目标推断，极端情况（其他模组物品、特殊交互）可能仍误触发或漏触发，发现请报。
10. **翻译补丁**：新加的“手部粒子”一行只有中文与主要语言人工填了，其余语言回退英文；按用户意见不再为小语种投入，等 GitHub 社区反馈。参与翻译见下方“参与翻译”。
11. **多人服务器未测试**；模组为纯客户端，服务器无需安装。
12. 仅针对 `horizon-mod.toml` 钉住的 Horizon 26.3 构建（`7da7e25…`，mixin 兼容串 `4b21053b…`）编译；换版本需重新构建。

## 环境与构建

```bash
git clone git@github.com:Awin-G/horizon-holdfast.git mods/holdfast
```

- Horizon 26.3 检出（`Horizon/`），原生模组 API 0.2；
- 预置 SDK：`$HOME/.cache/horizon-sdk`（或 `HORIZON_PREBUILT_SDK`）；
- Rust 工具链：`1.99.1`（`RUSTUP_TOOLCHAIN` / `HORIZON_RUST_TOOLCHAIN`）；
- 无外部 crate 依赖。

```bash
cd /home/awinx/game/minecraft/mods/holdfast
./build.sh
# 产物：target/horizon-mod/holdfast.hmod
```

`build.sh` 会把源码、`horizon-mod.toml`、`assets/`、`data/`、`licenses/` 同步到 `Horizon/.local/holdfast-build/`（每次覆盖），再调用 `cargo horizon-mod build` 并把 `.hmod` 拷回 `target/horizon-mod/`。

## 运行

### 开发直跑（本机 scratch 世界）

```bash
cd /home/awinx/game/minecraft/Horizon/.local/holdfast-build
HORIZON_PREBUILT_SDK=$HOME/.cache/horizon-sdk RUSTUP_TOOLCHAIN=1.99.1 \
  cargo horizon-mod run -- \
  --resources /home/awinx/game/minecraft/Horizon/.local/horizon-client/26.3 \
  --game-dir "$HOME/.cache/tmp/hf-game" --home "$HOME/.cache/tmp/hf-home" \
  --quickPlaySingleplayer '新的世界' --width 1440 --height 900 \
  2>&1 | tee "$HOME/.cache/tmp/hf-win.log"
```

- 去掉 `--quickPlaySingleplayer '新的世界'` 可从标题画面选世界；`--game-dir` 决定存档、`options.txt` 与 `config/holdfast.txt` 位置。
- `build.sh` 会重建 staging；改了源码后先 `./build.sh`，再在 staging 里 `cargo horizon-mod run`（它会重新构建并启动）。
- 也可用 `Horizon/play.sh` 启动普通游戏目录并用 `--dev-mod` 指向 `.hmod`（或把 `.hmod` 放到对应配置的 `game/horizon-mods/` 并在启动器启用；Horizon Deck 的“本地开发构建”会扫描 `mods/holdfast/target/horizon-mod/holdfast.hmod` 并一键安装到当前配置）。

### 隔离测试（不碰正在玩的客户端/世界）

```bash
cp -a --reflink=auto ~/.cache/tmp/hf-game ~/.cache/tmp/hf-test-game
cp -a ~/.cache/tmp/hf-home/. ~/.cache/tmp/hf-test-home/
cd Horizon/.local/holdfast-build
HORIZON_PREBUILT_SDK=$HOME/.cache/horizon-sdk RUSTUP_TOOLCHAIN=1.99.1 \
HORIZON_NO_AUDIO=1 cargo horizon-mod run -- \
  --resources /home/awinx/game/minecraft/Horizon/.local/horizon-client/26.3 \
  --game-dir ~/.cache/tmp/hf-test-game --home ~/.cache/tmp/hf-test-home \
  --quickPlaySingleplayer '新的世界' --offscreen --control \
  --control-socket ~/.cache/tmp/hf-test.sock --width 1280 --height 720
# 另一终端：
C="Horizon/.local/install/horizon-ctl --socket $HOME/.cache/tmp/hf-test.sock --timeout 30"
$C wait-ready 60
$C key key.keyboard.f8 tap
$C screenshot ~/.cache/tmp/menu.png
$C quit
```

## 键位与设置菜单

| 操作 | 默认键 | 说明 |
|---|---|---|
| 检视手持物品 | `C`（按住） | `inspect` / `key.holdfast.inspect` |
| Holdfast 设置 | `F8`（按一下） | `menu` / `key.holdfast.menu` |
| 关闭设置菜单 | `Esc` / `F8` / `Done` | 菜单打开时，点击/按键由 Holdfast 处理 |

F8 面板各行：

| 行 | 配置字段 | 说明 |
|---|---|---|
| 启用 / Enabled | `enabled` | 总开关；关闭后原版手部/物品由游戏绘制，立刻生效 |
| 挥动时长 / Swing Duration | `swing_speed` | `-`/`+` 每次 ±1，范围 **4–24**（默认 10），单位 **tick**；**20 tick = 1 秒**，数值越小越快（4 ≈ 0.2 秒一次，10 = 0.5 秒，24 = 1.2 秒）。标题下提示“20 刻 = 1 秒；数值越小越快”。原先叫 `swing_speed` 实际是时长，这是 HMI 的历史命名 |
| 3D 手持方块 | `block_render_3d` | 方块类物品以 3D 方块模型拿在手上；关掉退回平面贴图 |
| 手部粒子 | `hand_particles` | 发光物品柔光 + 花/花瓣/落叶挥动迸发 |
| 镜头晃动 | `camera_shake` | HMI 相机晃动反馈 |
| 切换音效 | `switch_sounds` | 切换物品/装备的本地音效 |
| 交替挥剑 | `sword_counter_attack` | 连续攻击时交替左右挥砍方向 |
| 重置 / Reset | — | 恢复全部默认值并保存 |
| 完成 / Done | — | 关闭菜单（改动已即时保存） |

## 配置文件

路径：`<game dir>/config/holdfast.txt`（本机 scratch 测试目录为 `~/.cache/tmp/hf-game/config/holdfast.txt`）。JSON，菜单每次改动立即写盘；启动、进入世界时读取，缺失/非法时使用默认值并在日志打印（`holdfast: config/holdfast.txt ...`）。首次未改动前可能不存在，默认值生效。

```json
{
  "enabled": true,
  "x_offset": 0.000,
  "y_offset": 0.000,
  "z_offset": 0.000,
  "swing_speed": 10,
  "block_render_3d": true,
  "hand_particles": true,
  "camera_shake": true,
  "switch_sounds": true,
  "sword_counter_attack": true,
  "skip_namespaces": [],
  "skip_items": [],
  "only_namespaces": []
}
```

| 字段 | 默认 | 状态 | 说明 |
|---|---|---|---|
| `enabled` | `true` | 生效 | 总开关 |
| `x_offset` / `y_offset` / `z_offset` | `0.0` | HMI 兼容 | 手部基础位置偏移（范围 ±0.5）；仅文件可调，菜单未暴露 |
| `swing_speed` | `10` | 生效 | 挥动/使用动画时长（tick，4–24 截断）；也可写别名 `swing_duration` / `swingDuration` / `swingSpeed` |
| `block_render_3d` | `true` | 生效 | 3D 手持方块 |
| `hand_particles` | `true` | 生效（菜单） | 发光物品柔光 + 花/花瓣/落叶挥动迸发 |
| `camera_shake` | `true` | 生效 | 镜头晃动 |
| `switch_sounds` | `true` | 生效 | 切换音效 |
| `sword_counter_attack` | `true` | 生效 | 剑交替挥砍方向 |
| `skip_namespaces` | `[]` | 生效（文件） | 豁免的命名空间/前缀（如 `"create"`、`"tacz:gun*"`）；命中则回原版 |
| `skip_items` | `[]` | 生效（文件） | 精确/前缀豁免物品 id（如 `"minecraft:shield"`、`"tacz:gun*"`）；命中则回原版 |
| `only_namespaces` | `[]` | 生效（文件） | 非空时只对匹配项启用 Holdfast（严格白名单；空 = 全部） |

旧配置中缺少 `enabled` 时默认 `true`，缺少三个数组时默认为空；未知字段忽略（包括已移除的 `dynamic_lights` / `enchanted_outlines`，下次保存时清除）；字段名大小写/驼峰兼容（`swingSpeed`、`skipNamespaces` 等）。豁免规则：不含 `:` 的条目匹配命名空间（`create` → `create:*`），含 `:` 的匹配完整物品 id，尾部 `*` 匹配 id 前缀（`minecraft:iron*`）；三条列表都支持 `*`（匹配一切）。

## 开发与测试

```
mods/holdfast/
├── src/
│   ├── hmi.rs            # HMI 5.1.1 数学、姿态、物理、粒子、配置、单元测试（独立 std-only）
│   ├── state.rs          # 每帧输入采样、使用/挖掘状态、HMI 步进、点击触发、配置读写
│   ├── render.rs         # render_hand：手臂、物品、弓/弩/进食/饮用/3D 方块、显示变换
│   ├── classify.rs       # 物品分类（UseKind、方块、附魔、充能弩）
│   ├── menu.rs           # F8 自绘设置面板
│   ├── translations.rs   # 145 个语言的 UI/键位翻译表 + tr() 回退
│   ├── lib.rs            # Hooks、键位注册、client_setup 注册翻译
│   └── ...
├── review/               # 验证截图与历史录屏
├── licenses/             # MIT / CC0 / 第三方归属
├── horizon-mod.toml      # id、版本、side=client、钉住的 game/horizon 构建
├── build.sh              # staging + cargo horizon-mod build
└── README.md
```

- HMI 数学与配置/物品策略自带单元测试（不依赖游戏）：

  ```bash
  rustc --edition 2024 --test -D warnings src/hmi.rs -o /tmp/hmi_test && /tmp/hmi_test
  # 8 passed
  ```

- 行为验证方式：用上面的隔离副本 + `--offscreen --control`，`horizon-ctl` 的 `key`/`click-at`/`mouse`/`screenshot`/`state`/`options-set lang` 驱动并截图对照；截图留档在 `review/final/`。`horizon-ctl key` 的键名要用 `key.keyboard.f8` 形式，`click-at` 用 GUI 像素坐标（不是截图像素）。
- 修改翻译：`translations.rs` 的 `LOCALES` 是每个语言一张 `(key, text)` 表，英文源在 `EN`，`tr()` 在键缺失时回退。键为 `holdfast.menu.*`、`key.holdfast.inspect`、`key.holdfast.menu`、`category.holdfast`；通用按钮复用游戏自带的 `gui.done`、`controls.reset`、`options.on`、`options.off`。

## 参与翻译

翻译表在 `src/translations.rs`：`EN` 是英文源，`LOCALES` 每个语言一张 `(key, text)` 表；缺失的 key 自动回退英文。想修某个语言，直接改对应语言条目（键名见中文/英文表），保持 `%s`/数字等占位与原文一致，然后 `./build.sh` 自测即可。保留旧表是刻意的：小语种不追求逐条精准，等母语使用者提 PR。

## 许可与归属

- Holdfast 自身：MIT（[`LICENSE`](LICENSE) / [`licenses/Holdfast-MIT.txt`](licenses/Holdfast-MIT.txt)）。
- Hold My Items 5.1.1（Lua 动画数学）：CC0-1.0（[`licenses/Hold-My-Items-CC0-1.0.txt`](licenses/Hold-My-Items-CC0-1.0.txt)）。
- Horizon-HoldMyItems：MIT，© 2026 iuaititi；Horizon 原生适配 beyondbday69（[`licenses/Horizon-HoldMyItems-MIT.txt`](licenses/Horizon-HoldMyItems-MIT.txt)）。
- 不包含 Punchy、Hold My Items 6.x 的代码/资源，也不包含任何 Mojang 文件；详见 [`licenses/README.md`](licenses/README.md)。

## 版本

- **0.2.1**（2026-12-21）：长矛右键蓄力改用原版第一人称动画（加速旋转、伤害窗口结束回普通握姿）；其余同 0.2.0。
- **0.2.0**（2026-12-20）：手部粒子（已验收）、物品策略（默认全启用 + `skip_namespaces`/`skip_items` 豁免 + `only_namespaces` 严格白名单）、7 行自适应菜单、P3 状态验收通过、`climbing` 接入、编译警告清理、初始 Git 仓库与发布文档；动态光源经用户驳回后已移除且不再实现。详见 [`CHANGELOG.md`](CHANGELOG.md)。
- **0.1.0**（2026-12-20）：首个可用版本；中文/多语言菜单、设置持久化、左键误触发修复、放置方块挥动、全语言键位与界面。
