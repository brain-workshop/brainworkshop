use eframe::egui::{
    Align, Align2, Color32, FontId, Frame, Layout, Margin, Pos2, Rect, RichText, Rounding, Sense,
    Stroke, Ui, Vec2,
};

use crate::core::{GameMode, LiveFeedback, ModalityKind, Session, SessionState};
use crate::i18n::{I18n, Language};
use crate::storage::{FatigueStatus, KeyBindings, TodaySummary, UserProfile};
use super::fluent::{
    draw_accent_surface, draw_control_surface, fluent_combo_box, fluent_primary_button,
    fluent_secondary_button, lerp_color, scale_alpha,
};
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

/// Renders the compact single-row WinUI 3 Fluent CommandBar & telemetry strip.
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
        .rounding(Rounding::same(AppTheme::RADIUS_CARD))
        .inner_margin(Margin::symmetric(14.0_f32, 9.0_f32))
        .show(ui, |ui| {
            ui.set_width((bar_width - 28.0_f32).max(260.0_f32));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0_f32;

                if is_idle_like {
                    // Quick Mode Selector WinUI 3 ComboBox
                    let selected_text = I18n::mode_display_name(lang, profile.game_mode);
                    let mode_options = GameMode::ALL
                        .iter()
                        .map(|&m| (m, I18n::mode_name(lang, m)));
                    let combo_w = if lang == Language::Chinese {
                        158.0_f32
                    } else {
                        184.0_f32
                    };
                    if fluent_combo_box(
                        ui,
                        theme,
                        "quick_mode_select",
                        combo_w,
                        268.0_f32,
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

                    if profile.manual_mode
                        && fluent_stepper_btn(ui, theme, "−", eff_n > 1, "hud_manual_minus")
                    {
                        actions.adjust_manual_n = -1;
                    }

                    Frame::none()
                        .fill(theme.accent_subtle_bg)
                        .stroke(Stroke::new(1.0_f32, scale_alpha(theme.accent_primary, 0.45)))
                        .rounding(Rounding::same(AppTheme::RADIUS_CONTROL))
                        .inner_margin(Margin::symmetric(10.0_f32, 4.0_f32))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(n_badge_text)
                                    .font(medium_font(13.5_f32))
                                    .color(theme.accent_text),
                            );
                        });

                    if profile.manual_mode
                        && fluent_stepper_btn(ui, theme, "+", eff_n < 15, "hud_manual_plus")
                    {
                        actions.adjust_manual_n = 1;
                    }

                    // Variable N WinUI 3 ToggleButton
                    let var_label = if lang == Language::Chinese { "可变" } else { "Var" };
                    let var_tip = if lang == Language::Chinese {
                        "可变 N-Back：每步在 1..N 间随机切换匹配步数"
                    } else {
                        "Variable N-Back: randomize lookback 1..N each trial"
                    };
                    if fluent_hud_toggle_btn(
                        ui,
                        theme,
                        var_label,
                        profile.variable_nback,
                        false,
                        48.0,
                        "hud_var_toggle",
                    )
                    .on_hover_text(var_tip)
                    .clicked()
                    {
                        actions.toggle_variable = true;
                    }

                    // Manual Mode WinUI 3 ToggleButton [M]
                    let manual_label = if lang == Language::Chinese {
                        "手动"
                    } else {
                        "Manual"
                    };
                    let manual_tip = if lang == Language::Chinese {
                        "手动模式 [M]：锁定阶数自由练习，不影响自动升降级"
                    } else {
                        "Manual Mode [M]: lock N-level without affecting auto progression"
                    };
                    if fluent_hud_toggle_btn(
                        ui,
                        theme,
                        manual_label,
                        profile.manual_mode,
                        true,
                        54.0,
                        "hud_manual_toggle",
                    )
                    .on_hover_text(manual_tip)
                    .clicked()
                    {
                        actions.toggle_manual = true;
                    }
                } else {
                    // Active session read-only mode & level pill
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
                        .stroke(Stroke::new(1.0_f32, scale_alpha(theme.accent_primary, 0.45)))
                        .rounding(Rounding::same(AppTheme::RADIUS_CONTROL))
                        .inner_margin(Margin::symmetric(10.0_f32, 4.0_f32))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(badge)
                                    .font(medium_font(13.5_f32))
                                    .color(theme.accent_text),
                            );
                        });

                    if !session.progression_config.auto_progression {
                        Frame::none()
                            .fill(theme.warning_subtle_bg)
                            .stroke(Stroke::new(1.0_f32, scale_alpha(theme.accent_warning, 0.5)))
                            .rounding(Rounding::same(AppTheme::RADIUS_CONTROL))
                            .inner_margin(Margin::symmetric(8.0_f32, 3.0_f32))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(if lang == Language::Chinese {
                                        "手动"
                                    } else {
                                        "Manual"
                                    })
                                    .font(medium_font(12.0_f32))
                                    .color(theme.accent_warning),
                                );
                            });
                    }
                }

                // Right-aligned telemetry: Today's stats (when idle) or Progress bar + Cancel (when running)
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 10.0_f32;

                    if is_idle_like {
                        if today.fatigue != FatigueStatus::Fresh {
                            let (badge_txt, tip_txt, col, bg) = match (lang, today.fatigue) {
                                (Language::Chinese, FatigueStatus::FatigueDetected) => (
                                    "建议休息",
                                    "今天连续练得有点久，表现有所下滑、反应变慢，建议休息一会儿再继续",
                                    theme.accent_warning,
                                    theme.warning_subtle_bg,
                                ),
                                (Language::English, FatigueStatus::FatigueDetected) => (
                                    "Take a Break",
                                    "Accuracy dipped or reaction slowed down today; resting helps memory consolidate",
                                    theme.accent_warning,
                                    theme.warning_subtle_bg,
                                ),
                                (Language::Chinese, FatigueStatus::RecommendedBreak) => (
                                    "休息提醒",
                                    "今天已经完成不少训练了，分时段间隔练习记忆巩固效果更好",
                                    theme.accent_text,
                                    theme.accent_subtle_bg,
                                ),
                                _ => (
                                    "Rest Tip",
                                    "Daily optimal training dose reached; spacing sessions improves consolidation",
                                    theme.accent_text,
                                    theme.accent_subtle_bg,
                                ),
                            };
                            Frame::none()
                                .fill(bg)
                                .stroke(Stroke::new(1.0_f32, scale_alpha(col, 0.45)))
                                .rounding(Rounding::same(AppTheme::RADIUS_CONTROL))
                                .inner_margin(Margin::symmetric(8.0_f32, 3.0_f32))
                                .show(ui, |ui| {
                                    ui.label(RichText::new(badge_txt).size(12.0_f32).color(col))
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
                                .size(12.5_f32)
                                .color(theme.text_secondary),
                        );
                    } else {
                        let cancel_lbl = if lang == Language::Chinese {
                            "结束 [Esc]"
                        } else {
                            "Cancel [Esc]"
                        };
                        if fluent_secondary_button(ui, theme, cancel_lbl, Vec2::new(0.0, 28.0))
                            .clicked()
                        {
                            actions.cancel_session = true;
                        }

                        // Authentic WinUI 3 slim 3px ProgressBar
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

                        let bar_w = 104.0_f32;
                        let bar_h = 3.5_f32;
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::new(bar_w, bar_h), Sense::hover());
                        let p = ui.painter();
                        p.rect_filled(rect, Rounding::same(bar_h * 0.5), theme.recessed_track);
                        if ratio > 0.0 {
                            let mut fill = rect;
                            fill.set_width((bar_w * ratio).max(bar_h));
                            p.rect_filled(fill, Rounding::same(bar_h * 0.5), theme.accent_primary);
                        }

                        let prog_text = format!("{} / {}", current, total);
                        ui.label(
                            RichText::new(prog_text)
                                .monospace()
                                .size(12.5_f32)
                                .color(theme.text_secondary),
                        );
                    }
                });
            });
        });

    actions
}

fn fluent_stepper_btn(
    ui: &mut Ui,
    theme: &AppTheme,
    glyph: &str,
    enabled: bool,
    id_salt: &str,
) -> bool {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(28.0, 30.0), sense);
    let hover_t = ui.ctx().animate_bool_with_time(
        ui.make_persistent_id(id_salt),
        enabled && resp.hovered(),
        0.10,
    );
    draw_control_surface(
        ui.painter(),
        rect,
        theme,
        hover_t,
        enabled && resp.is_pointer_button_down_on(),
        !enabled,
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        glyph,
        medium_font(14.0),
        if enabled {
            theme.text_primary
        } else {
            theme.text_muted
        },
    );
    enabled && resp.clicked()
}

fn fluent_hud_toggle_btn(
    ui: &mut Ui,
    theme: &AppTheme,
    label: &str,
    active: bool,
    is_warning: bool,
    min_w: f32,
    id_salt: &str,
) -> eframe::egui::Response {
    let font = if active {
        medium_font(12.5)
    } else {
        FontId::proportional(12.5)
    };
    let tw = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), theme.text_primary)
        .size()
        .x;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new((tw + 20.0).max(min_w), 30.0), Sense::click());
    let hover_t = ui
        .ctx()
        .animate_bool_with_time(ui.make_persistent_id(id_salt), resp.hovered(), 0.10);
    let pressed = resp.is_pointer_button_down_on();

    if active {
        if is_warning {
            let r = Rounding::same(AppTheme::RADIUS_CONTROL);
            let bg = if pressed {
                theme.warning_subtle_bg
            } else {
                lerp_color(theme.warning_subtle_bg, scale_alpha(theme.accent_warning, 0.25), hover_t)
            };
            ui.painter().rect_filled(rect, r, bg);
            ui.painter().rect_stroke(
                rect,
                r,
                Stroke::new(1.0_f32, scale_alpha(theme.accent_warning, 0.85)),
            );
            ui.painter()
                .text(rect.center(), Align2::CENTER_CENTER, label, font, theme.accent_warning);
        } else {
            draw_accent_surface(ui.painter(), rect, theme, hover_t, pressed);
            ui.painter()
                .text(rect.center(), Align2::CENTER_CENTER, label, font, theme.accent_on_fill);
        }
    } else {
        draw_control_surface(ui.painter(), rect, theme, hover_t, pressed, false);
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            font,
            lerp_color(theme.text_secondary, theme.text_primary, hover_t),
        );
    }

    resp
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
    let row_h = 44.0_f32;

    match session.state {
        SessionState::Idle | SessionState::Finished => {
            ui.vertical_centered(|ui| {
                let label = match (lang, session.state) {
                    (Language::Chinese, SessionState::Finished) => "开始下一场训练  [ Space ]",
                    (Language::Chinese, _) => "开始训练  [ Space ]",
                    (Language::English, SessionState::Finished) => "Start Next Session  [ Space ]",
                    (Language::English, _) => "Start Session  [ Space ]",
                };
                if fluent_primary_button(ui, theme, label, Vec2::new(row_width.min(296.0), row_h))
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
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(row_width.min(296.0), row_h), Sense::hover());
                draw_control_surface(ui.painter(), rect, theme, 0.0, false, true);
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    msg,
                    FontId::proportional(AppTheme::TYPE_BODY),
                    theme.text_secondary,
                );
            });
        }
        SessionState::Running | SessionState::Paused => {
            let mods = &session.active_modalities;
            let count = mods.len().max(1);
            let gap = 10.0_f32;
            let total_w = row_width.clamp(280.0_f32, 680.0_f32);
            let btn_w = ((total_w - gap * (count - 1) as f32) / count as f32).max(118.0_f32);
            let actual_w = btn_w * count as f32 + gap * (count - 1) as f32;
            let left_pad = ((ui.available_width() - actual_w) * 0.5).max(0.0_f32);
            let enabled = session.state == SessionState::Running;

            ui.horizontal(|ui| {
                ui.add_space(left_pad);
                ui.spacing_mut().item_spacing.x = gap;

                for (idx, &kind) in mods.iter().enumerate() {
                    let fb = session.live_feedback(kind, show_feedback);
                    let key_str = bindings.key_for(kind);
                    let name = if session.game_mode == GameMode::BindingDual {
                        if lang == Language::Chinese {
                            "位置+声音联合"
                        } else {
                            "Combined Match"
                        }
                    } else {
                        I18n::modality_name(lang, kind)
                    };

                    let sense = if enabled {
                        Sense::click()
                    } else {
                        Sense::hover()
                    };
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(btn_w, row_h), sense);
                    let hover_t = ui.ctx().animate_bool_with_time(
                        ui.make_persistent_id(("mod_btn_h", idx)),
                        enabled && resp.hovered(),
                        0.08,
                    );
                    let pressed = enabled && resp.is_pointer_button_down_on();
                    let r = Rounding::same(AppTheme::RADIUS_SETTINGS_CARD);

                    let dark_ink = Color32::from_rgb(12, 16, 20);
                    let (text_col, key_bg, key_fg) = match fb {
                        LiveFeedback::Correct => {
                            ui.painter().rect_filled(rect, r, theme.accent_success);
                            let fg = if theme.is_dark { dark_ink } else { Color32::WHITE };
                            (fg, Color32::from_rgba_unmultiplied(0, 0, 0, 34), fg)
                        }
                        LiveFeedback::Incorrect => {
                            ui.painter().rect_filled(rect, r, theme.danger_fill);
                            (
                                Color32::WHITE,
                                Color32::from_rgba_unmultiplied(0, 0, 0, 40),
                                Color32::WHITE,
                            )
                        }
                        LiveFeedback::Baseline => {
                            draw_accent_surface(ui.painter(), rect, theme, hover_t, pressed);
                            (
                                theme.accent_on_fill,
                                Color32::from_rgba_unmultiplied(0, 0, 0, 32),
                                theme.accent_on_fill,
                            )
                        }
                        LiveFeedback::Missed => {
                            ui.painter().rect_filled(rect, r, theme.accent_subtle_bg);
                            ui.painter()
                                .rect_stroke(rect, r, Stroke::new(1.5_f32, theme.accent_primary));
                            (theme.accent_text, theme.card_bg, theme.accent_text)
                        }
                        LiveFeedback::None => {
                            draw_control_surface(ui.painter(), rect, theme, hover_t, pressed, !enabled);
                            (
                                if enabled {
                                    theme.text_primary
                                } else {
                                    theme.text_muted
                                },
                                theme.keycap_bg,
                                theme.text_secondary,
                            )
                        }
                    };

                    // Centered keycap + modality label composition
                    let name_font = medium_font(AppTheme::TYPE_BODY);
                    let name_w = ui
                        .painter()
                        .layout_no_wrap(name.to_string(), name_font.clone(), text_col)
                        .size()
                        .x;
                    let cap_w = 24.0_f32;
                    let inner_gap = 8.0_f32;
                    let content_w = cap_w + inner_gap + name_w;
                    let start_x = rect.center().x - content_w * 0.5;

                    let cap_rect = Rect::from_center_size(
                        Pos2::new(start_x + cap_w * 0.5, rect.center().y),
                        Vec2::new(cap_w, 22.0),
                    );
                    ui.painter()
                        .rect_filled(cap_rect, Rounding::same(AppTheme::RADIUS_CONTROL), key_bg);
                    if fb == LiveFeedback::None {
                        ui.painter().rect_stroke(
                            cap_rect,
                            Rounding::same(AppTheme::RADIUS_CONTROL),
                            Stroke::new(1.0_f32, theme.keycap_border),
                        );
                    }
                    ui.painter().text(
                        cap_rect.center(),
                        Align2::CENTER_CENTER,
                        key_str,
                        FontId::monospace(12.0),
                        key_fg,
                    );
                    ui.painter().text(
                        Pos2::new(start_x + cap_w + inner_gap, rect.center().y),
                        Align2::LEFT_CENTER,
                        name,
                        name_font,
                        text_col,
                    );

                    if enabled && resp.clicked() {
                        actions.responses.push(kind);
                    }
                }
            });
        }
    }

    actions
}
