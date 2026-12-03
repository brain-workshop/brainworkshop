# Brain Workshop (Rust Edition) 🧠⚡

[![License: GPL-2.0-or-later](https://img.shields.io/badge/License-GPL%202.0%2B-blue.svg)](LICENSE.md)
[![Rust](https://img.shields.io/badge/Rust-1.75%2B-orange.svg)](https://www.rust-lang.org/)
[![Version](https://img.shields.io/badge/Version-1.0.0-brightgreen.svg)](Cargo.toml)

**Brain Workshop (Rust Edition)** 是经典工作记忆训练软件 **Brain Workshop** 的现代化原生 Rust 重构与认知科学研究升级版。

在完整保留原版 Dual / Triple / Quad N-Back（源于 Jaeggi 等人 2008 年 *PNAS* 奠基研究）及全部历史数据兼容性的基础上，v1.0.0 融入了工作记忆训练与心理测量学的最新研究成果——引入 **信号检测论（$d'$ / $c$）与反应时记录**、**智能多维自适应引擎（位置/声音独立调阶 × 动态出题速度 × 智能干扰项 × 瓶颈突破）**、**双任务切换（对角变换）**、**联合记忆（位置与声音绑定）**、**随机间隔微调** 与 **防疲劳休息提醒**。

---

## 🔬 认知训练升级特性 (Cognitive Research Upgrades)

基于双盲随机对照试验、元分析（Meta-analysis）与自适应心理测量建模，本项目针对传统 N-Back 范式的核心瓶颈进行了系统升级：

1. **信号检测论评分（SDT $d'$ / $c$）+ 毫秒级反应时（RT）+ 独立诱饵误报追踪**
   - 采用 Hautus（1995）对数线性校正（Loglinear Correction）计算辨别力指标 **$d'$（Discriminability / Sensitivity）** 与反应标准 **$c$（Response Criterion，用于区分保守漏按或冲动盲按倾向）**，彻底消除传统纯百分比评分无法区分“真实记忆提升”与“猜题/按键偏向”的盲区（参考 Mangan, *JOSS* 2026, *WAND*）。
   - 记录单试次（Trial）毫秒级反应时（RT），并将 **诱饵虚报/误报率（Lure False Alarm Rate, Lure FA%）** 与普通误报剥离统计；同时保留原版 `Standard` 与 `Jaeggi` 计分公式一键切换。
   - 趋势页新增 **「详细指标 (Metrics)」** 视图，实时绘制 $d'$ / $c$ 与 RT / Lure FA% 曲线；局末自动输出可解释的 **认知表现诊断提示**。

2. **多维连续自适应引擎（Multi-Axis Adaptive Engine）**
   - 告别单一整数 $N$ 阶梯跨度过大、易卡瓶颈的局限（参考 Marticorena et al., *arXiv:2510.00375* 2025/2026；Lintas et al., *Brain Sciences* 2025；Mangan, *JOSS* 2026）：
     - **多通道解耦调阶（Decoupled Modalities）**：视觉位置、听觉声音、颜色、图形通道可独立升降 $N$（如 `位3 · 音2`），避免单一弱通道拖累强通道。
     - **动态节奏调节（Adaptive ISI）**：内置 **平台期检测（Plateau Detection）**，连续停滞时先平滑压缩单步刺激间隔（ISI, Inter-Stimulus Interval）打破瓶颈，晋升 $N$ 阶或降压时自动放宽缓冲。
     - **智能干扰项调节（Adaptive Lures）**：实时监测时间近邻诱饵（Temporal Lures，即匹配 $N-1$ / $N+1$ / $2N$ 步的干扰刺激）及冲突诱饵误报率；抗前摄干扰（Proactive Interference）未达标前定向提高诱饵密度，将训练稳定锁定在 ~85% 最佳挑战区（Optimal Challenge Zone / Sweet Spot）。

3. **新增前沿执行控制与特征绑定范式**
   - **双任务切换（Executive Dual）**（参考 Cao et al., *Psychonomic Bulletin & Review* 2026）：在直接匹配与「`⇄ 对角`（180° 中心对称）」规则间动态切换，并注入“相同位置”的规则冲突诱饵（Rule-Conflict Lures），同步强化执行功能的三大核心成分——**工作记忆刷新（Updating）、规则转换（Shifting）与抑制控制（Inhibition）**。
   - **联合记忆（Binding Dual，跨模态特征绑定）**：每步同时呈现位置与声音，仅当**位置与声音同时与 $N$ 步前一致**时触发绑定响应（默认 `A` / 鼠标左键），并高比例注入单通道“重组诱饵”（Recombination Lures，即位置与声音仅有一项匹配的“半匹配”干扰项），专注训练情景缓冲区的跨感官特征绑定与前摄干扰抑制。

4. **防策略作弊（Anti-Chunking）与间隔训练疲劳保护**
   - **防组块随机间隔抖动（Anti-Chunking ISI Jitter）**：参考 Ritakallio, Fellman, & Laine (*Scientific Reports*, 2024)，支持每步 $\pm 0.35\text{s}$ 随机间隔扰动，打断固定节律默念复述（Subvocal Rehearsal）与时间组块（Chunking）刷分策略。
   - **认知疲劳检测与分散间隔训练提醒**：实时比对当日早期与近期场次的 $d'$ 下滑与 RT 变慢，在进入疲劳区或达到当日高效训练剂量时提示休息，倡导分散间隔训练（Distributed Practice，参考 Berger et al., *JPE* 2025）。

---

## 🌟 工程架构与现代体验 (Architecture & UX)

1. **纯粹、轻量依赖的原生 Rust 架构**：彻底告别 Python 运行时、Pyglet 与 AVBin 依赖，原生可执行程序开箱即用（内置默认语音与字体资源）。
2. **现代 Fluent 界面**：支持深色 / 浅色 / 跟随系统三态主题并同步原生标题栏、可折叠导航栏（`Ctrl+B`）、流畅缓动过渡与高分屏矢量趋势图，同时对 3×3 宫格闪烁保持精确计时（无多余视觉装饰干扰，契合 Scharinger et al., 2023–2025 视觉负荷研究）。
3. **低延迟零拷贝音频引擎（`rodio`）**：基于 `Arc<[u8]>` 共享音频缓冲，支持热插拔与无声卡静默优雅降级，内含 6 套内置/可扩展 WAV 音效包。
4. **双轨向后兼容数据持久化与备份**：
   - 严格保持 27 列原版 `stats.txt` / `<username>-stats.txt` CSV 格式完全兼容；
   - 新增伴生科研遥测日志 `metrics.jsonl` / `<username>-metrics.jsonl`，无损记录 $d'$、$c$、RT、诱饵误报率与分通道 $N$；
   - 强类型 JSON 用户档案（`#[serde(default)]` 兼容迁移），并支持设置页**配置导出/导入/重置默认**以及档案页**完整用户数据备份与迁移**。
5. **开箱即用中英双语切换**：全界面、训练表现诊断提示与帮助文档均支持简体中文 / English 即时切换。

---

## 🎮 默认键位与操作指南 (Controls)

| 按键 | 功能 | 说明 |
| :--- | :--- | :--- |
| **`Space`** | 开始 / 暂停 / 下一场 | 启动训练会话、暂停/恢复，或结算后直接开始下一场 |
| **`A` / `F` / `J` / `L`** | **四维匹配** | 位置（或跨模态绑定） / 颜色 / 图形 / 声音匹配时按下（可在设置中自定义） |
| **鼠标左键 / 右键** | 宫格盲按（1~2 维模式） | 在 3×3 宫格内左键触发第 1 维度、右键触发第 2 维度匹配 |
| **`Ctrl + B`** | 展开 / 收起导航栏 | 切换左侧 Fluent 导航抽屉 |
| **`F8`** | 专注模式 (Focus Mode) | 训练中隐藏左侧导航栏与周边文字，仅保留 3×3 宫格 |
| **`M` / `F1` / `F2`** | 手动模式与调阶 | 锁定手动阶数并微调 $N$（不改动自动进度），可与可变 N-Back 叠加 |
| **`G` / `C` / `U` / `H`** | 页面切换 | 切换 趋势 / 设置 / 档案 / 帮助 页面 |
| **`Esc`** | 返回 / 取消 | 训练中取消本局，或在子菜单返回训练页 |

---

## 🏗️ 快速开始与构建 (Build & Run)

确保已安装稳定版 [Rust 工具链](https://rustup.rs/)（1.75+）。

```bash
# 1. 克隆代码仓库
git clone https://github.com/your-username/brainworkshop-rust.git
cd brainworkshop-rust

# 2. 运行全部单元测试（含 SDT、执行规则切换、跨模态绑定与多维自适应测试）
cargo test

# 3. 本地开发运行
cargo run

# 4. 编译高性能发布版
cargo build --release
```

编译产物位于 `target/release/brainworkshop.exe`（或 Linux/macOS 下的 `target/release/brainworkshop`）。

---

## 📚 科学参考文献 (Scientific References & Scope)

依据截至 2026 年的预注册双盲随机对照试验（RCT）与元分析共识，工作记忆训练的核心收益在于**强化工作记忆刷新、前摄干扰抑制、跨模态绑定与执行控制效率**，而非承诺通用智商（IQ）的奇迹式增长；本软件亦不作为医疗诊断或治疗器械使用。

- **Jaeggi, S. M., Buschkuehl, M., Jonides, J., & Perrig, W. J. (2008).** *Improving fluid intelligence with training on working memory.* Proceedings of the National Academy of Sciences (PNAS), 105(19), 6829–6833.
- **Cao, D.-Y., et al. (2026).** *Broad and sustained transfer effects of executive n-back working memory training.* Psychonomic Bulletin & Review.
- **Marticorena, D. C. P., et al. (2025/2026).** *Multidimensional Bayesian Active Machine Learning of Working Memory Task Performance.* arXiv:2510.00375.
- **Mangan, B. E. (2026).** *WAND (Working-memory Adaptive-fatigue with N-back Difficulty): A Modular Software Suite for Cognitive Fatigue Research.* Journal of Open Source Software (JOSS), 11(121), 8667. DOI: `10.21105/joss.08667`.
- **Lintas, A., Bader, M., & Villa, A. E. P. (2025).** *Boosting Working Memory in ADHD: Adaptive Dual N-Back Training Enhances WAIS-IV Performance, but Yields Mixed Corsi Outcomes.* Brain Sciences, 15(9), 998. DOI: `10.3390/brainsci15090998`.
- **Zhong, L.-A., et al. (2025).** *Near and far transfer effects of working memory training: A preregistered, double-blind, randomized-controlled study.* Acta Psychologica.
- **Berger, E. M., Fehr, E., Hermes, H., Schunk, D., & Winkel, K. (2025).** *The Impact of Working Memory Training on Children's Cognitive and Noncognitive Skills.* Journal of Political Economy, 133(2).
- **Ritakallio, L., Fellman, D., Salmi, J., Jylkkä, J., & Laine, M. (2024).** *Self-reported strategy use in working memory tasks.* Scientific Reports.
- **Scharinger, C., et al. (2023–2025).** *Emotional design and gamification effects on working memory load in n-back tasks (EEG & eye-tracking studies).*

---

## 📜 致谢与项目谱系 (Acknowledgments & Lineage)

- **原始版本发明者与作者**：**Paul Hoskinson** (`plhosk@gmail.com`) 与 **Jonathan Toomim** (`jtoomim@jtoomim.org`) — 2008–2011 年打造了最初的 Brain Workshop。
- **Python 3 / Version 5 分支维护者**：**Samantha McVey** (`samantham@posteo.net`) 及社区贡献者（`ziarnakodu`、`Gabriele Congiu` 等）。

---

## 📄 开源许可证 (License)

本项目遵循 **GNU General Public License v2.0 or later (`GPL-2.0-or-later`)** 协议开源。完整协议条款、修改说明（符合 GPLv2 第 2a 条）与非医疗声明参见 [LICENSE.md](LICENSE.md)。
