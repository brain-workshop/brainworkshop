# WinUI 3 Fluent Design 2 桌面端 UI 设计规范

> 本规范对应 **Brain Workshop (Rust Edition)** 的 **Windows 11 Fluent Design 2 / WinUI 3** 界面实现，严格遵循微软官方 WinUI 3 的分层表面（Mica Base → Layer → Card → Control Elevation）、原生字体栈（Segoe UI + Microsoft YaHei UI）、标准圆角与控件体系。

---

## 1. 核心设计原则 (Design Philosophy)

1. **Mica + 圆角内容层架构（Mica Base + Rounded Layer Pane）**：外层 `NavigationView` 导航壳使用 Mica 基底色（Dark `#202020` / Light `#F3F3F3`），右侧主内容区作为独立 Layer 表面（Dark `#272727` / Light `#F9F9F9`），顶部留出 `6px` Mica 边距，左上角呈现 WinUI 3 标志性的 **`8px` 圆角**与 `1px` 细边描边。
2. **原生 Windows 11 字体栈（Native WinUI 3 Typography）**：Windows 平台优先加载原生 `Segoe UI` / `Segoe UI Semibold`（拉丁字母与数字）+ `Microsoft YaHei UI` / `Microsoft YaHei UI Bold`（`msyh.ttc` / `msyhbd.ttc` face index 1，经缩放与基线校准），避免 `.otf` 字体在 `egui`/`ab_glyph` 下出现的行高过大、基线漂移与非原生观感；内置思源黑体仅作为跨平台与缺字兜底。
3. **方向性控件微浮雕（Control Elevation Bevels）**：标准按钮、下拉框与滑块均采用 `4px` (`ControlCornerRadius`) 圆角与方向性微高光/底边阴影（Dark 顶部微高光 `#4A4A4A`，Light 底部微投影 `#CCCCCC`），按下态自然压平。
4. **Windows 11 Settings 堆叠卡片（Stacked SettingsCards）**：设置页不再将所有选项塞进巨型单卡配分割线，而是采用「外部 `14px Semibold` 分组标题 + 独立 `SettingsCard`（`6px` 圆角、`3px` 垂直间距、左侧 `18px` Fluent 线性图标、右侧对齐控件）」。

---

## 2. 色彩系统 (Color Tokens)

支持 **深色（Dark）**、**浅色（Light）** 与 **跟随系统（System）** 三态切换，并在切换时同步系统原生窗口标题栏主题。

| Token 名称 | WinUI 3 对应资源 | Dark 模式 | Light 模式 |
| :--- | :--- | :--- | :--- |
| `shell_bg` | `SolidBackgroundFillColorBase` (Mica) | `#202020` | `#F3F3F3` |
| `background` | `LayerFillColorDefault` | `#272727` | `#F9F9F9` |
| `layer_border` | `CardStrokeColorDefault` (Layer edge) | `#333333` | `#E6E6E6` |
| `card_bg` | `CardBackgroundFillColorDefault` | `#2F2F2F` | `#FFFFFF` |
| `card_secondary` | `CardBackgroundFillColorSecondary` | `#292929` | `#F6F6F6` |
| `card_elevated` | `ControlFillColorDefault` | `#373737` | `#FDFDFD` |
| `control_hover` | `ControlFillColorSecondary` | `#3F3F3F` | `#F6F6F6` |
| `control_pressed` | `ControlFillColorTertiary` | `#313131` | `#EFEFEF` |
| `control_border_top` | Top elevation highlight (Dark) | `#4A4A4A` | `#E5E5E5` |
| `control_border_bottom` | Bottom elevation shadow (Light) | `#383838` | `#CCCCCC` |
| `recessed_track` | `ControlAltFillColorSecondary` | `#222222` | `#EDEDED` |
| `border` | `CardStrokeColorDefault` | `#3A3A3A` | `#E5E5E5` |
| `border_subtle` | `DividerStrokeColorDefault` | `#343434` | `#ECECEC` |
| `text_primary` | `TextFillColorPrimary` | `#FFFFFF` | `#1A1A1A` |
| `text_secondary` | `TextFillColorSecondary` | `#CECECE` | `#5D5D5D` |
| `text_muted` | `TextFillColorTertiary` | `#9A9A9A` | `#767676` |
| `accent_primary` | `AccentFillColorDefault` | `#60CDFF` | `#005FB8` |
| `accent_hover` | `AccentFillColorSecondary` | `#57BEED` | `#196EBF` |
| `accent_pressed` | `AccentFillColorTertiary` | `#4DAAD6` | `#327EC5` |
| `accent_text` | `AccentTextFillColorPrimary` | `#99EBFF` | `#003E92` |
| `accent_on_fill` | `TextOnAccentFillColorPrimary` | `#000000` | `#FFFFFF` |
| `accent_success` | `SystemFillColorSuccess` | `#6CCB5F` | `#0F7B0F` |
| `accent_warning` | `SystemFillColorCaution` | `#F5B942` | `#9D5D00` |
| `accent_danger` | `SystemFillColorCritical` (Text) | `#FF99A4` | `#C42B1C` |
| `danger_fill` | `SystemFillColorCritical` (Solid) | `#C42B1C` | `#C42B1C` |
| `overlay_scrim` | `SmokeFillColorDefault` | `rgba(0,0,0,0.58)` | `rgba(0,0,0,0.30)` |

---

## 3. 字体与排版阶梯 (Typography)

### 3.1 原生 WinUI 3 字体栈
- **Regular (`Proportional`)**：`Segoe UI` (`segoeui.ttf`) → `Microsoft YaHei UI` (`msyh.ttc`, face 1, `scale: 0.96`) → `Segoe UI Symbol` (`seguisym.ttf`) → 内置思源黑体 Regular 兜底。
- **Semibold (`medium` 族)**：`Segoe UI Semibold` (`seguisb.ttf`) → `Microsoft YaHei UI Bold` (`msyhbd.ttc`, face 1, `scale: 0.96`) → `Segoe UI Symbol` → 内置思源黑体 Medium 兜底。
- **Monospace**：`Cascadia Mono` / `Cascadia Code` / `Consolas`（macOS `Menlo`、Linux `DejaVu Sans Mono`）→ 回退至常规 UI 字体栈。

### 3.2 WinUI 3 Type Ramp

| 语义角色 | 字号 | 字重 | 颜色 Token | 适用场景 |
| :--- | :--- | :--- | :--- | :--- |
| `Title` | `28px` | Semibold | `text_primary` | 页面主标题 |
| `Subtitle` | `20px` | Semibold | `text_primary` | 弹窗标题、品牌主标题 |
| `BodyStrong` / Section | `14px` | Semibold | `text_primary` | 设置分组标题、激活导航项、主按钮 |
| `Body` (Primary) | `14px` | Regular | `text_primary` | `SettingsCard` 主标题、列表项、次按钮 |
| `Body` (Secondary) | `14px` | Regular | `text_secondary` | 正文段落、说明文字 |
| `Caption` | `12px` | Regular | `text_secondary` / `text_muted` | 设置项副描述、辅助标注、版本号 |
| `KPI Value` | `26px` | Semibold | 语义强调色 | 趋势页指标大数字 |

---

## 4. 圆角与核心控件规范 (Radii & Controls)

- **圆角体系**：控件统一 `4px` (`ControlCornerRadius`)，堆叠设置卡 `6px`，大卡片 / Flyout 浮层 / `ContentDialog` / 主内容区左上角 `8px` (`OverlayCornerRadius`)，3×3 训练舞台 `12px`。
- **NavigationView**：展开宽 `240px`，收起宽 `48px`（官方 `CompactPaneLength`），顶部使用标准三横线汉堡菜单图标（中心锁定 `x = 24px` 零抖动），选中项左侧绘制平滑滑动的 `3 × 16 px` 强调色胶囊指示条。
- **SelectorBar / Pivot**：无多余矩形底框，仅悬停微亮，下方 `3px` 强调色横条平滑滑动。
- **SegmentedControl**：凹槽底轨（`recessed_track`）+ 平滑滑动浮起选块（底部带 `2px` 强调色微条）。
- **WinUI 3 Slider**：`4px` 圆角细轨 + 强调色已选段 + 双层同心圆滑块（悬停内点放大、拖动内点收紧）+ 右侧对齐等宽数值读数。
- **WinUI 3 ToggleSwitch**：左侧 `开`/`关` 标签 + 右侧对齐 `40 × 20 px` 胶囊轨道，按下时拇指轻微拉长。
- **WinUI 3 ComboBox**：`30px` 高度微浮雕触发框 + 矢量 `ChevronDown` + 带投影的 `8px` 圆角 Flyout 菜单（选中项采用左侧 `3 × 16 px` 强调色竖条，而非刺眼全行实心填色）。
- **WinUI 3 TextBox**：`4px` 圆角输入框，静息态 `1px` 底边线，聚焦态底边高亮为 `2px` 强调色横条。
- **WinUI 3 ContentDialog**：带柔和阴影的双分区模态弹窗（上部 `24px` 内边距内容区 + `1px` 分隔线 + 下部 `shell_bg` 等宽按钮操作栏）。
