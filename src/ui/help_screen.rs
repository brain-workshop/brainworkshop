use eframe::egui::{Frame, Margin, Pos2, RichText, Rounding, ScrollArea, Stroke, Ui};

use crate::i18n::Language;
use crate::storage::KeyBindings;
use super::theme::AppTheme;

pub fn render_help_screen(
    ui: &mut Ui,
    theme: &AppTheme,
    lang: Language,
    bindings: &KeyBindings,
    left_clearance: f32,
) {
    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_space(18.0_f32);

            let avail_w = ui.available_width();
            let side_pad = left_clearance.max(24.0_f32);
            let page_w = 800.0_f32.min(avail_w - side_pad * 2.0).max(400.0_f32);
            let pad_w = ((avail_w - page_w) * 0.5).max(side_pad);

            ui.horizontal(|ui| {
                ui.add_space(pad_w);
                ui.vertical(|ui| {
                    ui.set_width(page_w);

                    let (title, subtitle) = match lang {
                        Language::Chinese => (
                            "使用帮助与训练指南",
                            "训练模式说明与阶段推荐设置，及快捷键速查",
                        ),
                        Language::English => (
                            "Help & Training Guide",
                            "Training modes, stage-based recommendations, and shortcuts",
                        ),
                    };
                    ui.label(theme.title_text(title));
                    ui.add_space(2.0_f32);
                    ui.label(theme.caption_text(subtitle));
                    ui.add_space(16.0_f32);

                    // --- Card 1: Training Modes Guide & Stage Recommendations ---
                    theme.section_card(ui, page_w, |ui| {
                        ui.label(theme.subtitle_text(if lang == Language::Chinese {
                            "训练模式说明"
                        } else {
                            "Training Modes Guide"
                        }));
                        ui.add_space(10.0_f32);

                        let mode_items = if lang == Language::Chinese {
                            [
                                (
                                    "1. 双重 Dual（位置 + 声音）",
                                    "特点与作用：最经典的 N-Back 核心范式，视觉位置与听觉语音两个通道独立呈现、各自回溯 N 步并分别按键作答。能扎实拓展视觉空间工作记忆与语音回路容量，同步锻炼双通道并行注意分配能力，是最适合长期打底和稳定提升的主力模式。",
                                ),
                                (
                                    "2. 双任务切换（对角变换）",
                                    "特点与作用：在双重 Dual 的基础上加入动态规则切换——常规步按“原位相同”判断，但当宫格呈现橙黄色「⇄ 对角」提示时，需改为判断当前亮格是否与 N 步前呈 180° 对角（声音仍直接匹配）。能强力训练规则切换速度、认知灵活性与抑制直觉误按的抗干扰执行控制。",
                                ),
                                (
                                    "3. 联合记忆（位置 + 声音绑定）",
                                    "特点与作用：每步同时呈现位置与声音，但大脑必须把两者捆绑成同一整体记忆，只有“位置和声音同时与 N 步前一致”时才按一次匹配键，仅对一半则属于诱饵干扰不能按。专门强化跨模态特征绑定以及面对半匹配混淆项时的精准辨别与定力。",
                                ),
                            ]
                        } else {
                            [
                                (
                                    "1. Dual (Pos + Audio)",
                                    "Features & Benefits: The classic Dual N-Back paradigm where visual position and spoken audio run in parallel and are matched independently N steps back. It builds core visuospatial and phonological working memory capacity while training split attention—ideal as your daily foundation mode.",
                                ),
                                (
                                    "2. Rule-Switching Dual (180° Flip)",
                                    "Features & Benefits: Builds on Dual N-Back by alternating between direct spatial matching and an amber ⇄ Flip rule where Position must match 180° diagonally opposite N steps back (while Audio stays direct). Sharpens task-switching speed, cognitive flexibility, and impulse inhibition against direct-match traps.",
                                ),
                                (
                                    "3. Combined Binding (Pos + Audio)",
                                    "Features & Benefits: Presents Position and Audio together but requires binding them into one unified representation—press the match key ONLY when both Position and Audio match N steps back simultaneously (half-matches are lures). Strengthens cross-modal feature binding and resistance to partial-match interference.",
                                ),
                            ]
                        };

                        for (idx, (head, body)) in mode_items.iter().enumerate() {
                            if idx > 0 {
                                ui.add_space(8.0_f32);
                            }
                            ui.label(theme.body_strong_text(*head));
                            ui.label(theme.body_text(*body));
                        }

                        ui.add_space(12.0_f32);

                        let stage_items = if lang == Language::Chinese {
                            [
                                (
                                    "阶段一 · 入门打底（N = 1 ~ 2，或初学前两周）",
                                    "推荐模式：双重 Dual（若双通道吃力，可先用「单维 · 仅位置 / 仅声音」过渡几天）。建议设置：计分公式选「科学辨别力评分」，难度调节选「智能多维调难度」并开启「位置与声音分别调难度」与「智能干扰项调节」；基准间隔 3.0s、干扰项概率 15%~18%，暂关闭「随机微调间隔时间」以先建立稳定节奏。",
                                ),
                                (
                                    "阶段二 · 进阶突破（Dual 稳定在 N = 3 ~ 4）",
                                    "推荐模式：以「双重 Dual」为主力，每周穿插 1~2 天「双任务切换」来打破平台期。建议设置：开启「自动调节出题速度」「智能干扰项调节」与「随机微调间隔时间（±0.35s 破除数拍取巧）」；基准间隔设为 2.5s~3.0s、干扰项概率 18%~25%，必要时开启「可变阶数」增加动态回溯负荷。",
                                ),
                                (
                                    "阶段三 · 高阶强化（Dual N ≥ 4，侧重执行控制与抗混淆）",
                                    "推荐模式：「双任务切换」与「联合记忆」交替训练，也可穿插「三重 / 四重」挑战多维极限。建议设置：保持「科学辨别力评分（达标线 d' 2.2）」与「智能多维调难度」，干扰项概率提高至 20%~30% 并开启「智能干扰项调节」「随机微调间隔时间」与「专注模式 [F8]」；专项突破或热身时可开「手动模式 [M]」自定阶数。",
                                ),
                            ]
                        } else {
                            [
                                (
                                    "Stage 1 · Foundation (N = 1–2)",
                                    "Recommended Mode: Dual (or start with Single Position / Single Audio for a few days if needed). Suggested Settings: Memory Accuracy Score, Smart Adaptive with Independent Sense Levels and Smart Distractor Scaling enabled, 3.0s ISI, 15%–18% lures, and keep Random Interval Jitter off until rhythm feels natural.",
                                ),
                                (
                                    "Stage 2 · Intermediate (Steady Dual N = 3–4)",
                                    "Recommended Mode: Primarily Dual, mixing in Rule-Switching Dual 1–2 days/week to break plateaus. Suggested Settings: Keep Auto Pacing Adjustment and Smart Distractor Scaling on, enable Random Interval Jitter (±0.35s) to block counting shortcuts, set ISI 2.5–3.0s, lures 18%–25%, and optionally try Variable N-Back.",
                                ),
                                (
                                    "Stage 3 · Advanced (Dual N ≥ 4)",
                                    "Recommended Mode: Alternate Rule-Switching Dual and Combined Binding (with Triple / Quad for multi-sense stretch). Suggested Settings: Memory Accuracy Score (d' 2.2 threshold), Smart Adaptive with 20%–30% lures, Smart Distractor Scaling, Random Interval Jitter, and Focus Mode [F8]; use Manual Mode [M] for targeted N warmups.",
                                ),
                            ]
                        };

                        Frame::none()
                            .fill(theme.card_elevated)
                            .stroke(Stroke::new(1.0_f32, theme.border))
                            .rounding(Rounding::same(6.0_f32))
                            .inner_margin(Margin::symmetric(12.0_f32, 10.0_f32))
                            .show(ui, |ui| {
                                ui.set_width((ui.available_width()).max(200.0_f32));
                                for (idx, (head, body)) in stage_items.iter().enumerate() {
                                    if idx > 0 {
                                        ui.add_space(6.0_f32);
                                        let r = ui.available_rect_before_wrap();
                                        ui.painter().line_segment(
                                            [Pos2::new(r.left(), r.top()), Pos2::new(r.right(), r.top())],
                                            Stroke::new(1.0_f32, theme.border_subtle),
                                        );
                                        ui.add_space(6.0_f32);
                                    }
                                    ui.label(theme.body_strong_text(*head));
                                    ui.label(theme.body_text(*body));
                                }
                            });
                    });

                    ui.add_space(12.0_f32);

                    // --- Card 3: Operation Tips & Keyboard Shortcuts ---
                    theme.section_card(ui, page_w, |ui| {
                        ui.label(theme.subtitle_text(if lang == Language::Chinese {
                            "操作提示与快捷键速查"
                        } else {
                            "Operation Tips & Keyboard Shortcuts"
                        }));
                        ui.add_space(8.0_f32);

                        let op_tips = if lang == Language::Chinese {
                            [
                                format!(
                                    "匹配操作：当前刺激与 N 步前相同时，按下对应维度键（[{}] 位置 · [{}] 颜色 · [{}] 图形 · [{}] 声音）或点击下方对应按钮。",
                                    bindings.position, bindings.color, bindings.image, bindings.audio
                                ),
                                "鼠标盲按（1~2 维模式）：在 3×3 宫格内点击鼠标左键触发第 1 维度匹配、点击右键触发第 2 维度匹配（可在「设置 → 快捷键」中开关）。".to_string(),
                                "专注训练与导航：训练中按 [Space] 暂停/恢复、按 [F8] 开启专注模式隐藏侧栏与文字、按 [Esc] 取消本局。".to_string(),
                            ]
                        } else {
                            [
                                format!(
                                    "Matching: Press the bound key ([{}] Position · [{}] Color · [{}] Image · [{}] Audio) or click the bottom modality button whenever a stimulus matches N trials back.",
                                    bindings.position, bindings.color, bindings.image, bindings.audio
                                ),
                                "Mouse Matching (1-2 Modalities): Left-click inside the 3x3 grid for the 1st modality and right-click for the 2nd modality (configurable in Settings -> Shortcuts).".to_string(),
                                "Session Flow: Press [Space] to start/pause/resume, [F8] for Focus Mode (hides sidebar & text), and [Esc] to cancel a running session.".to_string(),
                            ]
                        };

                        Frame::none()
                            .fill(theme.card_elevated)
                            .stroke(Stroke::new(1.0_f32, theme.border))
                            .rounding(Rounding::same(6.0_f32))
                            .inner_margin(Margin::symmetric(12.0_f32, 10.0_f32))
                            .show(ui, |ui| {
                                ui.set_width((ui.available_width()).max(200.0_f32));
                                for (idx, tip) in op_tips.iter().enumerate() {
                                    if idx > 0 {
                                        ui.add_space(4.0_f32);
                                    }
                                    ui.label(theme.body_text(tip));
                                }
                            });

                        ui.add_space(12.0_f32);

                        let match_keys = format!(
                            "{} / {} / {} / {}",
                            bindings.position, bindings.color, bindings.image, bindings.audio
                        );
                        let shortcuts: Vec<(&str, &str)> = if lang == Language::Chinese {
                            vec![
                                ("Space", "开始训练 / 暂停 / 恢复"),
                                (match_keys.as_str(), "位置 / 颜色 / 图形 / 声音匹配"),
                                ("Esc", "训练中取消本局，或在子菜单返回训练页"),
                                ("M", "切换手动模式 / 自动模式"),
                                ("F1 / F2", "手动模式下降低 / 提高 N-Back 阶数"),
                                ("F8", "切换专注模式（训练中隐藏侧栏与周边文字）"),
                                ("Ctrl + B", "展开 / 收起左侧导航栏"),
                                ("G / C / U / H", "切换 趋势 / 设置 / 档案 / 帮助 页"),
                            ]
                        } else {
                            vec![
                                ("Space", "Start / Pause / Resume session"),
                                (match_keys.as_str(), "Match Position / Color / Image / Audio"),
                                ("Esc", "Cancel running session or return to Training"),
                                ("M", "Toggle Manual / Automatic mode"),
                                ("F1 / F2", "Decrease / Increase N in Manual mode"),
                                ("F8", "Toggle Focus Mode (hide sidebar & text while running)"),
                                ("Ctrl + B", "Expand / Collapse left navigation pane"),
                                ("G / C / U / H", "Switch to Progress / Settings / Profile / Help"),
                            ]
                        };

                        for (k, desc) in shortcuts {
                            ui.horizontal(|ui| {
                                keycap(ui, theme, k);
                                ui.add_space(8.0_f32);
                                ui.label(theme.body_text(desc));
                            });
                            ui.add_space(5.0_f32);
                        }
                    });

                    ui.add_space(28.0_f32);
                });
            });
        });
}

fn keycap(ui: &mut Ui, theme: &AppTheme, text: &str) {
    Frame::none()
        .fill(theme.keycap_bg)
        .stroke(Stroke::new(1.0_f32, theme.keycap_border))
        .rounding(Rounding::same(5.0_f32))
        .inner_margin(Margin::symmetric(8.0_f32, 3.0_f32))
        .show(ui, |ui| {
            ui.label(
                RichText::new(text)
                    .monospace()
                    .size(12.5_f32)
                    .color(theme.text_primary),
            );
        });
}
