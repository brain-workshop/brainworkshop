use std::path::PathBuf;
use std::time::Instant;
use eframe::egui::{
    Align, Button, Frame, Image, Key, Layout, Margin, RichText, Rounding, ScrollArea, Slider,
    Stroke, TextureHandle, Ui, Vec2,
};

use crate::audio::SoundPack;
use crate::core::{
    AdaptiveStrategy, GameMode, ModalityKind, ScoringMode, ShapeSet, TrialCountFormula,
};
use crate::i18n::{I18n, Language};
use crate::storage::{KeyBindings, ThemeMode, UserProfile};
use super::fluent::{
    ease_out_since, fluent_combo_box, fluent_pivot_bar, fluent_secondary_button,
    fluent_segment_button, fluent_toggle_switch, FluentIcon,
};
use super::font::medium_font;
use super::theme::AppTheme;

const LICENSE_TEXT: &str = include_str!("../../LICENSE.md");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsTab {
    #[default]
    General,
    Training,
    Shortcuts,
    About,
}

pub struct ConfigScreenState {
    pub active_tab: SettingsTab,
    pub tab_changed_at: Instant,
    /// If `Some(kind)`, the next pressed A-Z / 0-9 key rebinds that modality.
    pub listening_key: Option<ModalityKind>,
    /// Optional status feedback `(is_error, message)` for Export / Import / Reset actions.
    pub status_message: Option<(bool, String)>,
}

impl Default for ConfigScreenState {
    fn default() -> Self {
        Self {
            active_tab: SettingsTab::General,
            tab_changed_at: Instant::now(),
            listening_key: None,
            status_message: None,
        }
    }
}

#[derive(Default)]
pub struct ConfigScreenResult {
    pub modified: bool,
    pub rebuild_session: bool,
    pub preview_pack: Option<SoundPack>,
    pub export_config: bool,
    pub import_config: bool,
    pub reset_defaults: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn render_config_screen(
    ui: &mut Ui,
    theme: &AppTheme,
    lang: Language,
    profile: &mut UserProfile,
    available_packs: &[SoundPack],
    state: &mut ConfigScreenState,
    brain_texture: Option<&TextureHandle>,
    left_clearance: f32,
) -> ConfigScreenResult {
    let mut res = ConfigScreenResult::default();

    // Capture a key press when listening for a custom keybind
    if let Some(target_mod) = state.listening_key {
        let mut captured: Option<String> = None;
        let mut cancelled = false;
        ui.input(|i| {
            if i.key_pressed(Key::Escape) {
                cancelled = true;
            } else {
                for &key in rebindable_keys() {
                    if i.key_pressed(key) {
                        captured = Some(key_to_label(key).to_string());
                        break;
                    }
                }
            }
        });
        if cancelled {
            state.listening_key = None;
        } else if let Some(label) = captured {
            profile.key_bindings.set_key(target_mod, label);
            state.listening_key = None;
            res.modified = true;
        }
    }

    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let content_start_y = ui.cursor().top();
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
                            "设置",
                            "切换界面语言与主题、调整训练参数、配置快捷键并查阅软件许可证",
                        ),
                        Language::English => (
                            "Settings",
                            "Switch language and theme, configure training rules, bind keys, and view license",
                        ),
                    };
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(theme.title_text(title));
                            ui.add_space(2.0_f32);
                            ui.label(theme.caption_text(subtitle));
                        });

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 6.0_f32;
                            let (export_lbl, import_lbl, reset_lbl) = if lang == Language::Chinese {
                                ("导出配置", "导入配置", "重置默认配置")
                            } else {
                                ("Export Config", "Import Config", "Reset Defaults")
                            };

                            if fluent_secondary_button(ui, theme, reset_lbl, Vec2::new(0.0, 28.0))
                                .clicked()
                            {
                                res.reset_defaults = true;
                            }
                            if fluent_secondary_button(ui, theme, import_lbl, Vec2::new(0.0, 28.0))
                                .clicked()
                            {
                                res.import_config = true;
                            }
                            if fluent_secondary_button(ui, theme, export_lbl, Vec2::new(0.0, 28.0))
                                .clicked()
                            {
                                res.export_config = true;
                            }
                        });
                    });

                    if let Some((is_err, msg)) = &state.status_message {
                        ui.add_space(6.0_f32);
                        let color = if *is_err {
                            theme.accent_danger
                        } else {
                            theme.accent_success
                        };
                        ui.label(RichText::new(msg).size(12.5_f32).color(color));
                    }

                    ui.add_space(14.0_f32);

                    // WinUI 3 Pivot Sub-Navigation Bar
                    let tabs = if lang == Language::Chinese {
                        [
                            (SettingsTab::General, FluentIcon::Globe, "常规与外观"),
                            (SettingsTab::Training, FluentIcon::Sliders, "训练与计分"),
                            (SettingsTab::Shortcuts, FluentIcon::Keyboard, "快捷键"),
                            (SettingsTab::About, FluentIcon::Info, "关于与许可证"),
                        ]
                    } else {
                        [
                            (SettingsTab::General, FluentIcon::Globe, "General"),
                            (SettingsTab::Training, FluentIcon::Sliders, "Training"),
                            (SettingsTab::Shortcuts, FluentIcon::Keyboard, "Shortcuts"),
                            (SettingsTab::About, FluentIcon::Info, "About & License"),
                        ]
                    };

                    if fluent_pivot_bar(ui, theme, "settings_pivot", &tabs, &mut state.active_tab) {
                        state.listening_key = None;
                        state.tab_changed_at = Instant::now();
                    }

                    let tab_ease = ease_out_since(ui.ctx(), state.tab_changed_at, 0.16);
                    ui.add_space(6.0_f32 + (1.0 - tab_ease) * 8.0_f32);

                    match state.active_tab {
                        SettingsTab::General => {
                            render_general_tab(ui, theme, lang, profile, page_w, &mut res);
                        }
                        SettingsTab::Training => {
                            render_training_tab(
                                ui,
                                theme,
                                lang,
                                profile,
                                available_packs,
                                page_w,
                                &mut res,
                            );
                        }
                        SettingsTab::Shortcuts => {
                            render_shortcuts_tab(ui, theme, lang, profile, state, page_w, &mut res);
                        }
                        SettingsTab::About => {
                            render_about_license_tab(
                                ui,
                                theme,
                                lang,
                                brain_texture,
                                page_w,
                                content_start_y,
                            );
                        }
                    }

                    ui.add_space(if state.active_tab == SettingsTab::About {
                        12.0_f32
                    } else {
                        28.0_f32
                    });
                });
            });
        });

    res
}

fn render_general_tab(
    ui: &mut Ui,
    theme: &AppTheme,
    lang: Language,
    profile: &mut UserProfile,
    page_w: f32,
    res: &mut ConfigScreenResult,
) {
    // Card 1: Language (更改翻译) & Visual Theme
    theme.section_card(ui, page_w, |ui| {
        section_title(
            ui,
            theme,
            if lang == Language::Chinese {
                "语言与外观"
            } else {
                "Language & Appearance"
            },
        );

        // Language / Translation switcher
        setting_row(
            ui,
            theme,
            if lang == Language::Chinese {
                "界面语言"
            } else {
                "Interface Language"
            },
            if lang == Language::Chinese {
                "在简体中文与英文之间即时切换全界面翻译"
            } else {
                "Switch UI translation immediately between Simplified Chinese and English"
            },
            |ui| {
                let zh_active = Language::from_code(&profile.language) == Language::Chinese;
                let en_active = !zh_active;

                if fluent_segment_button(ui, theme, "English", en_active, 92.0) && !en_active {
                    profile.language = "en".to_string();
                    res.modified = true;
                }
                if fluent_segment_button(ui, theme, "简体中文", zh_active, 92.0) && !zh_active {
                    profile.language = "zh".to_string();
                    res.modified = true;
                }
            },
        );

        row_divider(ui, theme);

        // Theme switcher
        setting_row(
            ui,
            theme,
            if lang == Language::Chinese {
                "外观主题"
            } else {
                "App Theme"
            },
            if lang == Language::Chinese {
                "选择跟随系统、浅色或深色分层界面"
            } else {
                "Choose System, Light, or Dark layered surfaces"
            },
            |ui| {
                let (sys_lbl, light_lbl, dark_lbl) = if lang == Language::Chinese {
                    ("跟随系统", "浅色", "深色")
                } else {
                    ("System", "Light", "Dark")
                };

                if fluent_segment_button(
                    ui,
                    theme,
                    dark_lbl,
                    profile.theme_mode == ThemeMode::Dark,
                    72.0,
                ) && profile.theme_mode != ThemeMode::Dark
                {
                    profile.theme_mode = ThemeMode::Dark;
                    res.modified = true;
                }
                if fluent_segment_button(
                    ui,
                    theme,
                    light_lbl,
                    profile.theme_mode == ThemeMode::Light,
                    72.0,
                ) && profile.theme_mode != ThemeMode::Light
                {
                    profile.theme_mode = ThemeMode::Light;
                    res.modified = true;
                }
                if fluent_segment_button(
                    ui,
                    theme,
                    sys_lbl,
                    profile.theme_mode == ThemeMode::System,
                    88.0,
                ) && profile.theme_mode != ThemeMode::System
                {
                    profile.theme_mode = ThemeMode::System;
                    res.modified = true;
                }
            },
        );
    });

    ui.add_space(12.0_f32);

    // Card 2: Audio & General Feedback
    theme.section_card(ui, page_w, |ui| {
        section_title(
            ui,
            theme,
            if lang == Language::Chinese {
                "音效与提示"
            } else {
                "Audio & Prompts"
            },
        );

        let mut vol_pct = (profile.sound_volume * 100.0).round();
        setting_row(
            ui,
            theme,
            if lang == Language::Chinese {
                "音频音量"
            } else {
                "Audio Volume"
            },
            if lang == Language::Chinese {
                "语音刺激与升级提示音的输出音量"
            } else {
                "Playback volume for spoken cues and prompts"
            },
            |ui| {
                if ui
                    .add(
                        Slider::new(&mut vol_pct, 0.0..=100.0)
                            .step_by(1.0)
                            .suffix(" %"),
                    )
                    .changed()
                {
                    profile.sound_volume = vol_pct / 100.0;
                    res.modified = true;
                }
            },
        );

        row_divider(ui, theme);

        setting_row(
            ui,
            theme,
            if lang == Language::Chinese {
                "晋级掌声提示"
            } else {
                "Level-Up Applause"
            },
            if lang == Language::Chinese {
                "单场达标晋级时播放轻量掌声音效"
            } else {
                "Play applause sound upon advancing N-level"
            },
            |ui| {
                if fluent_toggle_switch(
                    ui,
                    theme,
                    lang,
                    "toggle_applause",
                    &mut profile.enable_applause,
                ) {
                    res.modified = true;
                }
            },
        );
    });
}

#[allow(clippy::too_many_arguments)]
fn render_training_tab(
    ui: &mut Ui,
    theme: &AppTheme,
    lang: Language,
    profile: &mut UserProfile,
    available_packs: &[SoundPack],
    page_w: f32,
    res: &mut ConfigScreenResult,
) {
    // Card 1: Mode & Stimulus Assets
    theme.section_card(ui, page_w, |ui| {
        section_title(
            ui,
            theme,
            if lang == Language::Chinese {
                "模式"
            } else {
                "Mode"
            },
        );

        setting_row(
            ui,
            theme,
            if lang == Language::Chinese {
                "训练模式"
            } else {
                "Game Mode"
            },
            if lang == Language::Chinese {
                "包含单维、双维、三/四维，以及对角变换、位置声音联合记忆等模式"
            } else {
                "Single/Dual/Triple/Quad plus Rule-Switching and Combined Binding modes"
            },
            |ui| {
                let options = GameMode::ALL
                    .iter()
                    .map(|&m| (m, I18n::mode_name(lang, m)));
                if fluent_combo_box(
                    ui,
                    theme,
                    "cfg_game_mode",
                    244.0_f32,
                    260.0_f32,
                    I18n::mode_name(lang, profile.game_mode),
                    &mut profile.game_mode,
                    options,
                ) {
                    res.modified = true;
                    res.rebuild_session = true;
                }
            },
        );

        row_divider(ui, theme);

        setting_row(
            ui,
            theme,
            if lang == Language::Chinese {
                "可变阶数 (Variable N-Back)"
            } else {
                "Variable N-Back"
            },
            if lang == Language::Chinese {
                "每步随机指定 1..N 之间的匹配步数并显示于中心格"
            } else {
                "Randomize lookback distance 1..N each trial, shown in the center cell"
            },
            |ui| {
                if fluent_toggle_switch(
                    ui,
                    theme,
                    lang,
                    "toggle_variable_nback",
                    &mut profile.variable_nback,
                ) {
                    res.modified = true;
                    res.rebuild_session = true;
                }
            },
        );

        row_divider(ui, theme);

        setting_row(
            ui,
            theme,
            if lang == Language::Chinese {
                "听觉音频包"
            } else {
                "Audio Sound Pack"
            },
            if lang == Language::Chinese {
                "每局从所选音频包随机抽取 8 个发音，保持 1/8 匹配概率"
            } else {
                "Samples 8 distinct clips per session for uniform 1/8 probability"
            },
            |ui| {
                let preview_lbl = if lang == Language::Chinese {
                    "试听"
                } else {
                    "Test"
                };
                if fluent_secondary_button(ui, theme, preview_lbl, Vec2::new(56.0, 28.0)).clicked()
                {
                    res.preview_pack = Some(profile.sound_pack);
                }

                let pack_options = available_packs
                    .iter()
                    .map(|&p| (p, I18n::sound_pack_name(lang, p)));
                if fluent_combo_box(
                    ui,
                    theme,
                    "cfg_sound_pack",
                    210.0_f32,
                    225.0_f32,
                    I18n::sound_pack_name(lang, profile.sound_pack),
                    &mut profile.sound_pack,
                    pack_options,
                ) {
                    res.modified = true;
                    res.rebuild_session = true;
                    res.preview_pack = Some(profile.sound_pack);
                }
            },
        );

        row_divider(ui, theme);

        setting_row(
            ui,
            theme,
            if lang == Language::Chinese {
                "矢量图形集 (Image 维度)"
            } else {
                "Vector Shape Set"
            },
            if lang == Language::Chinese {
                "用于图形 / 四重模式，矢量渲染任意缩放清晰锐利"
            } else {
                "Crisp resolution-independent vector shapes for Image and Quad modes"
            },
            |ui| {
                let shape_options = ShapeSet::ALL
                    .iter()
                    .map(|&s| (s, I18n::shape_set_name(lang, s)));
                if fluent_combo_box(
                    ui,
                    theme,
                    "cfg_shape_set",
                    210.0_f32,
                    220.0_f32,
                    I18n::shape_set_name(lang, profile.shape_set),
                    &mut profile.shape_set,
                    shape_options,
                ) {
                    res.modified = true;
                }
            },
        );

        row_divider(ui, theme);

        setting_row(
            ui,
            theme,
            if lang == Language::Chinese {
                "单场步数公式"
            } else {
                "Trials per Session"
            },
            if lang == Language::Chinese {
                "原版标准为 20 + N²，也可选择经典线性 20 + N"
            } else {
                "Original Brain Workshop uses 20 + N²; Jaeggi study uses 20 + N"
            },
            |ui| {
                let formula_options = [TrialCountFormula::Quadratic, TrialCountFormula::Linear]
                    .into_iter()
                    .map(|f| (f, I18n::trial_formula_name(lang, f)));
                if fluent_combo_box(
                    ui,
                    theme,
                    "cfg_trial_formula",
                    210.0_f32,
                    220.0_f32,
                    I18n::trial_formula_name(lang, profile.trial_count_formula),
                    &mut profile.trial_count_formula,
                    formula_options,
                ) {
                    res.modified = true;
                    res.rebuild_session = true;
                }
            },
        );
    });

    ui.add_space(12.0_f32);

    // Card 2: Scoring & Progression
    theme.section_card(ui, page_w, |ui| {
        section_title(
            ui,
            theme,
            if lang == Language::Chinese {
                "计分与智能调难度"
            } else {
                "Scoring & Difficulty Adaptation"
            },
        );

        let scoring_desc = match (lang, profile.scoring_mode) {
            (Language::Chinese, ScoringMode::SignalDetection) => {
                "综合命中率与误按率计算辨别力 d'，有效防乱按或蒙分虚高"
            }
            (Language::Chinese, ScoringMode::Standard) => {
                "经典公式 TP/(TP+FP+FN)，仅统计命中、漏按与误按（不计正确跳过）"
            }
            (Language::Chinese, ScoringMode::Jaeggi) => {
                "各维度按 (TP+TN)/总数 计分并取最低项（≥90% 升阶，<75% 立即降阶）"
            }
            (Language::English, ScoringMode::SignalDetection) => {
                "Computes d' from hits and false alarms to separate true memory from guessing"
            }
            (Language::English, ScoringMode::Standard) => {
                "Classic TP/(TP+FP+FN) scoring hits, misses, and false alarms (ignores silent skips)"
            }
            (Language::English, ScoringMode::Jaeggi) => {
                "Scores (TP+TN)/Total per sense and takes the minimum (≥90% up, <75% immediate down)"
            }
        };
        setting_row(
            ui,
            theme,
            if lang == Language::Chinese {
                "计分公式"
            } else {
                "Scoring Formula"
            },
            scoring_desc,
            |ui| {
                let scoring_options = [
                    ScoringMode::SignalDetection,
                    ScoringMode::Standard,
                    ScoringMode::Jaeggi,
                ]
                .into_iter()
                .map(|s| (s, I18n::scoring_mode_name(lang, s)));
                if fluent_combo_box(
                    ui,
                    theme,
                    "cfg_scoring_mode",
                    234.0_f32,
                    245.0_f32,
                    I18n::scoring_mode_name(lang, profile.scoring_mode),
                    &mut profile.scoring_mode,
                    scoring_options,
                ) {
                    res.modified = true;
                    res.rebuild_session = true;
                }
            },
        );

        row_divider(ui, theme);

        let adaptive_desc = match (lang, profile.adaptive_strategy) {
            (Language::Chinese, AdaptiveStrategy::MultiAxisAdaptive) => {
                "分开调节各维度阶数、出题快慢与干扰项，在约 85% 挑战区突破卡关期"
            }
            (Language::Chinese, AdaptiveStrategy::ClassicStaircase) => {
                "所有维度共用同一 N 阶数，仅依据单场总分达标情况整体升一阶或降一阶"
            }
            (Language::English, AdaptiveStrategy::MultiAxisAdaptive) => {
                "Adapts per-sense N, pacing, and distractors around the ~85% sweet spot"
            }
            (Language::English, AdaptiveStrategy::ClassicStaircase) => {
                "Shared N-level across all senses, stepping up or down solely by overall score"
            }
        };
        setting_row(
            ui,
            theme,
            if lang == Language::Chinese {
                "难度调节方式"
            } else {
                "Difficulty Adaptation"
            },
            adaptive_desc,
            |ui| {
                let strat_options = [
                    AdaptiveStrategy::MultiAxisAdaptive,
                    AdaptiveStrategy::ClassicStaircase,
                ]
                .into_iter()
                .map(|s| (s, I18n::adaptive_strategy_name(lang, s)));
                if fluent_combo_box(
                    ui,
                    theme,
                    "cfg_adaptive_strategy",
                    234.0_f32,
                    245.0_f32,
                    I18n::adaptive_strategy_name(lang, profile.adaptive_strategy),
                    &mut profile.adaptive_strategy,
                    strat_options,
                ) {
                    res.modified = true;
                    res.rebuild_session = true;
                }
            },
        );

        if profile.adaptive_strategy == AdaptiveStrategy::MultiAxisAdaptive {
            row_divider(ui, theme);

            setting_row(
                ui,
                theme,
                if lang == Language::Chinese {
                    "位置与声音分别调难度"
                } else {
                    "Independent Sense Levels"
                },
                if lang == Language::Chinese {
                    "位置和声音各自单独升降阶，防止其中一项太弱拖累另一项"
                } else {
                    "Scale each sense's N separately so a weaker sense doesn't hold back stronger ones"
                },
                |ui| {
                    if fluent_toggle_switch(
                        ui,
                        theme,
                        lang,
                        "toggle_decoupled_modalities",
                        &mut profile.decoupled_modalities,
                    ) {
                        res.modified = true;
                        res.rebuild_session = true;
                    }
                },
            );

            row_divider(ui, theme);

            setting_row(
                ui,
                theme,
                if lang == Language::Chinese {
                    "自动调节出题速度"
                } else {
                    "Auto Pacing Adjustment"
                },
                if lang == Language::Chinese {
                    "同一阶停滞较久时略微加快出题练反应，刚升阶时先放慢帮你适应"
                } else {
                    "Speed up slightly on plateaus and ease pacing briefly right after leveling up"
                },
                |ui| {
                    if fluent_toggle_switch(
                        ui,
                        theme,
                        lang,
                        "toggle_adaptive_isi",
                        &mut profile.adaptive_isi,
                    ) {
                        res.modified = true;
                        res.rebuild_session = true;
                    }
                },
            );

            row_divider(ui, theme);

            setting_row(
                ui,
                theme,
                if lang == Language::Chinese {
                    "智能干扰项调节"
                } else {
                    "Smart Distractor Scaling"
                },
                if lang == Language::Chinese {
                    "容易被“差一步”的混淆题骗到时，适当多练干扰分辨再升阶"
                } else {
                    "Adds extra near-miss practice when distractors cause frequent false presses"
                },
                |ui| {
                    if fluent_toggle_switch(
                        ui,
                        theme,
                        lang,
                        "toggle_adaptive_lures",
                        &mut profile.adaptive_lures,
                    ) {
                        res.modified = true;
                        res.rebuild_session = true;
                    }
                },
            );
        }

        row_divider(ui, theme);

        setting_row(
            ui,
            theme,
            if lang == Language::Chinese {
                "手动固定阶数模式 [M]"
            } else {
                "Manual Mode [M]"
            },
            if lang == Language::Chinese {
                "开启后自由指定练习阶数，不修改自动模式进阶进度"
            } else {
                "Practice at any chosen N-level without altering automatic progression"
            },
            |ui| {
                if fluent_toggle_switch(
                    ui,
                    theme,
                    lang,
                    "toggle_manual_mode",
                    &mut profile.manual_mode,
                ) {
                    if profile.manual_mode {
                        profile.manual_n = profile.mode_n(profile.game_mode);
                    }
                    res.modified = true;
                    res.rebuild_session = true;
                }
            },
        );

        row_divider(ui, theme);

        let mut cur_n = profile.effective_n();
        let n_title = if profile.manual_mode {
            if lang == Language::Chinese {
                "手动练习阶数"
            } else {
                "Manual N-Level"
            }
        } else if lang == Language::Chinese {
            "当前模式阶数"
        } else {
            "Current Mode N-Level"
        };
        setting_row(
            ui,
            theme,
            n_title,
            if lang == Language::Chinese {
                "调整当前模式的起始 N-Back 阶数（1 ~ 15）"
            } else {
                "Adjust N-Back level for the active mode (1 to 15)"
            },
            |ui| {
                if ui.add(Slider::new(&mut cur_n, 1..=15).suffix(" N")).changed() {
                    if profile.manual_mode {
                        profile.manual_n = cur_n;
                    } else {
                        profile.set_mode_progress(profile.game_mode, cur_n, 0);
                    }
                    res.modified = true;
                    res.rebuild_session = true;
                }
            },
        );

        if profile.scoring_mode == ScoringMode::SignalDetection {
            row_divider(ui, theme);

            setting_row(
                ui,
                theme,
                if lang == Language::Chinese {
                    "升阶达标线 (d')"
                } else {
                    "Level-Up Threshold (d')"
                },
                if lang == Language::Chinese {
                    "记忆表现达到此分数时自动升一阶（默认 2.2，约对应 85%–90% 稳定准确率）"
                } else {
                    "Performance score needed to raise difficulty (default 2.2, ~85-90% accuracy)"
                },
                |ui| {
                    if ui
                        .add(
                            Slider::new(&mut profile.d_prime_advance_threshold, 1.4..=3.2)
                                .step_by(0.1)
                                .suffix(" d'"),
                        )
                        .changed()
                    {
                        res.modified = true;
                        res.rebuild_session = true;
                    }
                },
            );

            row_divider(ui, theme);

            setting_row(
                ui,
                theme,
                if lang == Language::Chinese {
                    "降阶缓冲线 (d')"
                } else {
                    "Step-Down Threshold (d')"
                },
                if lang == Language::Chinese {
                    "表现低于此分数会记录一次，连续失误时自动退一阶减轻压力（默认 1.0）"
                } else {
                    "Performance score below which a step-down buffer strike is counted (default 1.0)"
                },
                |ui| {
                    if ui
                        .add(
                            Slider::new(&mut profile.d_prime_fallback_threshold, 0.3..=1.8)
                                .step_by(0.1)
                                .suffix(" d'"),
                        )
                        .changed()
                    {
                        res.modified = true;
                        res.rebuild_session = true;
                    }
                },
            );
        } else if profile.scoring_mode == ScoringMode::Standard {
            row_divider(ui, theme);

            setting_row(
                ui,
                theme,
                if lang == Language::Chinese {
                    "晋级阈值"
                } else {
                    "Advance Threshold"
                },
                if lang == Language::Chinese {
                    "综合得分达到或超过此阈值时晋升至 N+1（默认 80%）"
                } else {
                    "Score required to advance to N+1 (default 80%)"
                },
                |ui| {
                    if ui
                        .add(
                            Slider::new(&mut profile.advance_threshold, 60.0..=95.0)
                                .step_by(1.0)
                                .suffix(" %"),
                        )
                        .changed()
                    {
                        res.modified = true;
                        res.rebuild_session = true;
                    }
                },
            );

            row_divider(ui, theme);

            setting_row(
                ui,
                theme,
                if lang == Language::Chinese {
                    "降级阈值"
                } else {
                    "Fallback Threshold"
                },
                if lang == Language::Chinese {
                    "得分低于此阈值时计入一次降级保护（默认 50%）"
                } else {
                    "Score below which a fallback strike is counted (default 50%)"
                },
                |ui| {
                    if ui
                        .add(
                            Slider::new(&mut profile.fallback_threshold, 25.0..=65.0)
                                .step_by(1.0)
                                .suffix(" %"),
                        )
                        .changed()
                    {
                        res.modified = true;
                        res.rebuild_session = true;
                    }
                },
            );

            row_divider(ui, theme);

            let mut strikes_req = profile.fallback_strikes_required.clamp(1, 5);
            setting_row(
                ui,
                theme,
                if lang == Language::Chinese {
                    "降级保护场次 (3-Strikes)"
                } else {
                    "Fallback Strikes"
                },
                if lang == Language::Chinese {
                    "累计多少场低于降级阈值才触发 N-1（原版默认 3 场）"
                } else {
                    "Low-score sessions required before dropping to N-1 (default 3)"
                },
                |ui| {
                    if ui.add(Slider::new(&mut strikes_req, 1..=5)).changed() {
                        profile.fallback_strikes_required = strikes_req;
                        res.modified = true;
                        res.rebuild_session = true;
                    }
                },
            );
        }

        row_divider(ui, theme);

        let mut match_pct = (profile.force_match_chance * 100.0).round();
        setting_row(
            ui,
            theme,
            if lang == Language::Chinese {
                "强制匹配注入概率"
            } else {
                "Force Match Chance"
            },
            if lang == Language::Chinese {
                "在自然 12.5% 之外额外注入目标匹配的概率（原版默认 12.5%）"
            } else {
                "Extra forced target match rate on top of natural 12.5% (default 13%)"
            },
            |ui| {
                if ui
                    .add(
                        Slider::new(&mut match_pct, 0.0..=35.0)
                            .step_by(1.0)
                            .suffix(" %"),
                    )
                    .changed()
                {
                    profile.force_match_chance = match_pct / 100.0;
                    res.modified = true;
                    res.rebuild_session = true;
                }
            },
        );

        row_divider(ui, theme);

        let mut lure_pct = (profile.lure_chance * 100.0).round();
        setting_row(
            ui,
            theme,
            if lang == Language::Chinese {
                "干扰项概率 (Lure)"
            } else {
                "Interference (Lure)"
            },
            if lang == Language::Chinese {
                "生成与 N-1 / N+1 / 2N 步相同的干扰刺激以强化抗干扰能力"
            } else {
                "Rate of near-miss lures matching N-1, N+1, or 2N trials back"
            },
            |ui| {
                if ui
                    .add(
                        Slider::new(&mut lure_pct, 0.0..=50.0)
                            .step_by(1.0)
                            .suffix(" %"),
                    )
                    .changed()
                {
                    profile.lure_chance = lure_pct / 100.0;
                    profile.reset_adaptive_offsets(profile.game_mode);
                    res.modified = true;
                    res.rebuild_session = true;
                }
            },
        );
    });

    ui.add_space(12.0_f32);

    // Card 3: Timing & Feedback
    theme.section_card(ui, page_w, |ui| {
        section_title(
            ui,
            theme,
            if lang == Language::Chinese {
                "节奏与训练反馈"
            } else {
                "Timing & Feedback"
            },
        );

        setting_row(
            ui,
            theme,
            if lang == Language::Chinese {
                "基准单步间隔时长 (ISI)"
            } else {
                "Base Trial Interval (ISI)"
            },
            if lang == Language::Chinese {
                "每步基准时长（标准 3.0 秒；开启动态节奏压缩时会以此为上限自动微调）"
            } else {
                "Baseline duration per trial (standard: 3.0 s; upper bound for Adaptive ISI)"
            },
            |ui| {
                if ui
                    .add(
                        Slider::new(&mut profile.trial_duration_secs, 1.5..=5.0)
                            .step_by(0.1)
                            .suffix(" s"),
                    )
                    .changed()
                {
                    profile.reset_adaptive_offsets(profile.game_mode);
                    res.modified = true;
                    res.rebuild_session = true;
                }
            },
        );

        row_divider(ui, theme);

        setting_row(
            ui,
            theme,
            if lang == Language::Chinese {
                "随机微调间隔时间"
            } else {
                "Random Interval Jitter"
            },
            if lang == Language::Chinese {
                "每题间隔在 ±0.35 秒间随机浮动，防止靠固定节拍数数来取巧"
            } else {
                "Randomly varies trial spacing by ±0.35s to prevent rhythmic counting shortcuts"
            },
            |ui| {
                if fluent_toggle_switch(
                    ui,
                    theme,
                    lang,
                    "toggle_anti_chunking_jitter",
                    &mut profile.anti_chunking_jitter,
                ) {
                    res.modified = true;
                    res.rebuild_session = true;
                }
            },
        );

        row_divider(ui, theme);

        setting_row(
            ui,
            theme,
            if lang == Language::Chinese {
                "视觉高亮时长"
            } else {
                "Visual Flash Duration"
            },
            if lang == Language::Chinese {
                "单步中方块/图形保持亮起的时间（默认 0.5 秒）"
            } else {
                "How long visual stimulus remains visible (default 0.5 s)"
            },
            |ui| {
                if ui
                    .add(
                        Slider::new(&mut profile.stimulus_duration_secs, 0.2..=1.5)
                            .step_by(0.05)
                            .suffix(" s"),
                    )
                    .changed()
                {
                    res.modified = true;
                    res.rebuild_session = true;
                }
            },
        );

        row_divider(ui, theme);

        setting_row(
            ui,
            theme,
            if lang == Language::Chinese {
                "实时正误与漏报反馈"
            } else {
                "Live Correct/Missed Feedback"
            },
            if lang == Language::Chinese {
                "按键命中绿、误报红、单步结束漏报蓝；关闭可进行无干扰盲测"
            } else {
                "Color-code hits (green), false alarms (red), and missed targets (blue)"
            },
            |ui| {
                if fluent_toggle_switch(
                    ui,
                    theme,
                    lang,
                    "toggle_live_feedback",
                    &mut profile.show_live_feedback,
                ) {
                    res.modified = true;
                }
            },
        );

        row_divider(ui, theme);

        setting_row(
            ui,
            theme,
            if lang == Language::Chinese {
                "专注模式 [F8]"
            } else {
                "Focus Mode [F8]"
            },
            if lang == Language::Chinese {
                "训练运行中自动收起侧边导航栏与全部文字，仅保留 3×3 宫格（随时按 F8 切换）"
            } else {
                "Hide navigation sidebar and all text while running, keeping only the 3x3 grid"
            },
            |ui| {
                if fluent_toggle_switch(
                    ui,
                    theme,
                    lang,
                    "toggle_focus_mode",
                    &mut profile.hide_text_during_training,
                ) {
                    res.modified = true;
                }
            },
        );
    });
}

fn render_shortcuts_tab(
    ui: &mut Ui,
    theme: &AppTheme,
    lang: Language,
    profile: &mut UserProfile,
    state: &mut ConfigScreenState,
    page_w: f32,
    res: &mut ConfigScreenResult,
) {
    theme.section_card(ui, page_w, |ui| {
        ui.horizontal(|ui| {
            ui.label(theme.subtitle_text(if lang == Language::Chinese {
                "四维匹配按键绑定"
            } else {
                "Modality Key Bindings"
            }));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let reset_lbl = if lang == Language::Chinese {
                    "恢复默认键位"
                } else {
                    "Reset Keys"
                };
                if fluent_secondary_button(ui, theme, reset_lbl, Vec2::new(0.0, 28.0)).clicked() {
                    profile.key_bindings = KeyBindings::default();
                    state.listening_key = None;
                    res.modified = true;
                }
            });
        });
        ui.add_space(4.0_f32);
        ui.label(theme.caption_text(if lang == Language::Chinese {
            "点击任意维度按钮后按下新的字母或数字键即可重绑，按 Esc 取消"
        } else {
            "Click any modality button and press a key (A-Z, 0-9) to rebind; Esc cancels"
        }));
        ui.add_space(12.0_f32);

        ui.horizontal(|ui| {
            let inner_w = ui.available_width();
            let gap = 10.0_f32;
            let slot_w = ((inner_w - gap * 3.0) / 4.0).max(110.0_f32);
            ui.spacing_mut().item_spacing.x = gap;

            for kind in ModalityKind::ALL {
                let is_listening = state.listening_key == Some(kind);
                let mod_name = I18n::modality_name(lang, kind);
                let btn_text = if is_listening {
                    if lang == Language::Chinese {
                        format!("{} : 请按键...", mod_name)
                    } else {
                        format!("{} : Press key...", mod_name)
                    }
                } else {
                    format!("{}  [ {} ]", mod_name, profile.key_bindings.key_for(kind))
                };

                let btn = Button::new(
                    RichText::new(btn_text)
                        .font(if is_listening {
                            medium_font(AppTheme::TYPE_BODY)
                        } else {
                            eframe::egui::FontId::proportional(AppTheme::TYPE_BODY)
                        })
                        .color(if is_listening {
                            theme.accent_on_fill
                        } else {
                            theme.text_primary
                        }),
                )
                .fill(if is_listening {
                    theme.accent_primary
                } else {
                    theme.card_elevated
                })
                .stroke(Stroke::new(
                    1.0_f32,
                    if is_listening {
                        theme.accent_primary
                    } else {
                        theme.border
                    },
                ))
                .rounding(Rounding::same(6.0_f32))
                .min_size(Vec2::new(slot_w, 36.0_f32));

                if ui.add(btn).clicked() {
                    state.listening_key = if is_listening { None } else { Some(kind) };
                }
            }
        });

        row_divider(ui, theme);

        setting_row(
            ui,
            theme,
            if lang == Language::Chinese {
                "鼠标左右键盲按（1~2 维模式）"
            } else {
                "Mouse Click Matching (1-2 Modalities)"
            },
            if lang == Language::Chinese {
                "在宫格区点击左键/右键分别触发第 1 / 第 2 维度匹配"
            } else {
                "Left/right-click inside the grid to match first/second modality"
            },
            |ui| {
                if fluent_toggle_switch(
                    ui,
                    theme,
                    lang,
                    "toggle_mouse_input",
                    &mut profile.enable_mouse_input,
                ) {
                    res.modified = true;
                }
            },
        );
    });

    ui.add_space(12.0_f32);

    theme.section_card(ui, page_w, |ui| {
        section_title(
            ui,
            theme,
            if lang == Language::Chinese {
                "全局与导航快捷键"
            } else {
                "Global & Navigation Shortcuts"
            },
        );

        let items = if lang == Language::Chinese {
            [
                ("Ctrl + B", "展开 / 收起左侧导航栏"),
                ("Space", "开始训练 / 暂停 / 恢复"),
                ("F8", "切换专注模式（隐藏导航栏与周边文字）"),
                ("M / F1 / F2", "切换手动模式，并在手动模式下微调 N 阶数"),
                ("G / C / U / H", "快速切换 趋势 / 设置 / 档案 / 帮助 页面"),
                ("Esc", "训练中取消本局，或在子菜单返回训练页"),
            ]
        } else {
            [
                ("Ctrl + B", "Expand / Collapse left navigation pane"),
                ("Space", "Start / Pause / Resume session"),
                ("F8", "Toggle Focus Mode (hide sidebar & text while running)"),
                ("M / F1 / F2", "Toggle Manual Mode and step N down / up"),
                ("G / C / U / H", "Jump to Progress / Settings / Profile / Help"),
                ("Esc", "Cancel running session or return to Training"),
            ]
        };

        for (idx, (key_lbl, desc)) in items.iter().enumerate() {
            if idx > 0 {
                ui.add_space(6.0_f32);
            }
            ui.horizontal(|ui| {
                keycap(ui, theme, key_lbl);
                ui.add_space(8.0_f32);
                ui.label(theme.body_text(*desc));
            });
        }
    });
}

fn render_about_license_tab(
    ui: &mut Ui,
    theme: &AppTheme,
    lang: Language,
    brain_texture: Option<&TextureHandle>,
    page_w: f32,
    content_start_y: f32,
) {
    // Card 1: Software Identity, Version 1.0.0 & Acknowledgments
    theme.section_card(ui, page_w, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0_f32;
            if let Some(tex) = brain_texture {
                ui.add(
                    Image::new(tex)
                        .fit_to_exact_size(Vec2::splat(48.0))
                        .rounding(Rounding::same(8.0)),
                );
            }
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(theme.subtitle_text("Brain Workshop"));
                    ui.add_space(6.0_f32);
                    Frame::none()
                        .fill(theme.accent_subtle_bg)
                        .stroke(Stroke::new(1.0_f32, theme.accent_primary))
                        .rounding(Rounding::same(6.0_f32))
                        .inner_margin(Margin::symmetric(8.0_f32, 2.0_f32))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(I18n::version_label(lang))
                                    .font(medium_font(12.0_f32))
                                    .color(theme.accent_primary),
                            );
                        });
                });
                ui.add_space(3.0_f32);
                ui.label(theme.caption_text(if lang == Language::Chinese {
                    "融合前沿认知训练研究的原生 Rust 训练平台"
                } else {
                    "Native Rust working-memory training platform aligned with modern cognitive research"
                }));
            });
        });

        row_divider(ui, theme);

        ui.label(theme.body_strong_text(if lang == Language::Chinese {
            "开源致谢与科学依据"
        } else {
            "Acknowledgments & Scientific References"
        }));
        ui.add_space(6.0_f32);

        let credits = if lang == Language::Chinese {
            [
                "原版作者：Paul Hoskinson 与 Jonathan Toomim（Brain Workshop，2008–2011）",
                "Python 分支维护：Samantha McVey 与开源社区贡献者（2017–2025）",
                "奠基研究：Jaeggi, Buschkuehl, Jonides, & Perrig (PNAS, 2008) — 经典双重 N-Back 范式",
                "前沿参考：Cao et al. (2026)、Marticorena et al. (2025)、Mangan (JOSS, 2026)、Ritakallio & Laine (2024)",
            ]
        } else {
            [
                "Original Creators: Paul Hoskinson & Jonathan Toomim (Brain Workshop, 2008–2011)",
                "Python Maintainer: Samantha McVey & community contributors (2017–2025)",
                "Foundational Study: Jaeggi, Buschkuehl, Jonides, & Perrig (PNAS, 2008) — Adaptive Dual N-Back",
                "Research Basis: Cao et al. (2026), Marticorena et al. (2025), Mangan (JOSS, 2026), Ritakallio & Laine (2024)",
            ]
        };
        for line in credits {
            ui.label(theme.body_text(line));
            ui.add_space(2.0_f32);
        }
    });

    ui.add_space(12.0_f32);

    // Card 2: Full In-App License Viewer (GPL-2.0-or-later)
    theme.section_card(ui, page_w, |ui| {
        ui.horizontal(|ui| {
            ui.label(theme.subtitle_text(if lang == Language::Chinese {
                "开源许可证"
            } else {
                "Open-Source License"
            }));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(theme.caption_text("GPL-2.0-or-later"));
            });
        });
        ui.add_space(4.0_f32);
        ui.label(theme.body_text(if lang == Language::Chinese {
            "本软件依据 GNU 通用公共许可证 v2.0 或更高版本发布。"
        } else {
            "This software is released under the GNU General Public License v2.0 or later."
        }));
        ui.add_space(10.0_f32);
        ui.label(
            RichText::new(if lang == Language::Chinese {
                "许可证全文"
            } else {
                "Full License Text"
            })
            .font(medium_font(AppTheme::TYPE_BODY))
            .strong()
            .color(theme.text_secondary),
        );
        ui.add_space(8.0_f32);

        let used_above = (ui.cursor().top() - content_start_y).max(0.0_f32);
        let screen_h = ui.ctx().screen_rect().height();
        // Reserve Frame padding (24) + Card bottom pad (18) + tab bottom space (12) + safety margin (20)
        let license_box_h = (screen_h - used_above - 74.0_f32).clamp(80.0_f32, 165.0_f32);
        Frame::none()
            .fill(theme.grid_bg)
            .stroke(Stroke::new(1.0_f32, theme.border))
            .rounding(Rounding::same(6.0_f32))
            .inner_margin(Margin::same(12.0_f32))
            .show(ui, |ui| {
                ScrollArea::vertical()
                    .id_salt("settings_license_scroll")
                    .min_scrolled_height(license_box_h)
                    .max_height(license_box_h)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(LICENSE_TEXT)
                                .monospace()
                                .size(12.0_f32)
                                .color(theme.text_secondary),
                        );
                    });
            });
    });
}

fn section_title(ui: &mut Ui, theme: &AppTheme, text: &str) {
    ui.label(theme.subtitle_text(text));
    ui.add_space(10.0_f32);
}

fn row_divider(ui: &mut Ui, theme: &AppTheme) {
    ui.add_space(6.0_f32);
    let rect = ui.available_rect_before_wrap();
    let y = rect.top();
    ui.painter().line_segment(
        [
            eframe::egui::Pos2::new(rect.left(), y),
            eframe::egui::Pos2::new(rect.right(), y),
        ],
        Stroke::new(1.0_f32, theme.border_subtle),
    );
    ui.add_space(7.0_f32);
}

fn setting_row(
    ui: &mut Ui,
    theme: &AppTheme,
    title: &str,
    desc: &str,
    right_widget: impl FnOnce(&mut Ui),
) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(theme.body_strong_text(title));
            ui.label(theme.caption_text(desc));
        });
        ui.with_layout(Layout::right_to_left(Align::Center), right_widget);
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

/// Converts a stored key label (e.g. `"A"`, `"L"`, `"F"`, `"J"`) into an `egui::Key`.
pub fn parse_key_label(label: &str) -> Option<Key> {
    let up = label.trim().to_ascii_uppercase();
    rebindable_keys()
        .iter()
        .find(|&&key| key_to_label(key) == up)
        .copied()
}

fn rebindable_keys() -> &'static [Key] {
    &[
        Key::A, Key::B, Key::C, Key::D, Key::E, Key::F, Key::G, Key::H, Key::I, Key::J,
        Key::K, Key::L, Key::M, Key::N, Key::O, Key::P, Key::Q, Key::R, Key::S, Key::T,
        Key::U, Key::V, Key::W, Key::X, Key::Y, Key::Z, Key::Num0, Key::Num1, Key::Num2,
        Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7, Key::Num8, Key::Num9,
        Key::Semicolon,
    ]
}

fn key_to_label(key: Key) -> &'static str {
    match key {
        Key::A => "A", Key::B => "B", Key::C => "C", Key::D => "D", Key::E => "E",
        Key::F => "F", Key::G => "G", Key::H => "H", Key::I => "I", Key::J => "J",
        Key::K => "K", Key::L => "L", Key::M => "M", Key::N => "N", Key::O => "O",
        Key::P => "P", Key::Q => "Q", Key::R => "R", Key::S => "S", Key::T => "T",
        Key::U => "U", Key::V => "V", Key::W => "W", Key::X => "X", Key::Y => "Y",
        Key::Z => "Z", Key::Num0 => "0", Key::Num1 => "1", Key::Num2 => "2",
        Key::Num3 => "3", Key::Num4 => "4", Key::Num5 => "5", Key::Num6 => "6",
        Key::Num7 => "7", Key::Num8 => "8", Key::Num9 => "9", Key::Semicolon => ";",
        _ => "?",
    }
}

/// Opens a native file dialog to pick a destination `.json` path for exporting configuration.
pub fn pick_config_save_path(lang: Language, default_filename: &str) -> Option<PathBuf> {
    let title = if lang == Language::Chinese {
        "导出配置文件"
    } else {
        "Export Configuration"
    };
    win32_file_dialog(true, title, Some(default_filename))
}

/// Opens a native file dialog to pick a `.json` file for importing configuration.
pub fn pick_config_open_path(lang: Language) -> Option<PathBuf> {
    let title = if lang == Language::Chinese {
        "导入配置文件"
    } else {
        "Import Configuration"
    };
    win32_file_dialog(false, title, None)
}

/// Opens a native file dialog to pick a destination `.json` path for exporting user data.
pub fn pick_userdata_save_path(lang: Language, default_filename: &str) -> Option<PathBuf> {
    let title = if lang == Language::Chinese {
        "导出用户数据"
    } else {
        "Export User Data"
    };
    win32_file_dialog(true, title, Some(default_filename))
}

/// Opens a native file dialog to pick a `.json` file for importing user data.
pub fn pick_userdata_open_path(lang: Language) -> Option<PathBuf> {
    let title = if lang == Language::Chinese {
        "导入用户数据"
    } else {
        "Import User Data"
    };
    win32_file_dialog(false, title, None)
}

#[cfg(windows)]
fn win32_file_dialog(save: bool, title: &str, default_name: Option<&str>) -> Option<PathBuf> {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStringExt;

    #[repr(C)]
    struct OpenFileNameW {
        l_struct_size: u32,
        hwnd_owner: *mut c_void,
        h_instance: *mut c_void,
        lpstr_filter: *const u16,
        lpstr_custom_filter: *mut u16,
        n_max_cust_filter: u32,
        n_filter_index: u32,
        lpstr_file: *mut u16,
        n_max_file: u32,
        lpstr_file_title: *mut u16,
        n_max_file_title: u32,
        lpstr_initial_dir: *const u16,
        lpstr_title: *const u16,
        flags: u32,
        n_file_offset: u16,
        n_file_extension: u16,
        lpstr_def_ext: *const u16,
        l_cust_data: isize,
        lpfn_hook: *const c_void,
        lp_template_name: *const u16,
        pv_reserved: *mut c_void,
        dw_reserved: u32,
        flags_ex: u32,
    }

    #[link(name = "comdlg32")]
    extern "system" {
        fn GetOpenFileNameW(ofn: *mut OpenFileNameW) -> i32;
        fn GetSaveFileNameW(ofn: *mut OpenFileNameW) -> i32;
    }

    const OFN_OVERWRITEPROMPT: u32 = 0x0000_0002;
    const OFN_HIDEREADONLY: u32 = 0x0000_0004;
    const OFN_NOCHANGEDIR: u32 = 0x0000_0008;
    const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
    const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;

    let mut file_buf = vec![0u16; 1024];
    if let Some(name) = default_name {
        let encoded: Vec<u16> = name.encode_utf16().collect();
        let copy_len = encoded.len().min(file_buf.len() - 1);
        file_buf[..copy_len].copy_from_slice(&encoded[..copy_len]);
    }

    let filter: Vec<u16> = "JSON (*.json)\0*.json\0All Files (*.*)\0*.*\0\0"
        .encode_utf16()
        .collect();
    let title_w: Vec<u16> = title
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let def_ext: Vec<u16> = "json\0".encode_utf16().collect();

    let flags = if save {
        OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR | OFN_HIDEREADONLY
    } else {
        OFN_PATHMUSTEXIST | OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR | OFN_HIDEREADONLY
    };

    let mut ofn = OpenFileNameW {
        l_struct_size: std::mem::size_of::<OpenFileNameW>() as u32,
        hwnd_owner: std::ptr::null_mut(),
        h_instance: std::ptr::null_mut(),
        lpstr_filter: filter.as_ptr(),
        lpstr_custom_filter: std::ptr::null_mut(),
        n_max_cust_filter: 0,
        n_filter_index: 1,
        lpstr_file: file_buf.as_mut_ptr(),
        n_max_file: file_buf.len() as u32,
        lpstr_file_title: std::ptr::null_mut(),
        n_max_file_title: 0,
        lpstr_initial_dir: std::ptr::null(),
        lpstr_title: title_w.as_ptr(),
        flags,
        n_file_offset: 0,
        n_file_extension: 0,
        lpstr_def_ext: def_ext.as_ptr(),
        l_cust_data: 0,
        lpfn_hook: std::ptr::null(),
        lp_template_name: std::ptr::null(),
        pv_reserved: std::ptr::null_mut(),
        dw_reserved: 0,
        flags_ex: 0,
    };

    let ok = unsafe {
        if save {
            GetSaveFileNameW(&mut ofn)
        } else {
            GetOpenFileNameW(&mut ofn)
        }
    };
    if ok == 0 {
        return None;
    }
    let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
    Some(PathBuf::from(std::ffi::OsString::from_wide(&file_buf[..end])))
}

#[cfg(not(windows))]
fn win32_file_dialog(_save: bool, _title: &str, default_name: Option<&str>) -> Option<PathBuf> {
    Some(PathBuf::from(default_name.unwrap_or("brainworkshop-config.json")))
}
