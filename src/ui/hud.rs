use eframe::egui::{
    Align, Button, Color32, Frame, Layout, Margin, RichText, Rounding, Sense, Stroke, Ui, Vec2,
};

use crate::core::{GameMode, LiveFeedback, ModalityKind, Session, SessionState};
use crate::i18n::{I18n, Language};
use crate::storage::{FatigueStatus, KeyBindings, TodaySummary, UserProfile};
use super::fluent::{fluent_combo_box, fluent_primary_button, fluent_secondary_button};
use super::font::medium_font;
use super::theme::AppTheme;

#[derive(Default)]
pub struct HudActions {
    pub toggle_session: bool,
    pub cancel_session: bool,
    pub responses: Vec<ModalityKind>,
    pub mode_changed: bool,
    pub toggle_variable: bool,
    pub toggle_manual: bool,
    pub adjust_manual_n: i32,
}

/// Renders the compact single-row WinUI 3 Fluent training telemetry & quick-mode header.
#[allow(clippy::too_many_arguments)]
pub fn render_training_header(
    ui: &mut Ui,
    theme: &AppTheme,
    lang: Language,
    profile: &mut UserProfile,
    session: &Session,
    today: TodaySummary,
    bar_width: f32,
) -> HudActions {
    let mut actions = HudActions::default();
    let is_idle_like = matches!(session.state, SessionState::Idle | SessionState::Finished);

    Frame::none()
        .fill(theme.card_bg)
        .stroke(Stroke::new(1.0_f32, theme.border))
        .rounding(Rounding::same(8.0_f32))
        .inner_margin(Margin::symmetric(14.0_f32, 8.0_f32))
        .show(ui, |ui| {
            ui.set_width((bar_width - 28.0_f32).max(260.0_f32));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0_f32;

                if is_idle_like {
                    // Quick Mode Selector dropdown
                    let selected_text = I18n::mode_display_name(lang, profile.game_mode);
                    let mode_options = GameMode::ALL
                        .iter()
                        .map(|&m| (m, I18n::mode_name(lang, m)));
                    let combo_w = if lang == Language::Chinese {
                        152.0_f32
                    } else {
                        178.0_f32
                    };
                    if fluent_combo_box(
                        ui,
                        theme,
                        "quick_mode_select",
                        combo_w,
                        260.0_f32,
                        selected_text,
                        &mut profile.game_mode,
                        mode_options,
                    ) {
                        actions.mode_changed = true;
                    }

                    // N-Level badge (shows decoupled per-channel N when distinct, or -/+ stepper in Manual Mode)
                    let eff_n = profile.effective_n();
                    let mod_n_map = profile.effective_modality_n(profile.game_mode);
                    let n_badge_text = if profile.manual_mode {
                        format!("{}-Back", eff_n)
                    } else {
                        I18n::decoupled_n_summary(
                            lang,
                            profile.game_mode.modalities(),
                            &mod_n_map,
                            eff_n,
                        )
                    };
                    if profile.manual_mode {
                        let minus_btn = Button::new(RichText::new("-").size(14.0_f32))
                            .rounding(Rounding::same(6.0_f32))
                            .min_size(Vec2::new(26.0_f32, 26.0_f32));
                        if ui.add_enabled(eff_n > 1, minus_btn).clicked() {
                            actions.adjust_manual_n = -1;
                        }
                    }

                    Frame::none()
                        .fill(theme.accent_subtle_bg)
                        .stroke(Stroke::new(1.0_f32, theme.accent_primary))
                        .rounding(Rounding::same(6.0_f32))
                        .inner_margin(Margin::symmetric(10.0_f32, 3.0_f32))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(n_badge_text)
                                    .font(medium_font(13.5_f32))
                                    .color(theme.accent_primary),
                            );
                        });

                    if profile.manual_mode {
                        let plus_btn = Button::new(RichText::new("+").size(14.0_f32))
                            .rounding(Rounding::same(6.0_f32))
                            .min_size(Vec2::new(26.0_f32, 26.0_f32));
                        if ui.add_enabled(eff_n < 15, plus_btn).clicked() {
                            actions.adjust_manual_n = 1;
                        }
                    }

                    // Variable N toggle pill
                    let var_label = if lang == Language::Chinese { "可变" } else { "Var" };
                    let var_btn = Button::new(
                        RichText::new(var_label)
                            .font(if profile.variable_nback {
                                medium_font(12.5_f32)
                            } else {
                                eframe::egui::FontId::proportional(12.5_f32)
                            })
                            .color(if profile.variable_nback {
                                theme.accent_on_fill
                            } else {
                                theme.text_secondary
                            }),
                    )
                    .fill(if profile.variable_nback {
                        theme.accent_primary
                    } else {
                        theme.card_elevated
                    })
                    .stroke(Stroke::new(
                        1.0_f32,
                        if profile.variable_nback {
                            theme.accent_primary
                        } else {
                            theme.border
                        },
                    ))
                    .rounding(Rounding::same(6.0_f32))
                    .min_size(Vec2::new(46.0_f32, 26.0_f32));
                    let var_tip = if lang == Language::Chinese {
                        "可变 N-Back：每步在 1..N 间随机切换匹配步数"
                    } else {
                        "Variable N-Back: randomize lookback 1..N each trial"
                    };
                    if ui.add(var_btn).on_hover_text(var_tip).clicked() {
                        actions.toggle_variable = true;
                    }

                    // Manual Mode toggle pill [M]
                    let manual_label = if lang == Language::Chinese {
                        "手动"
                    } else {
                        "Manual"
                    };
                    let manual_btn = Button::new(
                        RichText::new(manual_label)
                            .font(if profile.manual_mode {
                                medium_font(12.5_f32)
                            } else {
                                eframe::egui::FontId::proportional(12.5_f32)
                            })
                            .color(if profile.manual_mode {
                                if theme.is_dark {
                                    Color32::from_rgb(20, 14, 4)
                                } else {
                                    Color32::WHITE
                                }
                            } else {
                                theme.text_secondary
                            }),
                    )
                    .fill(if profile.manual_mode {
                        theme.accent_warning
                    } else {
                        theme.card_elevated
                    })
                    .stroke(Stroke::new(
                        1.0_f32,
                        if profile.manual_mode {
                            theme.accent_warning
                        } else {
                            theme.border
                        },
                    ))
                    .rounding(Rounding::same(6.0_f32))
                    .min_size(Vec2::new(50.0_f32, 26.0_f32));
                    let manual_tip = if lang == Language::Chinese {
                        "手动模式 [M]：锁定阶数自由练习，不影响自动升降级"
                    } else {
                        "Manual Mode [M]: lock N-level without affecting auto progression"
                    };
                    if ui.add(manual_btn).on_hover_text(manual_tip).clicked() {
                        actions.toggle_manual = true;
                    }
                } else {
                    // Active session read-only mode & level pill (supports Decoupled N display)
                    let n_part = I18n::decoupled_n_summary(
                        lang,
                        &session.active_modalities,
                        &session.modality_n,
                        session.n_level,
                    );
                    let badge = if session.is_decoupled() {
                        format!(
                            "{} · {}",
                            I18n::mode_display_name(lang, session.game_mode),
                            n_part
                        )
                    } else {
                        I18n::n_level_badge(
                            lang,
                            session.game_mode,
                            session.n_level,
                            session.variable_nback,
                        )
                    };
                    Frame::none()
                        .fill(theme.accent_subtle_bg)
                        .stroke(Stroke::new(1.0_f32, theme.accent_primary))
                        .rounding(Rounding::same(6.0_f32))
                        .inner_margin(Margin::symmetric(10.0_f32, 3.0_f32))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(badge)
                                    .font(medium_font(13.5_f32))
                                    .color(theme.accent_primary),
                            );
                        });

                    if !session.progression_config.auto_progression {
                        ui.label(
                            RichText::new(if lang == Language::Chinese {
                                "手动"
                            } else {
                                "Manual"
                            })
                            .size(12.5_f32)
                            .color(theme.accent_warning),
                        );
                    }
                }

                // Right-aligned telemetry: Today's stats (when idle) or Progress bar + Cancel (when running)
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 10.0_f32;

                    if is_idle_like {
                        if today.fatigue != FatigueStatus::Fresh {
                            let (badge_txt, tip_txt, col) = match (lang, today.fatigue) {
                                (Language::Chinese, FatigueStatus::FatigueDetected) => (
                                    "建议休息",
                                    "今天连续练得有点久，表现有所下滑、反应变慢，建议休息一会儿再继续",
                                    theme.accent_warning,
                                ),
                                (Language::English, FatigueStatus::FatigueDetected) => (
                                    "Take a Break",
                                    "Accuracy dipped or reaction slowed down today; resting helps memory consolidate",
                                    theme.accent_warning,
                                ),
                                (Language::Chinese, FatigueStatus::RecommendedBreak) => (
                                    "休息提醒",
                                    "今天已经完成不少训练了，分时段间隔练习记忆巩固效果更好",
                                    theme.accent_info,
                                ),
                                _ => (
                                    "Rest Tip",
                                    "Daily optimal training dose reached; spacing sessions improves consolidation",
                                    theme.accent_info,
                                ),
                            };
                            Frame::none()
                                .fill(theme.card_elevated)
                                .stroke(Stroke::new(1.0_f32, col))
                                .rounding(Rounding::same(5.0_f32))
                                .inner_margin(Margin::symmetric(7.0_f32, 2.0_f32))
                                .show(ui, |ui| {
                                    ui.label(RichText::new(badge_txt).size(11.5_f32).color(col))
                                        .on_hover_text(tip_txt);
                                });
                        }

                        let total_trials = session.trials.len();
                        let eff_isi = session.trial_duration.as_secs_f32();
                        let mins = today.total_seconds / 60;
                        let secs = today.total_seconds % 60;
                        let today_str = if lang == Language::Chinese {
                            format!(
                                "今日 {} 场 ({}分{:02}秒) · {:.1}s · {} 步",
                                today.sessions, mins, secs, eff_isi, total_trials
                            )
                        } else {
                            format!(
                                "Today {} ({}m{:02}s) · {:.1}s · {}t",
                                today.sessions, mins, secs, eff_isi, total_trials
                            )
                        };
                        ui.label(
                            RichText::new(today_str)
                                .size(12.0_f32)
                                .color(theme.text_secondary),
                        );
                    } else {
                        let cancel_lbl = if lang == Language::Chinese {
                            "结束 [Esc]"
                        } else {
                            "Cancel [Esc]"
                        };
                        if fluent_secondary_button(ui, theme, cancel_lbl, Vec2::new(0.0, 26.0))
                            .clicked()
                        {
                            actions.cancel_session = true;
                        }

                        // Slim Fluent progress bar
                        let total = session.trials.len();
                        let current = match session.state {
                            SessionState::LeadIn => 0,
                            SessionState::Running | SessionState::Paused => {
                                (session.current_trial_idx + 1).min(total)
                            }
                            SessionState::Finished => total,
                            SessionState::Idle => 0,
                        };
                        let ratio = if total > 0 {
                            current as f32 / total as f32
                        } else {
                            0.0
                        };

                        let bar_w = 100.0_f32;
                        let bar_h = 5.0_f32;
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::new(bar_w, bar_h), Sense::hover());
                        let p = ui.painter();
                        p.rect_filled(rect, Rounding::same(2.5_f32), theme.card_elevated);
                        if ratio > 0.0 {
                            let mut fill = rect;
                            fill.set_width(bar_w * ratio);
                            p.rect_filled(fill, Rounding::same(2.5_f32), theme.accent_primary);
                        }

                        let prog_text = format!("{} / {}", current, total);
                        ui.label(
                            RichText::new(prog_text)
                                .monospace()
                                .size(13.0_f32)
                                .color(theme.text_secondary),
                        );
                    }
                });
            });
        });

    actions
}

/// Renders the fixed-height (`46px`) bottom action row: Start button (Idle/Finished) or 1..4 modality match buttons (Running/Paused).
#[allow(clippy::too_many_arguments)]
pub fn render_training_controls(
    ui: &mut Ui,
    theme: &AppTheme,
    lang: Language,
    session: &Session,
    bindings: &KeyBindings,
    show_feedback: bool,
    row_width: f32,
) -> HudActions {
    let mut actions = HudActions::default();
    let row_h = 46.0_f32;

    match session.state {
        SessionState::Idle | SessionState::Finished => {
            ui.vertical_centered(|ui| {
                let label = match (lang, session.state) {
                    (Language::Chinese, SessionState::Finished) => "开始下一场训练  [ Space ]",
                    (Language::Chinese, _) => "开始训练  [ Space ]",
                    (Language::English, SessionState::Finished) => "Start Next Session  [ Space ]",
                    (Language::English, _) => "Start Session  [ Space ]",
                };
                if fluent_primary_button(ui, theme, label, Vec2::new(row_width.min(300.0), row_h))
                    .clicked()
                {
                    actions.toggle_session = true;
                }
            });
        }
        SessionState::LeadIn => {
            ui.vertical_centered(|ui| {
                let msg = if lang == Language::Chinese {
                    "即将开始，请注视中心十字..."
                } else {
                    "Starting shortly, focus on center..."
                };
                let btn = Button::new(
                    RichText::new(msg)
                        .size(AppTheme::TYPE_BODY)
                        .color(theme.text_secondary),
                )
                .fill(theme.card_elevated)
                .stroke(Stroke::new(1.0_f32, theme.border))
                .rounding(Rounding::same(6.0_f32))
                .min_size(Vec2::new(row_width.min(300.0_f32), row_h));
                ui.add_enabled(false, btn);
            });
        }
        SessionState::Running | SessionState::Paused => {
            let mods = &session.active_modalities;
            let count = mods.len().max(1);
            let gap = 10.0_f32;
            let total_w = row_width.clamp(280.0_f32, 680.0_f32);
            let btn_w = ((total_w - gap * (count - 1) as f32) / count as f32).max(110.0_f32);
            let actual_w = btn_w * count as f32 + gap * (count - 1) as f32;
            let left_pad = ((ui.available_width() - actual_w) * 0.5).max(0.0_f32);

            ui.horizontal(|ui| {
                ui.add_space(left_pad);
                ui.spacing_mut().item_spacing.x = gap;

                for &kind in mods {
                    let fb = session.live_feedback(kind, show_feedback);
                    let dark_ink = Color32::from_rgb(14, 18, 22);
                    let (fill, stroke_col, text_col) = match fb {
                        LiveFeedback::Correct => (
                            theme.accent_success,
                            theme.accent_success,
                            if theme.is_dark { dark_ink } else { Color32::WHITE },
                        ),
                        LiveFeedback::Incorrect => (
                            theme.accent_danger,
                            theme.accent_danger,
                            if theme.is_dark { dark_ink } else { Color32::WHITE },
                        ),
                        LiveFeedback::Baseline => (
                            theme.accent_primary,
                            theme.accent_primary,
                            theme.accent_on_fill,
                        ),
                        LiveFeedback::Missed => (
                            theme.accent_subtle_bg,
                            theme.accent_info,
                            theme.accent_info,
                        ),
                        LiveFeedback::None => (theme.card_elevated, theme.border, theme.text_primary),
                    };

                    let key_str = bindings.key_for(kind);
                    let name = if session.game_mode == GameMode::BindingDual {
                        if lang == Language::Chinese {
                            "位置+声音联合"
                        } else {
                            "Combined Match (Pos + Audio)"
                        }
                    } else {
                        I18n::modality_name(lang, kind)
                    };
                    let label = format!("[{}]  {}", key_str, name);

                    let btn = Button::new(
                        RichText::new(label)
                            .font(medium_font(AppTheme::TYPE_BODY))
                            .color(text_col),
                    )
                    .fill(fill)
                    .stroke(Stroke::new(1.0_f32, stroke_col))
                    .rounding(Rounding::same(6.0_f32))
                    .min_size(Vec2::new(btn_w, row_h));

                    if ui
                        .add_enabled(session.state == SessionState::Running, btn)
                        .clicked()
                    {
                        actions.responses.push(kind);
                    }
                }
            });
        }
    }

    actions
}
