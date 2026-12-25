use chrono::Local;
use eframe::egui::{
    Align, Color32, Frame, Layout, Margin, RichText, Rounding, ScrollArea, Stroke, Ui,
};
use egui_plot::{Legend, Line, Plot, PlotPoints, Points};

use crate::core::{GameMode, ModalityKind};
use crate::i18n::{I18n, Language};
use crate::storage::{
    aggregate_daily_progress, summarize_today, FatigueStatus, SessionStatRecord,
};
use super::fluent::{fluent_combo_box, fluent_segmented_control};
use super::font::medium_font;
use super::theme::AppTheme;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GraphViewMode {
    #[default]
    Daily,
    Sessions,
    Metrics,
}

#[derive(Debug, Clone)]
pub struct GraphScreenState {
    pub view_mode: GraphViewMode,
    pub mode_filter: GameMode,
}

impl Default for GraphScreenState {
    fn default() -> Self {
        Self {
            view_mode: GraphViewMode::Daily,
            mode_filter: GameMode::Dual,
        }
    }
}

pub fn render_graph_screen(
    ui: &mut Ui,
    theme: &AppTheme,
    lang: Language,
    records: &[SessionStatRecord],
    state: &mut GraphScreenState,
    left_clearance: f32,
) {
    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_space(18.0_f32);

            let avail_w = ui.available_width();
            let side_pad = left_clearance.max(24.0_f32);
            let page_w = 880.0_f32.min(avail_w - side_pad * 2.0).max(400.0_f32);
            let pad_w = ((avail_w - page_w) * 0.5).max(side_pad);

            ui.horizontal(|ui| {
                ui.add_space(pad_w);
                ui.vertical(|ui| {
                    ui.set_width(page_w);

                    // Header + Controls Row
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            let (title, subtitle) = match lang {
                                Language::Chinese => (
                                    "历史训练趋势",
                                    "按天统计训练进步，并查看记忆表现、反应速度与抗干扰能力变化",
                                ),
                                Language::English => (
                                    "Progress & Detailed Metrics",
                                    "Daily composite score (4:00 AM rollover), memory accuracy, reaction speed, and distractor resistance",
                                ),
                            };
                            ui.label(theme.title_text(title));
                            ui.add_space(2.0_f32);
                            ui.label(theme.caption_text(subtitle));
                        });

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let daily_lbl = if lang == Language::Chinese {
                                "按日进阶"
                            } else {
                                "Daily"
                            };
                            let sessions_lbl = if lang == Language::Chinese {
                                "单场明细"
                            } else {
                                "Sessions"
                            };
                            let metrics_lbl = if lang == Language::Chinese {
                                "详细指标"
                            } else {
                                "Metrics"
                            };

                            let seg_items = [
                                (GraphViewMode::Daily, daily_lbl),
                                (GraphViewMode::Sessions, sessions_lbl),
                                (GraphViewMode::Metrics, metrics_lbl),
                            ];
                            fluent_segmented_control(
                                ui,
                                theme,
                                "graph_view_segmented",
                                &seg_items,
                                &mut state.view_mode,
                                72.0,
                            );

                            ui.add_space(6.0_f32);

                            let mode_options = GameMode::ALL
                                .iter()
                                .map(|&m| (m, I18n::mode_name(lang, m)));
                            let combo_w = if lang == Language::Chinese {
                                158.0_f32
                            } else {
                                182.0_f32
                            };
                            fluent_combo_box(
                                ui,
                                theme,
                                "graph_mode_filter",
                                combo_w,
                                268.0_f32,
                                I18n::mode_display_name(lang, state.mode_filter),
                                &mut state.mode_filter,
                                mode_options,
                            );
                        });
                    });

                    ui.add_space(16.0_f32);

                    let filtered: Vec<&SessionStatRecord> = records
                        .iter()
                        .filter(|r| r.mode_number == state.mode_filter.mode_number())
                        .collect();

                    // KPI Strip (4 WinUI Fluent Metric Cards)
                    let today = summarize_today(records, Local::now());
                    let total_mode_sessions = filtered.len();
                    let peak_n = filtered.iter().map(|r| r.n_level).max().unwrap_or(0);
                    let avg_acc = if total_mode_sessions > 0 {
                        let sum: u32 = filtered.iter().map(|r| r.overall_percent).sum();
                        sum as f32 / total_mode_sessions as f32
                    } else {
                        0.0
                    };
                    let d_vals: Vec<f32> = filtered.iter().filter_map(|r| r.d_prime).collect();
                    let avg_d = if !d_vals.is_empty() {
                        Some(d_vals.iter().sum::<f32>() / d_vals.len() as f32)
                    } else {
                        None
                    };

                    ui.horizontal_top(|ui| {
                        let gap = 10.0_f32;
                        let card_w = (page_w - gap * 3.0) / 4.0;
                        ui.spacing_mut().item_spacing.x = gap;

                        let today_mins = today.total_seconds / 60;
                        let today_sub = match (lang, today.fatigue) {
                            (Language::Chinese, FatigueStatus::FatigueDetected) => {
                                format!("{} 分钟 · 建议休息", today_mins)
                            }
                            (Language::English, FatigueStatus::FatigueDetected) => {
                                format!("{} min · Fatigue", today_mins)
                            }
                            (Language::Chinese, FatigueStatus::RecommendedBreak) => {
                                format!("{} 分钟 · 达推荐量", today_mins)
                            }
                            (Language::English, FatigueStatus::RecommendedBreak) => {
                                format!("{} min · Rest Tip", today_mins)
                            }
                            (Language::Chinese, _) => format!("共 {} 分钟 · 状态良好", today_mins),
                            (Language::English, _) => format!("{} min · Fresh", today_mins),
                        };
                        let today_col = match today.fatigue {
                            FatigueStatus::FatigueDetected => theme.accent_warning,
                            _ => theme.accent_primary,
                        };
                        render_metric_card(
                            ui,
                            theme,
                            card_w,
                            if lang == Language::Chinese {
                                "今日完成"
                            } else {
                                "Today"
                            },
                            &format!("{}", today.sessions),
                            &today_sub,
                            today_col,
                        );
                        render_metric_card(
                            ui,
                            theme,
                            card_w,
                            if lang == Language::Chinese {
                                "当前模式场次"
                            } else {
                                "Mode Sessions"
                            },
                            &format!("{}", total_mode_sessions),
                            I18n::mode_display_name(lang, state.mode_filter),
                            theme.text_primary,
                        );
                        render_metric_card(
                            ui,
                            theme,
                            card_w,
                            if lang == Language::Chinese {
                                "最高阶数"
                            } else {
                                "Peak Level"
                            },
                            &if peak_n > 0 {
                                format!("N = {}", peak_n)
                            } else {
                                "—".to_string()
                            },
                            if lang == Language::Chinese {
                                "历史最高"
                            } else {
                                "Best N"
                            },
                            theme.accent_primary,
                        );
                        let (kpi4_lbl, kpi4_val, kpi4_sub) = if let Some(d) = avg_d {
                            (
                                if lang == Language::Chinese {
                                    "平均记忆表现"
                                } else {
                                    "Mean Memory Score"
                                },
                                format!("{:.2}", d),
                                if lang == Language::Chinese {
                                    format!("均分 {:.1}%", avg_acc)
                                } else {
                                    format!("Avg {:.1}%", avg_acc)
                                },
                            )
                        } else {
                            (
                                if lang == Language::Chinese {
                                    "平均得分"
                                } else {
                                    "Avg Score"
                                },
                                if total_mode_sessions > 0 {
                                    format!("{:.1}%", avg_acc)
                                } else {
                                    "—".to_string()
                                },
                                if lang == Language::Chinese {
                                    "全部记录"
                                } else {
                                    "All sessions"
                                }
                                .to_string(),
                            )
                        };
                        render_metric_card(
                            ui,
                            theme,
                            card_w,
                            kpi4_lbl,
                            &kpi4_val,
                            &kpi4_sub,
                            theme.accent_success,
                        );
                    });

                    ui.add_space(14.0_f32);

                    if filtered.is_empty() {
                        theme.section_card(ui, page_w, |ui| {
                            ui.add_space(28.0_f32);
                            ui.vertical_centered(|ui| {
                                let msg = match lang {
                                    Language::Chinese => format!(
                                        "当前模式（{}）暂无历史训练数据。\n完成一场该模式训练后将自动绘制进阶曲线。",
                                        I18n::mode_display_name(lang, state.mode_filter)
                                    ),
                                    Language::English => format!(
                                        "No recorded sessions yet for {}.\nComplete a session to plot your progression.",
                                        I18n::mode_display_name(lang, state.mode_filter)
                                    ),
                                };
                                ui.label(theme.body_text(msg));
                            });
                            ui.add_space(28.0_f32);
                        });
                        return;
                    }

                    match state.view_mode {
                        GraphViewMode::Daily => {
                            let daily = aggregate_daily_progress(records, Some(state.mode_filter));
                            theme.section_card(ui, page_w, |ui| {
                                if daily.is_empty() {
                                    ui.vertical_centered(|ui| {
                                        ui.add_space(24.0_f32);
                                        ui.label(theme.body_text(if lang == Language::Chinese {
                                            "仅有手动模式记录。请切换至「单场明细」查看，或在自动模式下完成训练。"
                                        } else {
                                            "Only manual-mode sessions recorded. Switch to Sessions view or complete a standard session."
                                        }));
                                        ui.add_space(24.0_f32);
                                    });
                                    return;
                                }

                                let dates: Vec<String> = daily
                                    .iter()
                                    .map(|p| p.date.format("%m-%d").to_string())
                                    .collect();

                                let mean_pts: Vec<[f64; 2]> = daily
                                    .iter()
                                    .enumerate()
                                    .map(|(i, p)| [i as f64 + 1.0, p.mean_score])
                                    .collect();
                                let max_pts: Vec<[f64; 2]> = daily
                                    .iter()
                                    .enumerate()
                                    .map(|(i, p)| [i as f64 + 1.0, p.max_score])
                                    .collect();

                                let dates_for_axis = dates.clone();
                                let mean_name = if lang == Language::Chinese {
                                    "每日均值 (Mean)"
                                } else {
                                    "Daily Mean"
                                };
                                let max_name = if lang == Language::Chinese {
                                    "每日最高 (Max)"
                                } else {
                                    "Daily Max"
                                };

                                Plot::new("daily_progress_plot")
                                    .legend(Legend::default())
                                    .height(370.0_f32)
                                    .x_axis_formatter(move |mark, _range| {
                                        let idx = mark.value.round() as isize - 1;
                                        if (mark.value - mark.value.round()).abs() < 0.01
                                            && idx >= 0
                                            && (idx as usize) < dates_for_axis.len()
                                        {
                                            dates_for_axis[idx as usize].clone()
                                        } else {
                                            String::new()
                                        }
                                    })
                                    .y_axis_label(if lang == Language::Chinese {
                                        "综合分 (N + 准确率)"
                                    } else {
                                        "Composite Score (N + Acc)"
                                    })
                                    .include_y(1.0)
                                    .show(ui, |plot_ui| {
                                        plot_ui.line(
                                            Line::new(PlotPoints::from(max_pts.clone()))
                                                .name(max_name)
                                                .color(theme.accent_warning)
                                                .width(2.0_f32),
                                        );
                                        plot_ui.points(
                                            Points::new(PlotPoints::from(max_pts))
                                                .color(theme.accent_warning)
                                                .radius(3.5_f32),
                                        );
                                        plot_ui.line(
                                            Line::new(PlotPoints::from(mean_pts.clone()))
                                                .name(mean_name)
                                                .color(theme.square_active)
                                                .width(2.5_f32),
                                        );
                                        plot_ui.points(
                                            Points::new(PlotPoints::from(mean_pts))
                                                .color(theme.square_active)
                                                .radius(4.0_f32),
                                        );
                                    });
                            });
                        }
                        GraphViewMode::Sessions => {
                            let recent_start = filtered.len().saturating_sub(60);
                            let slice = &filtered[recent_start..];
                            let link_id = ui.id().with("sessions_plot_link");

                            theme.section_card(ui, page_w, |ui| {
                                ui.label(theme.body_strong_text(if lang == Language::Chinese {
                                    "N-Back 阶数变化（最近 60 场）"
                                } else {
                                    "N-Back Level (Last 60 Sessions)"
                                }));
                                ui.add_space(6.0_f32);

                                let n_pts: PlotPoints = slice
                                    .iter()
                                    .enumerate()
                                    .map(|(i, r)| [(recent_start + i + 1) as f64, r.n_level as f64])
                                    .collect();

                                Plot::new("session_n_plot")
                                    .link_axis(link_id, true, false)
                                    .height(165.0_f32)
                                    .include_y(1.0)
                                    .y_axis_label("N")
                                    .show(ui, |plot_ui| {
                                        plot_ui.line(
                                            Line::new(n_pts)
                                                .name("N-Back")
                                                .color(theme.square_active)
                                                .width(2.2_f32),
                                        );
                                    });

                                ui.add_space(12.0_f32);

                                ui.label(theme.body_strong_text(if lang == Language::Chinese {
                                    "综合得分与各维度准确率 (%)"
                                } else {
                                    "Overall & Per-Modality Accuracy (%)"
                                }));
                                ui.add_space(6.0_f32);

                                let overall_pts: PlotPoints = slice
                                    .iter()
                                    .enumerate()
                                    .map(|(i, r)| {
                                        [(recent_start + i + 1) as f64, r.overall_percent as f64]
                                    })
                                    .collect();

                                let mods = state.mode_filter.modalities();

                                Plot::new("session_acc_plot")
                                    .link_axis(link_id, true, false)
                                    .legend(Legend::default())
                                    .height(210.0_f32)
                                    .include_y(0.0)
                                    .include_y(100.0)
                                    .y_axis_label("%")
                                    .x_axis_label(if lang == Language::Chinese {
                                        "场次序号"
                                    } else {
                                        "Session #"
                                    })
                                    .show(ui, |plot_ui| {
                                        plot_ui.line(
                                            Line::new(overall_pts)
                                                .name(if lang == Language::Chinese {
                                                    "综合"
                                                } else {
                                                    "Overall"
                                                })
                                                .color(theme.accent_success)
                                                .width(2.4_f32),
                                        );

                                        for &m in mods {
                                            let (col, pts): (Color32, PlotPoints) = match m {
                                                ModalityKind::Position => (
                                                    theme.square_active,
                                                    slice
                                                        .iter()
                                                        .enumerate()
                                                        .map(|(i, r)| {
                                                            [
                                                                (recent_start + i + 1) as f64,
                                                                r.position_percent as f64,
                                                            ]
                                                        })
                                                        .collect(),
                                                ),
                                                ModalityKind::Audio => (
                                                    theme.accent_warning,
                                                    slice
                                                        .iter()
                                                        .enumerate()
                                                        .map(|(i, r)| {
                                                            [
                                                                (recent_start + i + 1) as f64,
                                                                r.audio_percent as f64,
                                                            ]
                                                        })
                                                        .collect(),
                                                ),
                                                ModalityKind::Color => (
                                                    Color32::from_rgb(192, 132, 252),
                                                    slice
                                                        .iter()
                                                        .enumerate()
                                                        .map(|(i, r)| {
                                                            [
                                                                (recent_start + i + 1) as f64,
                                                                r.color_percent as f64,
                                                            ]
                                                        })
                                                        .collect(),
                                                ),
                                                ModalityKind::Image => (
                                                    Color32::from_rgb(244, 114, 182),
                                                    slice
                                                        .iter()
                                                        .enumerate()
                                                        .map(|(i, r)| {
                                                            [
                                                                (recent_start + i + 1) as f64,
                                                                r.image_percent as f64,
                                                            ]
                                                        })
                                                        .collect(),
                                                ),
                                            };

                                            plot_ui.line(
                                                Line::new(pts)
                                                    .name(I18n::modality_name(lang, m))
                                                    .color(col)
                                                    .width(1.5_f32),
                                            );
                                        }
                                    });
                            });
                        }
                        GraphViewMode::Metrics => {
                            let with_metrics: Vec<&SessionStatRecord> = filtered
                                .iter()
                                .copied()
                                .filter(|r| r.d_prime.is_some())
                                .collect();
                            let recent_start = with_metrics.len().saturating_sub(60);
                            let slice = &with_metrics[recent_start..];
                            let link_id = ui.id().with("metrics_plot_link");

                            theme.section_card(ui, page_w, |ui| {
                                if slice.is_empty() {
                                    ui.vertical_centered(|ui| {
                                        ui.add_space(26.0_f32);
                                        ui.label(theme.body_text(if lang == Language::Chinese {
                                            "暂无详细表现记录（旧版历史文件仅记录了得分百分比）。\n完成 1 场新训练后，这里会自动绘制记忆表现、反应速度与抗干扰曲线。"
                                        } else {
                                            "No detailed metrics recorded yet (legacy stats.txt only stores percentages).\nComplete 1 new session to plot memory score, reaction speed, and distractor resistance."
                                        }));
                                        ui.add_space(26.0_f32);
                                    });
                                    return;
                                }

                                ui.label(theme.body_strong_text(if lang == Language::Chinese {
                                    "记忆表现评分 (d') 与按键倾向 (c)（最近 60 场）"
                                } else {
                                    "Memory Score (d') & Press Tendency (c) (Last 60 Sessions)"
                                }));
                                ui.add_space(6.0_f32);

                                let d_pts: PlotPoints = slice
                                    .iter()
                                    .enumerate()
                                    .filter_map(|(i, r)| {
                                        r.d_prime.map(|d| [(recent_start + i + 1) as f64, d as f64])
                                    })
                                    .collect();
                                let c_pts: PlotPoints = slice
                                    .iter()
                                    .enumerate()
                                    .filter_map(|(i, r)| {
                                        r.criterion_c
                                             .map(|c| [(recent_start + i + 1) as f64, c as f64])
                                    })
                                    .collect();

                                Plot::new("metrics_sdt_plot")
                                    .link_axis(link_id, true, false)
                                    .legend(Legend::default())
                                    .height(185.0_f32)
                                    .include_y(0.0)
                                    .include_y(3.0)
                                    .y_axis_label(if lang == Language::Chinese { "指数" } else { "Score" })
                                    .show(ui, |plot_ui| {
                                        plot_ui.line(
                                            Line::new(d_pts)
                                                .name(if lang == Language::Chinese {
                                                    "记忆表现 d'"
                                                } else {
                                                    "Memory Score d'"
                                                })
                                                .color(theme.accent_primary)
                                                .width(2.4_f32),
                                        );
                                        plot_ui.line(
                                            Line::new(c_pts)
                                                .name(if lang == Language::Chinese {
                                                    "按键倾向 c"
                                                } else {
                                                    "Press Tendency c"
                                                })
                                                .color(theme.accent_warning)
                                                .width(1.6_f32),
                                        );
                                    });

                                ui.add_space(12.0_f32);

                                ui.label(theme.body_strong_text(if lang == Language::Chinese {
                                    "平均反应速度 (ms) 与混淆项误按率 (%)"
                                } else {
                                    "Mean Reaction Time (ms) & Distractor Error Rate (%)"
                                }));
                                ui.add_space(6.0_f32);

                                let rt_pts: PlotPoints = slice
                                    .iter()
                                    .enumerate()
                                    .filter_map(|(i, r)| {
                                        r.mean_rt_ms
                                            .map(|rt| [(recent_start + i + 1) as f64, rt as f64])
                                    })
                                    .collect();
                                let lure_pts: PlotPoints = slice
                                    .iter()
                                    .enumerate()
                                    .filter_map(|(i, r)| {
                                        r.lure_fa_percent
                                            .map(|l| [(recent_start + i + 1) as f64, l as f64])
                                    })
                                    .collect();

                                Plot::new("metrics_rt_lure_plot")
                                    .link_axis(link_id, true, false)
                                    .legend(Legend::default())
                                    .height(185.0_f32)
                                    .include_y(0.0)
                                    .x_axis_label(if lang == Language::Chinese {
                                        "场次序号"
                                    } else {
                                        "Session #"
                                    })
                                    .show(ui, |plot_ui| {
                                        plot_ui.line(
                                            Line::new(rt_pts)
                                                .name(if lang == Language::Chinese {
                                                    "平均反应时间 (ms)"
                                                } else {
                                                    "Mean RT (ms)"
                                                })
                                                .color(theme.accent_success)
                                                .width(2.0_f32),
                                        );
                                        plot_ui.line(
                                            Line::new(lure_pts)
                                                .name(if lang == Language::Chinese {
                                                    "混淆误按率 (%)"
                                                } else {
                                                    "Distractor Error (%)"
                                                })
                                                .color(theme.accent_danger)
                                                .width(2.0_f32),
                                        );
                                    });
                            });
                        }
                    }

                    ui.add_space(24.0_f32);
                });
            });
        });
}

fn render_metric_card(
    ui: &mut Ui,
    theme: &AppTheme,
    width: f32,
    label: &str,
    val: &str,
    sub: &str,
    val_color: Color32,
) {
    Frame::none()
        .fill(theme.card_bg)
        .stroke(Stroke::new(1.0_f32, theme.border))
        .rounding(Rounding::same(AppTheme::RADIUS_CARD))
        .inner_margin(Margin::symmetric(16.0_f32, 13.0_f32))
        .show(ui, |ui| {
            let inner_w = (width - 32.0_f32).max(80.0_f32);
            ui.set_width(inner_w);
            ui.set_min_height(78.0_f32);
            ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
                ui.label(theme.caption_text(label));
                ui.add_space(4.0_f32);
                ui.label(
                    RichText::new(val)
                        .font(medium_font(AppTheme::TYPE_KPI))
                        .color(val_color),
                );
                ui.add_space(3.0_f32);
                ui.label(theme.muted_caption_text(sub));
            });
        });
}
