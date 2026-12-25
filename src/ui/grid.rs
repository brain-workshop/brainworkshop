use std::f32::consts::PI;
use eframe::egui::{
    self, Align2, Color32, FontId, Frame, Margin, PointerButton, Pos2, Rect, RichText, Rounding,
    Sense, Stroke, Ui, UiBuilder, Vec2,
};

use crate::core::{
    ExecutiveRule, GameMode, ProgressionDecision, ScoringMode, Session, SessionState, ShapeSet,
    CENTER_GRID_CELL, LEAD_IN_DURATION,
};
use crate::i18n::{I18n, Language};
use super::fluent::{fluent_primary_button, fluent_secondary_button, scale_alpha};
use super::font::medium_font;
use super::theme::AppTheme;

/// Visual stimulus state rendered onto the 3x3 grid for the current frame.
pub struct GridRenderData {
    /// Grid cell `0..=8` that is currently active, if any.
    pub active_cell: Option<u8>,
    /// Stimulus fill/tint color (from Color modality or default theme accent).
    pub color: Color32,
    /// Optional crisp vector shape (active in Image / Quad modes).
    pub shape: Option<(ShapeSet, u8)>,
    /// Optional center numeral for Variable N-Back when center cell is not occupied by a stimulus.
    pub variable_n_display: Option<usize>,
    /// Active cognitive rule for Executive Rule-Switching N-Back (`OppositePosition` highlights 180° rule).
    pub executive_rule: ExecutiveRule,
    /// True when running Cross-Modal Binding Dual N-Back.
    pub is_binding_mode: bool,
    /// Subtle confirmation highlight when Position was pressed during the active flash.
    pub position_responded: bool,
}

/// Mouse click events originating strictly from the 3x3 grid canvas.
#[derive(Default)]
pub struct GridInteraction {
    pub left_click: bool,
    pub right_click: bool,
    pub resume_clicked: bool,
    pub cancel_clicked: bool,
    pub next_session_clicked: bool,
}

/// Computes the exact square dimension for the 3x3 grid so the entire Training screen fits
/// on a single non-scrolling viewport across all supported window sizes (780x580 up to 4K).
pub fn compute_grid_dim(available_size: Vec2, hide_text: bool) -> f32 {
    let reserved_h = if hide_text { 40.0_f32 } else { 220.0_f32 };
    let max_by_height = (available_size.y - reserved_h).max(220.0_f32);
    let max_by_width = (available_size.x - 48.0_f32).max(220.0_f32);
    max_by_width.min(max_by_height).clamp(220.0_f32, 560.0_f32)
}

/// Renders the 3x3 training grid, vector stimuli, lead-in cue, and centered Paused / Finished stage overlays.
#[allow(clippy::too_many_arguments)]
pub fn render_grid_stage(
    ui: &mut Ui,
    theme: &AppTheme,
    lang: Language,
    session: &Session,
    data: &GridRenderData,
    grid_dim: f32,
    allow_mouse_match: bool,
) -> GridInteraction {
    let mut interaction = GridInteraction::default();

    let sense = if allow_mouse_match && session.state == SessionState::Running {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(grid_dim), sense);

    if allow_mouse_match && session.state == SessionState::Running {
        if response.clicked_by(PointerButton::Primary) {
            interaction.left_click = true;
        }
        if response.clicked_by(PointerButton::Secondary) {
            interaction.right_click = true;
        }
    }

    let painter = ui.painter();

    // 1. Outer grid container (WinUI 3 recessed stage; amber border when Executive 180° Opposite rule is active)
    let outer_rounding = Rounding::same(12.0_f32);
    painter.rect_filled(rect, outer_rounding, theme.grid_bg);
    let outer_stroke = if data.executive_rule == ExecutiveRule::OppositePosition {
        Stroke::new(2.0_f32, theme.accent_warning)
    } else {
        Stroke::new(1.0_f32, theme.border)
    };
    painter.rect_stroke(rect, outer_rounding, outer_stroke);

    // 2. Proportional 3x3 cells
    let container_pad = (grid_dim * 0.03_f32).clamp(10.0_f32, 18.0_f32);
    let cell_gap = (grid_dim * 0.024_f32).clamp(8.0_f32, 14.0_f32);
    let usable_dim = grid_dim - container_pad * 2.0 - cell_gap * 2.0;
    let cell_size = usable_dim / 3.0;

    for row in 0..3u8 {
        for col in 0..3u8 {
            let cell_idx = row * 3 + col;
            let x = rect.left() + container_pad + col as f32 * (cell_size + cell_gap);
            let y = rect.top() + container_pad + row as f32 * (cell_size + cell_gap);
            let cell_rect = Rect::from_min_size(Pos2::new(x, y), Vec2::splat(cell_size));
            let cell_rounding = Rounding::same((cell_size * 0.09_f32).clamp(6.0_f32, 14.0_f32));

            let is_active = data.active_cell == Some(cell_idx);

            if is_active {
                if let Some((shape_set, shape_idx)) = data.shape {
                    // Render cell backing + crisp tinted vector shape inside
                    painter.rect_filled(cell_rect, cell_rounding, theme.cell_bg);
                    let border_stroke = if data.position_responded {
                        Stroke::new(2.0_f32, theme.accent_success)
                    } else {
                        Stroke::new(1.5_f32, data.color)
                    };
                    painter.rect_stroke(cell_rect, cell_rounding, border_stroke);
                    draw_vector_shape(painter, cell_rect, shape_set, shape_idx, data.color);
                } else {
                    // Solid rounded color tile
                    painter.rect_filled(cell_rect, cell_rounding, data.color);
                    if data.position_responded {
                        painter.rect_stroke(
                            cell_rect,
                            cell_rounding,
                            Stroke::new(2.5_f32, Color32::WHITE),
                        );
                    }
                }
            } else {
                // Resting cell
                painter.rect_filled(cell_rect, cell_rounding, theme.cell_bg);
                painter.rect_stroke(cell_rect, cell_rounding, Stroke::new(1.0_f32, theme.border));

                // Center fixation / Variable N / Lead-in cell
                if cell_idx == CENTER_GRID_CELL {
                    let center = cell_rect.center();
                    if session.state == SessionState::LeadIn {
                        let frac = (session.lead_in_elapsed.as_secs_f32()
                            / LEAD_IN_DURATION.as_secs_f32())
                        .clamp(0.0, 1.0);
                        let radius = (cell_size * 0.22_f32) * (1.0 - 0.35 * frac);
                        painter.circle_stroke(
                            center,
                            radius,
                            Stroke::new(2.0_f32, theme.square_active),
                        );
                        let label = if lang == Language::Chinese {
                            "准备"
                        } else {
                            "Ready"
                        };
                        painter.text(
                            center,
                            Align2::CENTER_CENTER,
                            label,
                            FontId::proportional((cell_size * 0.14_f32).clamp(12.0, 18.0)),
                            theme.square_active,
                        );
                    } else if data.executive_rule == ExecutiveRule::OppositePosition {
                        // Executive Rule-Switching cue: 180° opposite spatial match
                        let opp_lbl = if let Some(var_n) = data.variable_n_display {
                            format!("⇄ {}", var_n)
                        } else if lang == Language::Chinese {
                            "⇄ 对角".to_string()
                        } else {
                            "⇄ 180°".to_string()
                        };
                        painter.rect_stroke(
                            cell_rect.shrink(2.0_f32),
                            cell_rounding,
                            Stroke::new(1.5_f32, theme.accent_warning),
                        );
                        painter.text(
                            center,
                            Align2::CENTER_CENTER,
                            opp_lbl,
                            medium_font((cell_size * 0.22_f32).clamp(14.0, 26.0)),
                            theme.accent_warning,
                        );
                    } else if let Some(var_n) = data.variable_n_display {
                        painter.text(
                            center,
                            Align2::CENTER_CENTER,
                            format!("{}", var_n),
                            FontId::monospace((cell_size * 0.44_f32).clamp(24.0, 56.0)),
                            theme.square_active,
                        );
                    } else if data.is_binding_mode {
                        let r = (cell_size * 0.14_f32).clamp(8.0_f32, 16.0_f32);
                        let st = Stroke::new(1.6_f32, theme.accent_primary);
                        painter.circle_stroke(center, r, st);
                        painter.line_segment(
                            [Pos2::new(center.x - r, center.y), Pos2::new(center.x + r, center.y)],
                            st,
                        );
                        painter.line_segment(
                            [Pos2::new(center.x, center.y - r), Pos2::new(center.x, center.y + r)],
                            st,
                        );
                    } else {
                        let mark_len = (cell_size * 0.08_f32).clamp(6.0_f32, 11.0_f32);
                        let mark_stroke = Stroke::new(1.5_f32, theme.text_muted);
                        painter.line_segment(
                            [
                                Pos2::new(center.x - mark_len, center.y),
                                Pos2::new(center.x + mark_len, center.y),
                            ],
                            mark_stroke,
                        );
                        painter.line_segment(
                            [
                                Pos2::new(center.x, center.y - mark_len),
                                Pos2::new(center.x, center.y + mark_len),
                            ],
                            mark_stroke,
                        );
                    }
                }
            }
        }
    }

    // 3. Stage Overlays (Paused / Finished) rendered strictly inside `rect` with smooth Fluent fade/lift
    let pause_t = ui.ctx().animate_bool_with_time(
        egui::Id::new("grid_pause_overlay_t"),
        session.state == SessionState::Paused,
        0.16,
    );
    let finish_t = ui.ctx().animate_bool_with_time(
        egui::Id::new("grid_finish_overlay_t"),
        session.state == SessionState::Finished && session.outcome.is_some(),
        0.18,
    );

    match session.state {
        SessionState::Paused => {
            let ease = pause_t * pause_t * (3.0 - 2.0 * pause_t);
            painter.rect_filled(rect, outer_rounding, scale_alpha(theme.overlay_scrim, ease));
            let card_w = (grid_dim * 0.76_f32).clamp(240.0, 370.0);
            let card_h = 176.0_f32.min(grid_dim - 24.0);
            let lift = (1.0 - ease) * 8.0;
            let overlay_rect = Rect::from_center_size(
                Pos2::new(rect.center().x, rect.center().y + lift),
                Vec2::new(card_w, card_h),
            );

            ui.allocate_new_ui(UiBuilder::new().max_rect(overlay_rect), |ui| {
                Frame::none()
                    .fill(theme.card_bg)
                    .stroke(Stroke::new(1.0_f32, theme.border))
                    .rounding(Rounding::same(AppTheme::RADIUS_CARD))
                    .shadow(egui::epaint::Shadow {
                        offset: Vec2::new(0.0, 12.0),
                        blur: 28.0,
                        spread: 0.0,
                        color: theme.shadow_color,
                    })
                    .inner_margin(Margin::symmetric(22.0_f32, 18.0_f32))
                    .show(ui, |ui| {
                        ui.set_min_size(Vec2::new(card_w - 44.0, card_h - 36.0));
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new(if lang == Language::Chinese {
                                    "训练已暂停"
                                } else {
                                    "Session Paused"
                                })
                                .font(medium_font(AppTheme::TYPE_SUBTITLE))
                                .color(theme.text_primary),
                            );
                            ui.add_space(6.0_f32);
                            ui.label(
                                RichText::new(if lang == Language::Chinese {
                                    "按 Space 恢复，或按 Esc 放弃本次训练"
                                } else {
                                    "Press Space to resume, or Esc to cancel"
                                })
                                .size(13.0_f32)
                                .color(theme.text_secondary),
                            );
                            ui.add_space(18.0_f32);

                            ui.horizontal(|ui| {
                                let inner_w = ui.available_width();
                                let btn_w = ((inner_w - 10.0) / 2.0).max(80.0);

                                let resume_lbl = if lang == Language::Chinese {
                                    "恢复训练"
                                } else {
                                    "Resume"
                                };
                                if fluent_primary_button(
                                    ui,
                                    theme,
                                    resume_lbl,
                                    Vec2::new(btn_w, 34.0_f32),
                                )
                                .clicked()
                                {
                                    interaction.resume_clicked = true;
                                }

                                let cancel_lbl = if lang == Language::Chinese {
                                    "结束本局"
                                } else {
                                    "Cancel"
                                };
                                if fluent_secondary_button(
                                    ui,
                                    theme,
                                    cancel_lbl,
                                    Vec2::new(btn_w, 34.0_f32),
                                )
                                .clicked()
                                {
                                    interaction.cancel_clicked = true;
                                }
                            });
                        });
                    });
            });
        }
        SessionState::Finished => {
            if let Some(outcome) = &session.outcome {
                let ease = finish_t * finish_t * (3.0 - 2.0 * finish_t);
                painter.rect_filled(rect, outer_rounding, scale_alpha(theme.overlay_scrim, ease));

                let overall = outcome.score.overall_percent();
                let d_prime = outcome.score.overall_d_prime();
                let crit_c = outcome.score.overall_criterion_c();
                let next_n_label = I18n::decoupled_n_summary(
                    lang,
                    &session.active_modalities,
                    &outcome.adjustment.next_modality_n,
                    outcome.next_n,
                );

                let (decision_text, decision_color) = match outcome.decision {
                    ProgressionDecision::Advance => (
                        if lang == Language::Chinese {
                            format!("晋升至 {}", next_n_label)
                        } else {
                            format!("Promoted to {}", next_n_label)
                        },
                        theme.accent_success,
                    ),
                    ProgressionDecision::Maintain => {
                        let msg = if !session.progression_config.auto_progression {
                            if lang == Language::Chinese {
                                format!("手动模式 · 保持 {}", next_n_label)
                            } else {
                                format!("Manual Mode · Stay at {}", next_n_label)
                            }
                        } else if outcome.adjustment.plateau_intervention {
                            if lang == Language::Chinese {
                                format!(
                                    "瓶颈微调 · 节奏 {:.1}s · 诱饵 {:.0}%",
                                    outcome.adjustment.next_isi_secs,
                                    outcome.adjustment.next_lure_chance * 100.0
                                )
                            } else {
                                format!(
                                    "Micro-Adapt · {:.1}s ISI · {:.0}% Lures",
                                    outcome.adjustment.next_isi_secs,
                                    outcome.adjustment.next_lure_chance * 100.0
                                )
                            }
                        } else if outcome.next_strikes > 0 {
                            if lang == Language::Chinese {
                                format!(
                                    "维持 {}（缓冲 {}/{}）",
                                    next_n_label,
                                    outcome.next_strikes,
                                    session.progression_config.fallback_strikes_required
                                )
                            } else {
                                format!(
                                    "Maintain {} (Strike {}/{})",
                                    next_n_label,
                                    outcome.next_strikes,
                                    session.progression_config.fallback_strikes_required
                                )
                            }
                        } else if lang == Language::Chinese {
                            format!("最佳挑战区 · 维持 {}", next_n_label)
                        } else {
                            format!("Sweet Spot · Maintain {}", next_n_label)
                        };
                        (msg, theme.square_active)
                    }
                    ProgressionDecision::Fallback => (
                        if lang == Language::Chinese {
                            format!("难度回调至 {}", next_n_label)
                        } else {
                            format!("Adjusted to {}", next_n_label)
                        },
                        theme.accent_warning,
                    ),
                };

                let card_w = (grid_dim * 0.90_f32).clamp(280.0, 460.0);
                let card_h = 316.0_f32.min(grid_dim - 16.0);
                let lift = (1.0 - ease) * 12.0;
                let overlay_rect = Rect::from_center_size(
                    Pos2::new(rect.center().x, rect.center().y + lift),
                    Vec2::new(card_w, card_h),
                );

                ui.allocate_new_ui(UiBuilder::new().max_rect(overlay_rect), |ui| {
                    Frame::none()
                        .fill(theme.card_bg)
                        .stroke(Stroke::new(1.0_f32, theme.border))
                        .rounding(Rounding::same(AppTheme::RADIUS_CARD))
                        .shadow(egui::epaint::Shadow {
                            offset: Vec2::new(0.0, 12.0),
                            blur: 28.0,
                            spread: 0.0,
                            color: theme.shadow_color,
                        })
                        .inner_margin(Margin::symmetric(20.0_f32, 16.0_f32))
                        .show(ui, |ui| {
                            ui.set_min_size(Vec2::new(card_w - 40.0, card_h - 32.0));
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new(if lang == Language::Chinese {
                                        "本场训练完成"
                                    } else {
                                        "Session Complete"
                                    })
                                    .font(medium_font(14.0_f32))
                                    .color(theme.text_secondary),
                                );
                                ui.add_space(2.0_f32);

                                let hero_text = if session.scoring_mode == ScoringMode::SignalDetection
                                {
                                    format!("d' {:.2}  ({:.0}%)", d_prime, overall)
                                } else {
                                    format!("{:.1}%  (d' {:.2})", overall, d_prime)
                                };
                                ui.label(
                                    RichText::new(hero_text)
                                        .font(medium_font(28.0_f32))
                                        .color(decision_color),
                                );
                                ui.add_space(4.0_f32);

                                // Research telemetry line: Criterion c, RT, Lure FA%
                                let mut telemetry = vec![format!(
                                    "{} {:+.2}",
                                    if lang == Language::Chinese { "按键倾向" } else { "Tendency" },
                                    crit_c
                                )];
                                if let Some(rt) = outcome.score.overall_mean_rt_ms() {
                                    telemetry.push(format!(
                                        "{} {:.0}ms",
                                        if lang == Language::Chinese { "反应" } else { "Speed" },
                                        rt
                                    ));
                                }
                                if let Some(lure_fa) = outcome.score.overall_lure_fa_percent() {
                                    let lbl = if lang == Language::Chinese {
                                        format!("混淆误按 {:.0}%", lure_fa)
                                    } else {
                                        format!("Distractor Error {:.0}%", lure_fa)
                                    };
                                    telemetry.push(lbl);
                                }
                                ui.label(
                                    RichText::new(telemetry.join("  ·  "))
                                        .monospace()
                                        .size(12.0_f32)
                                        .color(theme.text_muted),
                                );
                                ui.add_space(4.0_f32);

                                // Per-modality breakdown line
                                let breakdown: Vec<String> = session
                                    .active_modalities
                                    .iter()
                                    .map(|&m| {
                                        let m_name = if session.game_mode == GameMode::BindingDual {
                                            if lang == Language::Chinese {
                                                "绑定"
                                            } else {
                                                "Binding"
                                            }
                                        } else {
                                            I18n::modality_name(lang, m)
                                        };
                                        let m_n = session
                                            .modality_n
                                            .get(&m)
                                            .copied()
                                            .unwrap_or(session.n_level);
                                        let m_score = outcome.score.per_modality.get(&m);
                                        let pct = m_score
                                            .map_or(0.0, |s| s.score_percent(session.scoring_mode));
                                        let md = m_score.map_or(0.0, |s| s.d_prime());
                                        if session.is_decoupled() {
                                            format!("{}(N{}) d'{:.1}", m_name, m_n, md)
                                        } else {
                                            format!("{} {:.0}%", m_name, pct)
                                        }
                                    })
                                    .collect();
                                ui.label(
                                    RichText::new(breakdown.join("  ·  "))
                                        .size(12.5_f32)
                                        .color(theme.text_secondary),
                                );

                                ui.add_space(7.0_f32);

                                Frame::none()
                                    .fill(theme.card_elevated)
                                    .stroke(Stroke::new(1.0_f32, decision_color))
                                    .rounding(Rounding::same(6.0_f32))
                                    .inner_margin(Margin::symmetric(12.0_f32, 4.0_f32))
                                    .show(ui, |ui| {
                                        ui.label(
                                            RichText::new(decision_text)
                                                .font(medium_font(13.0_f32))
                                                .color(decision_color),
                                        );
                                    });

                                ui.add_space(6.0_f32);

                                // Actionable metacognitive diagnostic insight
                                let insight_text = I18n::session_insight_text(lang, outcome.insight);
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(insight_text)
                                            .size(12.0_f32)
                                            .color(theme.text_secondary),
                                    )
                                    .wrap(),
                                );

                                ui.add_space(10.0_f32);

                                let next_lbl = if lang == Language::Chinese {
                                    "开始下一场  [ Space ]"
                                } else {
                                    "Next Session  [ Space ]"
                                };
                                if fluent_primary_button(
                                    ui,
                                    theme,
                                    next_lbl,
                                    Vec2::new(210.0_f32, 34.0_f32),
                                )
                                .clicked()
                                {
                                    interaction.next_session_clicked = true;
                                }
                            });
                        });
                });
            }
        }
        _ => {}
    }

    interaction
}

/// Draws a crisp, resolution-independent vector stimulus inside `cell_rect`.
fn draw_vector_shape(
    painter: &egui::Painter,
    cell_rect: Rect,
    set: ShapeSet,
    shape_idx: u8,
    color: Color32,
) {
    let center = cell_rect.center();
    let r = cell_rect.width().min(cell_rect.height()) * 0.34_f32;
    let stroke_w = (r * 0.16_f32).clamp(2.5_f32, 7.0_f32);

    match set {
        ShapeSet::Polygons => match shape_idx % 8 {
            0 => {
                // Circle
                painter.circle_filled(center, r, color);
            }
            1 => {
                // Equilateral Triangle
                painter.add(egui::Shape::convex_polygon(
                    regular_polygon(center, r * 1.06, 3, -PI / 2.0),
                    color,
                    Stroke::NONE,
                ));
            }
            2 => {
                // Square
                let s = Rect::from_center_size(center, Vec2::splat(r * 1.62));
                painter.rect_filled(s, Rounding::same(r * 0.14), color);
            }
            3 => {
                // Diamond
                painter.add(egui::Shape::convex_polygon(
                    regular_polygon(center, r * 1.08, 4, -PI / 2.0),
                    color,
                    Stroke::NONE,
                ));
            }
            4 => {
                // Pentagon
                painter.add(egui::Shape::convex_polygon(
                    regular_polygon(center, r * 1.04, 5, -PI / 2.0),
                    color,
                    Stroke::NONE,
                ));
            }
            5 => {
                // Hexagon
                painter.add(egui::Shape::convex_polygon(
                    regular_polygon(center, r * 1.04, 6, 0.0),
                    color,
                    Stroke::NONE,
                ));
            }
            6 => {
                // 5-Point Star (convex inner pentagon + 5 point triangles)
                let inner_r = r * 0.44;
                let inner = regular_polygon(center, inner_r, 5, -PI / 2.0 + PI / 5.0);
                let outer = regular_polygon(center, r * 1.10, 5, -PI / 2.0);
                painter.add(egui::Shape::convex_polygon(inner.clone(), color, Stroke::NONE));
                for i in 0..5 {
                    let prev = inner[(i + 4) % 5];
                    let curr = inner[i];
                    painter.add(egui::Shape::convex_polygon(
                        vec![outer[i], curr, prev],
                        color,
                        Stroke::NONE,
                    ));
                }
            }
            _ => {
                // Plus / Cross
                let arm_l = r * 1.85;
                let arm_t = r * 0.62;
                let round = Rounding::same(r * 0.14);
                painter.rect_filled(
                    Rect::from_center_size(center, Vec2::new(arm_l, arm_t)),
                    round,
                    color,
                );
                painter.rect_filled(
                    Rect::from_center_size(center, Vec2::new(arm_t, arm_l)),
                    round,
                    color,
                );
            }
        },
        ShapeSet::Polyominoes => {
            // 8 distinct tetromino / pentomino silhouettes on a crisp mini grid
            let cells: &[(i32, i32)] = match shape_idx % 8 {
                0 => &[(0, -1), (0, 0), (0, 1), (0, 2)],              // I-bar
                1 => &[(-1, 0), (0, 0), (1, 0), (0, -1)],             // T
                2 => &[(-1, -1), (-1, 0), (-1, 1), (0, 1)],           // L
                3 => &[(-1, -1), (0, -1), (0, 0), (1, 0)],            // Z
                4 => &[(0, -1), (1, -1), (-1, 0), (0, 0)],            // S
                5 => &[(0, -1), (-1, 0), (0, 0), (1, 0), (0, 1)],     // Plus
                6 => &[(-1, -1), (-1, 0), (0, 0), (1, 0), (1, -1)],   // U
                _ => &[(-1, -1), (0, -1), (0, 0), (0, 1), (1, 1)],    // W-step
            };
            let min_x = cells.iter().map(|c| c.0).min().unwrap_or(0) as f32;
            let max_x = cells.iter().map(|c| c.0).max().unwrap_or(0) as f32;
            let min_y = cells.iter().map(|c| c.1).min().unwrap_or(0) as f32;
            let max_y = cells.iter().map(|c| c.1).max().unwrap_or(0) as f32;
            let cx_off = (min_x + max_x) * 0.5;
            let cy_off = (min_y + max_y) * 0.5;
            let unit = r * 0.52;
            let gap = unit * 0.12;
            let block = unit - gap;
            let rounding = Rounding::same(block * 0.18);

            for &(gx, gy) in cells {
                let bx = center.x + (gx as f32 - cx_off) * unit;
                let by = center.y + (gy as f32 - cy_off) * unit;
                painter.rect_filled(
                    Rect::from_center_size(Pos2::new(bx, by), Vec2::splat(block)),
                    rounding,
                    color,
                );
            }
        }
        ShapeSet::Symbols => match shape_idx % 8 {
            0 => {
                // Hollow Ring
                painter.circle_stroke(center, r * 0.85, Stroke::new(stroke_w * 1.4, color));
            }
            1 => {
                // Hollow Square Frame
                let s = Rect::from_center_size(center, Vec2::splat(r * 1.56));
                painter.rect_stroke(s, Rounding::same(r * 0.14), Stroke::new(stroke_w * 1.4, color));
            }
            2 => {
                // Diagonal X
                let d = r * 0.78;
                let st = Stroke::new(stroke_w * 1.5, color);
                painter.line_segment(
                    [Pos2::new(center.x - d, center.y - d), Pos2::new(center.x + d, center.y + d)],
                    st,
                );
                painter.line_segment(
                    [Pos2::new(center.x + d, center.y - d), Pos2::new(center.x - d, center.y + d)],
                    st,
                );
            }
            3 => {
                // Upward Arrow
                let shaft = Rect::from_center_size(
                    Pos2::new(center.x, center.y + r * 0.34),
                    Vec2::new(r * 0.46, r * 0.96),
                );
                painter.rect_filled(shaft, Rounding::same(r * 0.1), color);
                painter.add(egui::Shape::convex_polygon(
                    vec![
                        Pos2::new(center.x, center.y - r * 0.96),
                        Pos2::new(center.x + r * 0.84, center.y - r * 0.04),
                        Pos2::new(center.x - r * 0.84, center.y - r * 0.04),
                    ],
                    color,
                    Stroke::NONE,
                ));
            }
            4 => {
                // Hourglass
                let w = r * 0.84;
                let h = r * 0.90;
                painter.add(egui::Shape::convex_polygon(
                    vec![
                        Pos2::new(center.x - w, center.y - h),
                        Pos2::new(center.x + w, center.y - h),
                        center,
                    ],
                    color,
                    Stroke::NONE,
                ));
                painter.add(egui::Shape::convex_polygon(
                    vec![
                        center,
                        Pos2::new(center.x + w, center.y + h),
                        Pos2::new(center.x - w, center.y + h),
                    ],
                    color,
                    Stroke::NONE,
                ));
            }
            5 => {
                // Three Parallel Bars
                let bar_w = r * 1.70;
                let bar_h = r * 0.32;
                let step = r * 0.64;
                let round = Rounding::same(bar_h * 0.4);
                for dy in [-step, 0.0, step] {
                    painter.rect_filled(
                        Rect::from_center_size(
                            Pos2::new(center.x, center.y + dy),
                            Vec2::new(bar_w, bar_h),
                        ),
                        round,
                        color,
                    );
                }
            }
            6 => {
                // Bullseye Target
                painter.circle_stroke(center, r * 0.88, Stroke::new(stroke_w * 1.2, color));
                painter.circle_filled(center, r * 0.38, color);
            }
            _ => {
                // Four-Leaf Clover
                let offset = r * 0.44;
                let leaf_r = r * 0.46;
                for (dx, dy) in [(-offset, 0.0), (offset, 0.0), (0.0, -offset), (0.0, offset)] {
                    painter.circle_filled(Pos2::new(center.x + dx, center.y + dy), leaf_r, color);
                }
            }
        },
    }
}

fn regular_polygon(center: Pos2, radius: f32, sides: usize, start_angle: f32) -> Vec<Pos2> {
    (0..sides)
        .map(|i| {
            let angle = start_angle + (i as f32) * (2.0 * PI / sides as f32);
            Pos2::new(center.x + radius * angle.cos(), center.y + radius * angle.sin())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grid_dimension_fits_without_scrolling() {
        let dim_desktop = compute_grid_dim(Vec2::new(1020.0, 720.0), false);
        assert!((480.0..=540.0).contains(&dim_desktop));
        assert!(dim_desktop + 220.0 <= 720.0);

        let dim_min = compute_grid_dim(Vec2::new(760.0, 520.0), false);
        assert!((280.0..=320.0).contains(&dim_min));
        assert!(dim_min + 220.0 <= 520.0);

        let dim_focus = compute_grid_dim(Vec2::new(1020.0, 720.0), true);
        assert!(dim_focus > dim_desktop);
    }
}
