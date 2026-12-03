use eframe::egui::{
    Align, Align2, Button, Color32, Frame, Key, Layout, Margin, RichText, Rounding, ScrollArea,
    Stroke, TextEdit, Ui, Vec2, Window,
};

use crate::i18n::Language;
use super::fluent::{fluent_primary_button, fluent_secondary_button};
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
                            "用户档案管理",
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

                    // --- Active Profile Card ---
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
                                        .font(medium_font(20.0_f32))
                                        .color(theme.accent_primary),
                                );
                            });

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                Frame::none()
                                    .fill(if theme.is_dark {
                                        Color32::from_rgb(24, 46, 28)
                                    } else {
                                        Color32::from_rgb(223, 246, 221)
                                    })
                                    .stroke(Stroke::new(1.0_f32, theme.accent_success))
                                    .rounding(Rounding::same(6.0_f32))
                                    .inner_margin(Margin::symmetric(12.0_f32, 5.0_f32))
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

                    ui.add_space(12.0_f32);

                    // --- Saved Profiles List ---
                    theme.section_card(ui, page_w, |ui| {
                        ui.label(theme.subtitle_text(if lang == Language::Chinese {
                            "已保存的档案"
                        } else {
                            "Saved Profiles"
                        }));
                        ui.add_space(10.0_f32);

                        let inner_w = ui.available_width();
                        for username in available_users {
                            let is_current = username == active_username;

                            Frame::none()
                                .fill(if is_current {
                                    theme.accent_subtle_bg
                                } else {
                                    theme.card_elevated
                                })
                                .stroke(Stroke::new(
                                    1.0_f32,
                                    if is_current {
                                        theme.accent_primary
                                    } else {
                                        theme.border
                                    },
                                ))
                                .rounding(Rounding::same(6.0_f32))
                                .inner_margin(Margin::symmetric(14.0_f32, 10.0_f32))
                                .show(ui, |ui| {
                                    ui.set_width((inner_w - 28.0_f32).max(200.0_f32));
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(username)
                                                .font(medium_font(14.0_f32))
                                                .color(if is_current {
                                                    theme.accent_primary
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
                                                    .font(medium_font(13.0_f32))
                                                    .color(theme.accent_success),
                                                );
                                            } else {
                                                let del_lbl = if lang == Language::Chinese {
                                                    "删除"
                                                } else {
                                                    "Delete"
                                                };
                                                let del_btn = Button::new(
                                                    RichText::new(del_lbl)
                                                        .size(AppTheme::TYPE_BODY)
                                                        .color(theme.accent_danger),
                                                )
                                                .fill(theme.card_bg)
                                                .stroke(Stroke::new(1.0_f32, theme.accent_danger))
                                                .rounding(Rounding::same(6.0))
                                                .min_size(Vec2::new(68.0, 28.0));
                                                if ui.add(del_btn).clicked() {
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
                                                    Vec2::new(78.0, 28.0),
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

                            ui.add_space(6.0_f32);
                        }
                    });

                    ui.add_space(12.0_f32);

                    // --- Create New Profile ---
                    theme.section_card(ui, page_w, |ui| {
                        ui.label(theme.subtitle_text(if lang == Language::Chinese {
                            "新建档案"
                        } else {
                            "Create Profile"
                        }));
                        ui.add_space(4.0_f32);
                        ui.label(theme.caption_text(if lang == Language::Chinese {
                            "输入新用户名，系统将自动创建独立配置与训练记录"
                        } else {
                            "Enter a username to initialize an isolated configuration and stats file"
                        }));
                        ui.add_space(10.0_f32);

                        let mut submit = false;
                        ui.horizontal(|ui| {
                            let input_w = (ui.available_width() - 140.0_f32).max(180.0_f32);
                            let placeholder = if lang == Language::Chinese {
                                "输入用户名（例如 Alice）..."
                            } else {
                                "Enter username..."
                            };
                            let resp = ui.add(
                                TextEdit::singleline(&mut state.new_username_input)
                                    .hint_text(
                                        RichText::new(placeholder)
                                            .size(13.5_f32)
                                            .color(theme.text_muted),
                                    )
                                    .desired_width(input_w)
                                    .margin(Margin::symmetric(10.0_f32, 7.0_f32)),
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
                            ui.add_space(8.0_f32);
                            ui.label(
                                RichText::new(err)
                                    .size(13.0_f32)
                                    .color(theme.accent_danger),
                            );
                        }
                    });

                    ui.add_space(12.0_f32);

                    // --- Import / Export User Data ---
                    theme.section_card(ui, page_w, |ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(theme.subtitle_text(if lang == Language::Chinese {
                                    "用户数据导入与导出"
                                } else {
                                    "Import & Export User Data"
                                }));
                                ui.add_space(4.0_f32);
                                ui.label(theme.caption_text(if lang == Language::Chinese {
                                    "导出或导入当前活跃档案的完整数据（包含各模式进度、设置及历史训练记录）"
                                } else {
                                    "Export or import complete data for the active profile (progression, settings, and stats history)"
                                }));
                            });

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.spacing_mut().item_spacing.x = 8.0_f32;
                                let import_lbl = if lang == Language::Chinese {
                                    "导入用户数据"
                                } else {
                                    "Import User Data"
                                };
                                let export_lbl = if lang == Language::Chinese {
                                    "导出用户数据"
                                } else {
                                    "Export User Data"
                                };
                                if fluent_secondary_button(
                                    ui,
                                    theme,
                                    import_lbl,
                                    Vec2::new(0.0, 30.0),
                                )
                                .clicked()
                                {
                                    action = Some(ProfileScreenAction::ImportUserData);
                                }
                                if fluent_primary_button(
                                    ui,
                                    theme,
                                    export_lbl,
                                    Vec2::new(0.0, 30.0),
                                )
                                .clicked()
                                {
                                    action = Some(ProfileScreenAction::ExportUserData);
                                }
                            });
                        });

                        if let Some((is_err, msg)) = &state.data_status {
                            ui.add_space(8.0_f32);
                            ui.label(
                                RichText::new(msg).size(12.5_f32).color(if *is_err {
                                    theme.accent_danger
                                } else {
                                    theme.accent_success
                                }),
                            );
                        }
                    });

                    ui.add_space(28.0_f32);
                });
            });
        });

    // --- Delete Confirmation Dialog ---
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
                .fixed_size(Vec2::new(400.0, 0.0))
                .frame(
                    Frame::none()
                        .fill(theme.card_bg)
                        .stroke(Stroke::new(1.0_f32, theme.border))
                        .rounding(Rounding::same(10.0_f32))
                        .inner_margin(Margin::same(20.0_f32)),
                )
                .show(ui.ctx(), |ui| {
                    ui.label(theme.subtitle_text(if lang == Language::Chinese {
                        "确认删除档案"
                    } else {
                        "Confirm Delete Profile"
                    }));
                    ui.add_space(8.0_f32);
                    let msg = if lang == Language::Chinese {
                        format!(
                            "确定要永久删除档案「{}」吗？\n该档案的个人设置、训练进度与历史记录将被彻底删除且无法恢复。",
                            target_user
                        )
                    } else {
                        format!(
                            "Permanently delete profile \"{}\"?\nIts settings, progression, and training history will be erased and cannot be undone.",
                            target_user
                        )
                    };
                    ui.label(theme.body_text(msg));
                    ui.add_space(16.0_f32);

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0_f32;
                        let confirm_lbl = if lang == Language::Chinese {
                            "确认删除"
                        } else {
                            "Delete"
                        };
                        let confirm_btn = Button::new(
                            RichText::new(confirm_lbl)
                                .font(medium_font(AppTheme::TYPE_BODY))
                                .color(Color32::WHITE),
                        )
                        .fill(theme.accent_danger)
                        .stroke(Stroke::new(1.0_f32, theme.accent_danger))
                        .rounding(Rounding::same(6.0))
                        .min_size(Vec2::new(92.0, 32.0));
                        if ui.add(confirm_btn).clicked() {
                            state.pending_delete = None;
                            action = Some(ProfileScreenAction::DeleteUser(target_user));
                        }

                        let cancel_lbl = if lang == Language::Chinese {
                            "取消"
                        } else {
                            "Cancel"
                        };
                        if fluent_secondary_button(ui, theme, cancel_lbl, Vec2::new(80.0, 32.0))
                            .clicked()
                        {
                            state.pending_delete = None;
                        }
                    });
                });
        }
    }

    action
}
