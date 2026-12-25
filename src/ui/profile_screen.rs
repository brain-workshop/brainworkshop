use eframe::egui::{
    self, Align, Align2, Frame, Key, Layout, Margin, Pos2, Rect, RichText, Rounding, ScrollArea,
    Stroke, Ui, Vec2, Window,
};

use crate::i18n::Language;
use super::fluent::{
    fluent_danger_button, fluent_danger_outline_button, fluent_info_bar, fluent_primary_button,
    fluent_secondary_button, fluent_settings_group_header, fluent_text_box, scale_alpha,
};
use super::font::medium_font;
use super::theme::AppTheme;

#[derive(Default)]
pub struct ProfileScreenState {
    pub new_username_input: String,
    pub validation_error: Option<String>,
    pub pending_delete: Option<String>,
    pub data_status: Option<(bool, String)>,
}

pub enum ProfileScreenAction {
    SelectUser(String),
    CreateUser(String),
    DeleteUser(String),
    ExportUserData,
    ImportUserData,
}

pub fn render_profile_screen(
    ui: &mut Ui,
    theme: &AppTheme,
    lang: Language,
    active_username: &str,
    available_users: &[String],
    state: &mut ProfileScreenState,
    left_clearance: f32,
) -> Option<ProfileScreenAction> {
    let mut action = None;

    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_space(20.0_f32);

            let avail_w = ui.available_width();
            let side_pad = left_clearance.max(28.0_f32);
            let page_w = 820.0_f32.min(avail_w - side_pad * 2.0).max(400.0_f32);
            let pad_w = ((avail_w - page_w) * 0.5).max(side_pad);

            ui.horizontal(|ui| {
                ui.add_space(pad_w);
                ui.vertical(|ui| {
                    ui.set_width(page_w);

                    let (title, subtitle) = match lang {
                        Language::Chinese => (
                            "用户档案",
                            "每个档案拥有独立的模式进度、参数配置与专属历史记录文件",
                        ),
                        Language::English => (
                            "Profiles",
                            "Each profile maintains isolated progression, preferences, and stats history",
                        ),
                    };
                    ui.label(theme.title_text(title));
                    ui.add_space(2.0_f32);
                    ui.label(theme.caption_text(subtitle));
                    ui.add_space(16.0_f32);

                    // --- Active Profile Banner Card ---
                    theme.section_card(ui, page_w, |ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(theme.caption_text(if lang == Language::Chinese {
                                    "当前活跃档案"
                                } else {
                                    "Active Profile"
                                }));
                                ui.add_space(3.0_f32);
                                ui.label(
                                    RichText::new(active_username)
                                        .font(medium_font(AppTheme::TYPE_SUBTITLE))
                                        .color(theme.accent_text),
                                );
                            });

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                Frame::none()
                                    .fill(theme.success_subtle_bg)
                                    .stroke(Stroke::new(
                                        1.0_f32,
                                        scale_alpha(theme.accent_success, 0.45),
                                    ))
                                    .rounding(Rounding::same(AppTheme::RADIUS_CONTROL))
                                    .inner_margin(Margin::symmetric(10.0_f32, 4.0_f32))
                                    .show(ui, |ui| {
                                        ui.label(
                                            RichText::new(if lang == Language::Chinese {
                                                "● 使用中"
                                            } else {
                                                "● Active"
                                            })
                                            .font(medium_font(12.5_f32))
                                            .color(theme.accent_success),
                                        );
                                    });
                            });
                        });
                    });

                    // --- Saved Profiles List (WinUI 3 stacked SettingsCards with left accent indicator on active) ---
                    fluent_settings_group_header(
                        ui,
                        theme,
                        if lang == Language::Chinese {
                            "已保存的档案"
                        } else {
                            "Saved Profiles"
                        },
                    );

                    for username in available_users {
                        let is_current = username == active_username;
                        let card_resp = Frame::none()
                            .fill(theme.card_bg)
                            .stroke(Stroke::new(
                                1.0_f32,
                                if is_current {
                                    scale_alpha(theme.accent_primary, 0.5)
                                } else {
                                    theme.border
                                },
                            ))
                            .rounding(Rounding::same(AppTheme::RADIUS_SETTINGS_CARD))
                            .inner_margin(Margin::symmetric(16.0_f32, 11.0_f32))
                            .show(ui, |ui| {
                                ui.set_width((page_w - 32.0_f32).max(200.0_f32));
                                ui.horizontal(|ui| {
                                    ui.add_space(if is_current { 6.0 } else { 0.0 });
                                    ui.label(
                                        RichText::new(username)
                                            .font(if is_current {
                                                medium_font(AppTheme::TYPE_BODY)
                                            } else {
                                                egui::FontId::proportional(AppTheme::TYPE_BODY)
                                            })
                                            .color(if is_current {
                                                theme.accent_text
                                            } else {
                                                theme.text_primary
                                            }),
                                    );

                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if is_current {
                                            ui.label(
                                                RichText::new(if lang == Language::Chinese {
                                                    "当前档案"
                                                } else {
                                                    "In Use"
                                                })
                                                .font(medium_font(12.5_f32))
                                                .color(theme.accent_success),
                                            );
                                        } else {
                                            let del_lbl = if lang == Language::Chinese {
                                                "删除"
                                            } else {
                                                "Delete"
                                            };
                                            if fluent_danger_outline_button(
                                                ui,
                                                theme,
                                                del_lbl,
                                                Vec2::new(66.0, 28.0),
                                            )
                                            .clicked()
                                            {
                                                state.pending_delete = Some(username.clone());
                                            }

                                            ui.add_space(6.0_f32);

                                            let lbl = if lang == Language::Chinese {
                                                "切换"
                                            } else {
                                                "Switch"
                                            };
                                            if fluent_primary_button(
                                                ui,
                                                theme,
                                                lbl,
                                                Vec2::new(76.0, 28.0),
                                            )
                                            .clicked()
                                            {
                                                action = Some(ProfileScreenAction::SelectUser(
                                                    username.clone(),
                                                ));
                                            }
                                        }
                                    });
                                });
                            });

                        if is_current {
                            let r = card_resp.response.rect;
                            let pill = Rect::from_center_size(
                                Pos2::new(r.left() + 6.0, r.center().y),
                                Vec2::new(3.0, 18.0),
                            );
                            ui.painter().rect_filled(
                                pill,
                                Rounding::same(1.5),
                                theme.accent_primary,
                            );
                        }
                        ui.add_space(3.0_f32);
                    }

                    // --- Create New Profile ---
                    fluent_settings_group_header(
                        ui,
                        theme,
                        if lang == Language::Chinese {
                            "新建档案"
                        } else {
                            "Create Profile"
                        },
                    );

                    theme.settings_card_frame(ui, page_w, |ui| {
                        ui.label(theme.caption_text(if lang == Language::Chinese {
                            "输入新用户名，系统将自动创建独立配置与训练记录"
                        } else {
                            "Enter a username to initialize an isolated configuration and stats file"
                        }));
                        ui.add_space(10.0_f32);

                        let mut submit = false;
                        ui.horizontal(|ui| {
                            let input_w = (ui.available_width() - 134.0_f32).max(180.0_f32);
                            let placeholder = if lang == Language::Chinese {
                                "输入用户名（例如 Alice）..."
                            } else {
                                "Enter username..."
                            };
                            let resp = fluent_text_box(
                                ui,
                                theme,
                                &mut state.new_username_input,
                                placeholder,
                                input_w,
                            );
                            if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                                submit = true;
                            }

                            ui.add_space(8.0_f32);

                            let btn_lbl = if lang == Language::Chinese {
                                "创建并切换"
                            } else {
                                "Create"
                            };
                            if fluent_primary_button(ui, theme, btn_lbl, Vec2::new(112.0, 32.0))
                                .clicked()
                            {
                                submit = true;
                            }
                        });

                        if submit {
                            let trimmed = state.new_username_input.trim();
                            if trimmed.is_empty() {
                                state.validation_error = Some(if lang == Language::Chinese {
                                    "用户名不能为空".to_string()
                                } else {
                                    "Username cannot be empty".to_string()
                                });
                            } else if trimmed
                                .contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
                            {
                                state.validation_error = Some(if lang == Language::Chinese {
                                    "用户名不能包含 \\ / : * ? \" < > |".to_string()
                                } else {
                                    "Username contains invalid filename characters".to_string()
                                });
                            } else {
                                state.validation_error = None;
                                let new_name = trimmed.to_string();
                                state.new_username_input.clear();
                                action = Some(ProfileScreenAction::CreateUser(new_name));
                            }
                        }

                        if let Some(err) = &state.validation_error {
                            ui.add_space(10.0_f32);
                            fluent_info_bar(ui, theme, true, err);
                        }
                    });

                    // --- Backup & Restore ---
                    fluent_settings_group_header(
                        ui,
                        theme,
                        if lang == Language::Chinese {
                            "备份与迁移"
                        } else {
                            "Backup & Migration"
                        },
                    );

                    theme.settings_card_frame(ui, page_w, |ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                ui.label(theme.body_primary_text(if lang == Language::Chinese {
                                    "用户数据导入与导出"
                                } else {
                                    "Import & Export User Data"
                                }));
                                ui.label(theme.caption_text(if lang == Language::Chinese {
                                    "导出或导入当前活跃档案的完整数据（各模式进度、设置及历史训练记录）"
                                } else {
                                    "Export or import complete data for the active profile (progression, settings, and stats history)"
                                }));
                            });

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.spacing_mut().item_spacing.x = 8.0_f32;
                                let import_lbl = if lang == Language::Chinese {
                                    "导入数据"
                                } else {
                                    "Import"
                                };
                                let export_lbl = if lang == Language::Chinese {
                                    "导出数据"
                                } else {
                                    "Export"
                                };
                                if fluent_secondary_button(
                                    ui,
                                    theme,
                                    import_lbl,
                                    Vec2::new(82.0, 30.0),
                                )
                                .clicked()
                                {
                                    action = Some(ProfileScreenAction::ImportUserData);
                                }
                                if fluent_primary_button(
                                    ui,
                                    theme,
                                    export_lbl,
                                    Vec2::new(82.0, 30.0),
                                )
                                .clicked()
                                {
                                    action = Some(ProfileScreenAction::ExportUserData);
                                }
                            });
                        });

                        if let Some((is_err, msg)) = &state.data_status {
                            ui.add_space(10.0_f32);
                            fluent_info_bar(ui, theme, *is_err, msg);
                        }
                    });

                    ui.add_space(28.0_f32);
                });
            });
        });

    // --- Authentic Two-Zone WinUI 3 ContentDialog for Delete Confirmation ---
    if let Some(target_user) = state.pending_delete.clone() {
        if ui.input(|i| i.key_pressed(Key::Escape)) {
            state.pending_delete = None;
        } else {
            let screen_rect = ui.ctx().screen_rect();
            ui.painter()
                .rect_filled(screen_rect, Rounding::ZERO, theme.overlay_scrim);

            Window::new("profile_delete_confirm")
                .title_bar(false)
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .fixed_size(Vec2::new(420.0, 0.0))
                .frame(
                    Frame::none()
                        .fill(theme.card_bg)
                        .stroke(Stroke::new(1.0_f32, theme.border))
                        .rounding(Rounding::same(AppTheme::RADIUS_CARD))
                        .shadow(egui::epaint::Shadow {
                            offset: Vec2::new(0.0, 16.0),
                            blur: 32.0,
                            spread: 0.0,
                            color: theme.shadow_color,
                        })
                        .inner_margin(Margin::ZERO),
                )
                .show(ui.ctx(), |ui| {
                    // Upper Content Zone (24px padding)
                    Frame::none()
                        .inner_margin(Margin::same(24.0_f32))
                        .show(ui, |ui| {
                            ui.label(theme.subtitle_text(if lang == Language::Chinese {
                                "确认删除档案"
                            } else {
                                "Delete profile?"
                            }));
                            ui.add_space(10.0_f32);
                            let msg = if lang == Language::Chinese {
                                format!(
                                    "确定要永久删除档案「{}」吗？该档案的个人设置、训练进度与历史记录将被彻底清除且无法恢复。",
                                    target_user
                                )
                            } else {
                                format!(
                                    "Permanently delete profile \"{}\"? Its settings, progression, and training history will be erased and cannot be undone.",
                                    target_user
                                )
                            };
                            ui.label(theme.body_text(msg));
                        });

                    // Hairline divider between Content Zone and Action Footer
                    let div_r = ui.available_rect_before_wrap();
                    ui.painter().line_segment(
                        [
                            Pos2::new(div_r.left(), div_r.top()),
                            Pos2::new(div_r.right(), div_r.top()),
                        ],
                        Stroke::new(1.0_f32, theme.border_subtle),
                    );

                    // Lower Action Footer Bar (WinUI 3 ContentDialog standard footer)
                    Frame::none()
                        .fill(theme.shell_bg)
                        .rounding(Rounding {
                            nw: 0.0,
                            ne: 0.0,
                            sw: AppTheme::RADIUS_CARD,
                            se: AppTheme::RADIUS_CARD,
                        })
                        .inner_margin(Margin::symmetric(24.0_f32, 16.0_f32))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let gap = 8.0_f32;
                                let btn_w = (ui.available_width() - gap) * 0.5;
                                ui.spacing_mut().item_spacing.x = gap;

                                let confirm_lbl = if lang == Language::Chinese {
                                    "永久删除"
                                } else {
                                    "Delete"
                                };
                                if fluent_danger_button(
                                    ui,
                                    theme,
                                    confirm_lbl,
                                    Vec2::new(btn_w, 32.0),
                                )
                                .clicked()
                                {
                                    state.pending_delete = None;
                                    action = Some(ProfileScreenAction::DeleteUser(target_user));
                                }

                                let cancel_lbl = if lang == Language::Chinese {
                                    "取消"
                                } else {
                                    "Cancel"
                                };
                                if fluent_secondary_button(
                                    ui,
                                    theme,
                                    cancel_lbl,
                                    Vec2::new(btn_w, 32.0),
                                )
                                .clicked()
                                {
                                    state.pending_delete = None;
                                }
                            });
                        });
                });
        }
    }

    action
}
