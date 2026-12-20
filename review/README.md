# review / 验证留档

- `final/`：2026-12-20 最新构建的离屏隔离实测截图（1280×720 离屏，窗口截图 1408×792）。
  - `menu-zh_cn.png` / `menu-de_de.png` / `menu-en_us.png`：F8 设置面板在中文、德文、英文下的显示（运行时切换语言后即时生效）。
  - `keybinds-en_us.png`：控制 → 按键绑定里搜索 Holdfast，键位标签与分类已本地化。
  - `shield-blocking-left-click.png`：副手盾举盾（`using` 激活）时连续三次点左键，主手剑保持举盾姿态、没有挥砍（修复前会误播）。
  - `block-placement-swing.png`：对着地面按住右键放泥土的连续帧，方块逐次放置，主手/3D 泥土随每次放置挥动。
  - `map-fallback-vanilla.png`：手持填充地图时由原版手部绘制（HMI 主动让位），无重叠/错位。
  - `milk-drink.png`：按住右键喝牛奶的 HMI 饮用姿态（画面右侧的牛/铁块是站在附近的场景实体）。
- P1/P2 新增（同一构建，隔离离屏）：
  - `menu-7rows-zh_cn.png`：最新 7 行自适应中文菜单（含 手部粒子；动态光源已按用户驳回移除）。`menu-zh_cn.png` / `menu-de_de.png` / `menu-en_us.png` 为更早版本留档。
  - `glow-torch-on.png` / `glow-torch.png` / `glow-torch-off.png`：火把光晕开/关。
  - `glow-lantern.png` / `glow-soul-torch.png` / `glow-lava-bucket.png`：灯笼（光晕已上移到灯顶上方）、灵魂火把（青蓝）、岩浆桶（橙）。
  - `petals-pink.png` / `petals-wildflowers.png` / `leaves-leaf-litter.png`：`pink_petals` / `wildflowers` / `leaf_litter` 挥动迸发（26.3 的 `cherry_*` / `poplar_*` / `leaf_*` + `firefly`）。
  - `policy-skip-namespaces-minecraft.png`：左 HMI 剑 vs 右 `skip_namespaces: ["minecraft"]` 原版剑；`policy-skip-item-sword.png`：`skip_items` 命中剑回原版；`policy-only-namespaces-minecraft-lantern.png`：`only_namespaces` + 灯笼仍 HMI。
  - 动态光源相关截图已随功能移除删除（用户驳回，不再实现）。
  - P3 状态自验（大平台 + 3×3 脚手架塔 + 9×9 水池）：`p3-arena-day.png`、`p3-walk.png`、`p3-sneak.png`、`p3-fall.png`、`p3-swim.png`、`p3-climbing.png`、`p3-left-hand-mode.png`、`p3-empty-hand.png`、`p3-spectator.png`、`p3-shield-main-hand.png`。
- 0.2.1 长矛蓄力对照（铁矛，按住右键 0→13s，每行 4 帧）：`spear-charge-vanilla.png`（Enabled 关，纯原版）、`spear-charge-holdfast-before.png`（0.2.0 旧版：只举起不回落）、`spear-charge-holdfast-0.2.1.png`（新版：与原件一致，约 12s 回普通握姿；末行含松手后）。
- 根目录更早的原型 GIF/PNG（`sword-swing.gif` 等）已清理，避免与当前 0.2.0 行为混淆；最终行为以 `final/` 与 README 的“已验证”说明为准。
