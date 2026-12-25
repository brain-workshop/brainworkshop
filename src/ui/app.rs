use std::path::PathBuf;
use std::time::{Duration, Instant};
use chrono::Local;
use eframe::egui::{
    self, CentralPanel, Frame, Id, Image, Key, Margin, Pos2, Rect, RichText, Rounding, Stroke,
    TextureHandle, Ui, UiBuilder, Vec2,
};

use crate::audio::{AudioManager, SoundPack};
use crate::core::{
    outer_cell_index, ExecutiveRule, GameMode, GeneratorConfig, ModalityKind, ProgressionConfig,
    ProgressionDecision, Session, SessionState, Stimulus, CENTER_GRID_CELL,
};
use crate::i18n::{I18n, Language};
use crate::storage::{
    summarize_today, ProfileManager, SessionStatRecord, StatsStorage, ThemeMode, UserProfile,
};
use super::config_screen::{
    parse_key_label, pick_config_open_path, pick_config_save_path, pick_userdata_open_path,
    pick_userdata_save_path, render_config_screen, ConfigScreenState,
};
use super::fluent::{
    ease_out_since, fluent_icon_button, fluent_nav_item, load_brain_texture, scale_alpha,
    FluentIcon,
};
use super::font::medium_font;
use super::graph::{render_graph_screen, GraphScreenState};
use super::grid::{compute_grid_dim, render_grid_stage, GridRenderData};
use super::help_screen::render_help_screen;
use super::hud::{render_training_controls, render_training_header};
use super::profile_screen::{render_profile_screen, ProfileScreenAction, ProfileScreenState};
use super::theme::AppTheme;

const SIDEBAR_EXPANDED_WIDTH: f32 = 240.0;
const SIDEBAR_COMPACT_WIDTH: f32 = 48.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveScreen {
    Training,
    Graph,
    Config,
    Profile,
    Help,
}

pub struct BrainWorkshopApp {
    data_dir: PathBuf,
    screen: ActiveScreen,
    screen_changed_at: Instant,
    theme: AppTheme,
    applied_theme_mode: Option<ThemeMode>,
    applied_dark_theme: Option<bool>,
    last_theme_check: Instant,
    brain_texture: Option<TextureHandle>,
    profile_mgr: ProfileManager,
    profile: UserProfile,
    stats_storage: StatsStorage,
    cached_records: Vec<SessionStatRecord>,
    cached_profiles: Vec<String>,
    available_sound_packs: Vec<SoundPack>,
    audio: AudioManager,
    session: Session,
    last_tick: Instant,
    last_played_audio_trial: Option<usize>,
    graph_screen_state: GraphScreenState,
    config_screen_state: ConfigScreenState,
    profile_screen_state: ProfileScreenState,
}

impl BrainWorkshopApp {
    pub fn new(cc: &eframe::CreationContext<'_>, data_dir: PathBuf, res_dir: PathBuf) -> Self {
        crate::ui::font::configure_fonts(&cc.egui_ctx, &res_dir);
        let brain_texture = load_brain_texture(&cc.egui_ctx);

        let profile_mgr = ProfileManager::new(&data_dir);
        let profile = profile_mgr.load_active_profile();
        let cached_profiles = profile_mgr.list_profiles();

        let stats_storage = StatsStorage::new(&data_dir, &profile.stats_filename());
        let cached_records = stats_storage.load_records();

        let mut audio = AudioManager::new(&res_dir);
        audio.set_volume(profile.sound_volume);
        let available_sound_packs = audio.available_packs();
        audio.prepare_session_pool(profile.sound_pack);

        let is_dark = Self::resolve_is_dark(&cc.egui_ctx, profile.theme_mode);
        let theme = AppTheme::for_dark_mode(is_dark);
        cc.egui_ctx.style_mut(|style| theme.apply_to_style(style));
        cc.egui_ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(
            Self::viewport_theme(profile.theme_mode),
        ));

        let session = Self::create_session(&profile);
        let graph_screen_state = GraphScreenState {
            mode_filter: profile.game_mode,
            ..Default::default()
        };

        Self {
            data_dir,
            screen: ActiveScreen::Training,
            screen_changed_at: Instant::now() - Duration::from_secs(1),
            theme,
            applied_theme_mode: Some(profile.theme_mode),
            applied_dark_theme: Some(is_dark),
            last_theme_check: Instant::now(),
            brain_texture,
            profile_mgr,
            profile,
            stats_storage,
            cached_records,
            cached_profiles,
            available_sound_packs,
            audio,
            session,
            last_tick: Instant::now(),
            last_played_audio_trial: None,
            graph_screen_state,
            config_screen_state: ConfigScreenState::default(),
            profile_screen_state: ProfileScreenState::default(),
        }
    }

    fn create_session(profile: &UserProfile) -> Session {
        let effective_isi = profile.effective_trial_duration_secs(profile.game_mode);
        let effective_lure = profile.effective_lure_chance(profile.game_mode);
        let gen_config = GeneratorConfig {
            base_trials: profile.base_trials.max(5),
            trial_count_formula: profile.trial_count_formula,
            force_match_chance: profile.force_match_chance,
            lure_chance: effective_lure,
            variable_nback: profile.variable_nback,
            game_mode: profile.game_mode,
            base_trial_duration_ms: (effective_isi * 1000.0).round() as u32,
            isi_jitter_ms: if profile.anti_chunking_jitter { 350 } else { 0 },
            min_trial_duration_ms: ((profile.stimulus_duration_secs + 0.5) * 1000.0).round() as u32,
            ..Default::default()
        };

        let (adv, flb, strikes_req) = profile.effective_progression_rules();
        let prog_config = ProgressionConfig {
            strategy: profile.adaptive_strategy,
            advance_threshold: adv,
            fallback_threshold: flb,
            d_prime_advance_threshold: profile.d_prime_advance_threshold,
            d_prime_fallback_threshold: profile.d_prime_fallback_threshold,
            fallback_strikes_required: strikes_req,
            max_n: 15,
            min_n: 1,
            auto_progression: profile.auto_progression && !profile.manual_mode,
            decoupled_modalities: profile.decoupled_modalities,
            adaptive_isi: profile.adaptive_isi,
            adaptive_lures: profile.adaptive_lures,
            base_isi_secs: profile.trial_duration_secs,
            base_lure_chance: profile.lure_chance,
        };

        let effective_n = profile.effective_n();
        let modality_n = profile.effective_modality_n(profile.game_mode);
        let current_strikes = profile.mode_strikes(profile.game_mode);
        let plateau_count = profile.mode_plateau_count(profile.game_mode);

        Session::new_with_adaptive(
            profile.game_mode,
            effective_n,
            modality_n,
            current_strikes,
            plateau_count,
            profile.scoring_mode,
            gen_config,
            prog_config,
            Duration::from_secs_f32(effective_isi),
            Duration::from_secs_f32(profile.stimulus_duration_secs),
        )
    }

    fn reset_idle_session(&mut self) {
        self.audio.prepare_session_pool(self.profile.sound_pack);
        self.session = Self::create_session(&self.profile);
        self.last_played_audio_trial = None;
    }

    fn start_fresh_session(&mut self) {
        self.reset_idle_session();
        self.session.start();
    }

    fn navigate_to(&mut self, target: ActiveScreen) {
        if target != ActiveScreen::Training {
            self.session.pause_if_active();
        }
        if target == ActiveScreen::Graph {
            self.graph_screen_state.mode_filter = self.profile.game_mode;
        }
        if target != ActiveScreen::Config {
            self.config_screen_state.listening_key = None;
            self.config_screen_state.status_message = None;
        }
        if target != ActiveScreen::Profile {
            self.profile_screen_state.pending_delete = None;
            self.profile_screen_state.data_status = None;
        }
        if self.screen != target {
            self.screen = target;
            self.screen_changed_at = Instant::now();
        }
    }

    fn toggle_sidebar(&mut self) {
        self.profile.sidebar_expanded = !self.profile.sidebar_expanded;
        let _ = self.profile_mgr.save_profile(&self.profile);
    }

    fn switch_profile(&mut self, new_username: &str) {
        self.profile_mgr.set_active_username(new_username);
        self.profile = self.profile_mgr.load_active_profile();
        self.cached_profiles = self.profile_mgr.list_profiles();

        self.stats_storage = StatsStorage::new(&self.data_dir, &self.profile.stats_filename());
        self.cached_records = self.stats_storage.load_records();

        self.audio.set_volume(self.profile.sound_volume);
        self.audio.prepare_session_pool(self.profile.sound_pack);
        self.graph_screen_state.mode_filter = self.profile.game_mode;
        self.reset_idle_session();
    }

    fn on_session_finished(&mut self) {
        let Some(outcome) = self.session.outcome.clone() else {
            return;
        };

        let overall_percent = outcome.score.overall_percent().round() as u32;
        let mod_pct = |kind: ModalityKind| -> u32 {
            outcome
                .score
                .per_modality
                .get(&kind)
                .map_or(0, |s| s.score_percent(self.session.scoring_mode).round() as u32)
        };

        let pos_pct = mod_pct(ModalityKind::Position);
        let aud_pct = mod_pct(ModalityKind::Audio);
        let col_pct = mod_pct(ModalityKind::Color);
        let img_pct = mod_pct(ModalityKind::Image);

        self.profile.total_sessions += 1;
        let session_num = self.profile.total_sessions;
        let is_manual = !self.session.progression_config.auto_progression;
        let short_mode = self.session.game_mode.short_name(self.session.n_level);
        let trial_dur_secs = self.session.trial_duration.as_secs_f32();

        if let Ok(record) = self.stats_storage.append_record_with_metrics(
            Local::now(),
            &short_mode,
            overall_percent,
            self.session.game_mode.mode_number(),
            self.session.n_level as u32,
            &self.session.modality_n,
            (trial_dur_secs * 10.0).round() as u32,
            self.session.trials.len() as u32,
            is_manual,
            session_num,
            pos_pct,
            aud_pct,
            col_pct,
            img_pct,
            self.session.planned_duration_secs(),
            Some(outcome.score.overall_d_prime()),
            Some(outcome.score.overall_criterion_c()),
            outcome.score.overall_mean_rt_ms(),
            outcome.score.overall_lure_fa_percent(),
            Some(self.session.lure_chance),
        ) {
            self.cached_records.push(record);
        }

        if !is_manual {
            self.profile
                .apply_adaptive_adjustment(self.session.game_mode, &outcome.adjustment);
        }
        let _ = self.profile_mgr.save_profile(&self.profile);

        if outcome.decision == ProgressionDecision::Advance && self.profile.enable_applause {
            self.audio.play_applause();
        }
    }

    fn handle_space_action(&mut self) {
        match self.session.state {
            SessionState::Idle => {
                self.audio.prepare_session_pool(self.profile.sound_pack);
                self.session.start();
                self.last_played_audio_trial = None;
            }
            SessionState::LeadIn => {
                self.reset_idle_session();
            }
            SessionState::Running | SessionState::Paused => {
                self.session.toggle_pause();
            }
            SessionState::Finished => {
                self.start_fresh_session();
            }
        }
    }

    fn build_grid_render_data(&self) -> GridRenderData {
        let visible = self.session.is_stimulus_visible();
        let trial = self.session.current_trial();

        let active_cell = if visible {
            if let Some(t) = trial {
                if let Some(Stimulus::Position(pos)) = t.stimuli.get(&ModalityKind::Position) {
                    Some(outer_cell_index(*pos))
                } else if t.stimuli.contains_key(&ModalityKind::Color)
                    || t.stimuli.contains_key(&ModalityKind::Image)
                {
                    Some(CENTER_GRID_CELL)
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        };

        let color = if let Some(Stimulus::Color(c)) =
            trial.and_then(|t| t.stimuli.get(&ModalityKind::Color))
        {
            self.theme.stimulus_color(*c)
        } else {
            self.theme.square_active
        };

        let shape = trial
            .and_then(|t| t.stimuli.get(&ModalityKind::Image))
            .and_then(|s| match s {
                Stimulus::Image(idx) => Some((self.profile.shape_set, *idx)),
                _ => None,
            });

        let variable_n_display = if self.session.variable_nback
            && self.session.state == SessionState::Running
            && active_cell != Some(CENTER_GRID_CELL)
        {
            trial.and_then(|t| (t.lookback_n > 0).then_some(t.lookback_n))
        } else {
            None
        };

        let position_responded = trial.is_some_and(|t| t.has_user_response(ModalityKind::Position));
        let executive_rule = if self.session.game_mode == GameMode::ExecutiveDual
            && self.session.state == SessionState::Running
        {
            trial.map(|t| t.rule).unwrap_or(ExecutiveRule::Direct)
        } else {
            ExecutiveRule::Direct
        };
        let is_binding_mode = self.session.game_mode == GameMode::BindingDual
            && self.session.state == SessionState::Running;

        GridRenderData {
            active_cell,
            color,
            shape,
            variable_n_display,
            executive_rule,
            is_binding_mode,
            position_responded,
        }
    }

    fn render_navigation_sidebar(
        &mut self,
        ui: &mut Ui,
        ctx: &egui::Context,
        lang: Language,
        panel_rect: Rect,
        expand_t: f32,
    ) {
        let mut clicked_nav: Option<ActiveScreen> = None;
        let mut clicked_toggle = false;
        let label_alpha = ((expand_t - 0.18) / 0.72).clamp(0.0, 1.0);

        ui.painter().rect_filled(panel_rect, Rounding::ZERO, self.theme.shell_bg);

        ui.allocate_new_ui(UiBuilder::new().max_rect(panel_rect), |ui| {
            ui.set_clip_rect(panel_rect);

            let mut active_item_rect: Option<Rect> = None;

            // 1. Top WinUI 3 GlobalNavButton (always centered on the 48px rail at x = 24px) + fading Brand
            Frame::none()
                .inner_margin(Margin {
                    left: 4.0,
                    right: 8.0,
                    top: 10.0,
                    bottom: 8.0,
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;

                        if fluent_icon_button(
                            ui,
                            &self.theme,
                            FluentIcon::PanelToggle,
                            I18n::sidebar_toggle_tip(lang, self.profile.sidebar_expanded),
                            "sidebar_toggle_btn",
                        )
                        .clicked()
                        {
                            clicked_toggle = true;
                        }

                        if label_alpha > 0.02 {
                            if let Some(tex) = &self.brain_texture {
                                ui.add(
                                    Image::new(tex)
                                        .fit_to_exact_size(Vec2::splat(20.0))
                                        .rounding(Rounding::same(4.0))
                                        .tint(egui::Color32::from_rgba_unmultiplied(
                                            255,
                                            255,
                                            255,
                                            (255.0 * label_alpha).round() as u8,
                                        )),
                                );
                            }

                            ui.label(
                                RichText::new("Brain Workshop")
                                    .font(medium_font(14.5))
                                    .color(scale_alpha(self.theme.text_primary, label_alpha)),
                            );
                        }
                    });
                });

            // 2. Primary Navigation Menu Items (icon center stays fixed at x = 24px across compact/expanded)
            let primary_items = [
                (
                    ActiveScreen::Training,
                    FluentIcon::Training,
                    I18n::nav_training(lang),
                    None,
                    "Esc",
                    "nav_training",
                ),
                (
                    ActiveScreen::Graph,
                    FluentIcon::Progress,
                    I18n::nav_graph(lang),
                    None,
                    "G",
                    "nav_graph",
                ),
                (
                    ActiveScreen::Profile,
                    FluentIcon::Profile,
                    I18n::nav_user(lang),
                    Some(self.profile.username.as_str()),
                    "U",
                    "nav_profile",
                ),
            ];

            Frame::none()
                .inner_margin(Margin::symmetric(4.0, 2.0))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 3.0;
                    for (target, icon, label, badge, shortcut, salt) in primary_items {
                        let is_active = self.screen == target;
                        let tip = format!("{} [{}]", label, shortcut);
                        let (resp, rect) = fluent_nav_item(
                            ui,
                            &self.theme,
                            icon,
                            label,
                            badge,
                            is_active,
                            label_alpha,
                            &tip,
                            salt,
                        );
                        if resp.clicked() {
                            clicked_nav = Some(target);
                        }
                        if is_active {
                            active_item_rect = Some(rect);
                        }
                    }
                });

            // 3. Bottom-Left Footer: Help + Settings + Version
            let footer_h = 120.0_f32;
            let footer_rect = Rect::from_min_max(
                Pos2::new(
                    panel_rect.left(),
                    (panel_rect.bottom() - footer_h).max(ui.cursor().top() + 8.0),
                ),
                panel_rect.max,
            );
            ui.allocate_new_ui(UiBuilder::new().max_rect(footer_rect), |ui| {
                ui.set_clip_rect(panel_rect);

                ui.painter().line_segment(
                    [
                        Pos2::new(footer_rect.left() + 10.0, footer_rect.top()),
                        Pos2::new(footer_rect.right() - 10.0, footer_rect.top()),
                    ],
                    Stroke::new(1.0_f32, self.theme.border_subtle),
                );

                Frame::none()
                    .inner_margin(Margin {
                        left: 4.0,
                        right: 4.0,
                        top: 8.0,
                        bottom: 10.0,
                    })
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;

                        let help_active = self.screen == ActiveScreen::Help;
                        let help_label = I18n::nav_help(lang);
                        let help_tip = format!("{} [H]", help_label);
                        let (resp, rect) = fluent_nav_item(
                            ui,
                            &self.theme,
                            FluentIcon::Help,
                            help_label,
                            None,
                            help_active,
                            label_alpha,
                            &help_tip,
                            "nav_help",
                        );
                        if resp.clicked() {
                            clicked_nav = Some(ActiveScreen::Help);
                        }
                        if help_active {
                            active_item_rect = Some(rect);
                        }

                        let settings_active = self.screen == ActiveScreen::Config;
                        let settings_label = I18n::nav_config(lang);
                        let settings_tip = format!("{} [C]", settings_label);
                        let (resp, rect) = fluent_nav_item(
                            ui,
                            &self.theme,
                            FluentIcon::Settings,
                            settings_label,
                            None,
                            settings_active,
                            label_alpha,
                            &settings_tip,
                            "nav_settings_footer",
                        );
                        if resp.clicked() {
                            clicked_nav = Some(ActiveScreen::Config);
                        }
                        if settings_active {
                            active_item_rect = Some(rect);
                        }

                        ui.add_space(6.0);
                        if label_alpha > 0.35 {
                            ui.horizontal(|ui| {
                                ui.add_space(12.0);
                                ui.label(
                                    RichText::new(I18n::version_label(lang))
                                        .size(AppTheme::TYPE_CAPTION)
                                        .color(scale_alpha(self.theme.text_muted, label_alpha)),
                                );
                            });
                        } else {
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new(env!("CARGO_PKG_VERSION"))
                                        .size(10.5)
                                        .color(self.theme.text_muted),
                                );
                            });
                        }
                    });
            });

            // 4. Smoothly gliding WinUI 3 vertical accent indicator pill (3x16px)
            if let Some(target_rect) = active_item_rect {
                let anim_y = ctx.animate_value_with_time(
                    Id::new("nav_active_pill_y"),
                    target_rect.center().y,
                    0.16,
                );
                let pill_rect = Rect::from_center_size(
                    Pos2::new(target_rect.left() + 1.5, anim_y),
                    Vec2::new(3.0, 16.0),
                );
                ui.painter().rect_filled(
                    pill_rect,
                    Rounding::same(1.5),
                    self.theme.accent_primary,
                );
            }
        });

        if clicked_toggle {
            self.toggle_sidebar();
        }
        if let Some(target) = clicked_nav {
            self.navigate_to(target);
        }
    }
}

impl eframe::App for BrainWorkshopApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        self.theme.background.to_normalized_gamma_f32()
    }
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_tick);
        self.last_tick = now;

        let lang = Language::from_code(&self.profile.language);

        // Apply Fluent theme, typography, and Windows titlebar dark/light sync ONLY on change
        let should_poll_system = self.profile.theme_mode == ThemeMode::System
            && self.last_theme_check.elapsed() >= Duration::from_secs(1);
        if self.applied_theme_mode != Some(self.profile.theme_mode) || should_poll_system {
            self.last_theme_check = now;
            let target_dark = Self::resolve_is_dark(ctx, self.profile.theme_mode);
            if self.applied_dark_theme != Some(target_dark) {
                self.theme = AppTheme::for_dark_mode(target_dark);
                ctx.style_mut(|style| self.theme.apply_to_style(style));
                self.applied_dark_theme = Some(target_dark);
            }
            if self.applied_theme_mode != Some(self.profile.theme_mode) {
                ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(Self::viewport_theme(
                    self.profile.theme_mode,
                )));
                self.applied_theme_mode = Some(self.profile.theme_mode);
            }
        }

        // Guard hotkeys when typing in TextEdit, listening for a custom keybind, or confirming delete
        let suppress_hotkeys = ctx.wants_keyboard_input()
            || self.config_screen_state.listening_key.is_some()
            || self.profile_screen_state.pending_delete.is_some();

        let mut toggle_space = false;
        let mut cancel_pressed = false;
        let mut toggle_manual = false;
        let mut toggle_focus = false;
        let mut toggle_sidebar_shortcut = false;
        let mut manual_n_delta: i32 = 0;
        let mut triggered_modalities: Vec<ModalityKind> = Vec::new();
        let mut nav_target: Option<ActiveScreen> = None;

        if !suppress_hotkeys {
            let pos_key = parse_key_label(&self.profile.key_bindings.position);
            let col_key = parse_key_label(&self.profile.key_bindings.color);
            let img_key = parse_key_label(&self.profile.key_bindings.image);
            let aud_key = parse_key_label(&self.profile.key_bindings.audio);
            let on_training = self.screen == ActiveScreen::Training;
            let running = self.session.state == SessionState::Running;
            let idle_like = !self.session.is_active();

            ctx.input(|i| {
                // Global Ctrl+B sidebar expand/collapse shortcut (Antigravity / VS Code style)
                if i.modifiers.command && i.key_pressed(Key::B) {
                    toggle_sidebar_shortcut = true;
                }

                if on_training && i.key_pressed(Key::Space) {
                    toggle_space = true;
                }
                if on_training && running {
                    if pos_key.is_some_and(|k| i.key_pressed(k)) {
                        triggered_modalities.push(ModalityKind::Position);
                    }
                    if col_key.is_some_and(|k| i.key_pressed(k)) {
                        triggered_modalities.push(ModalityKind::Color);
                    }
                    if img_key.is_some_and(|k| i.key_pressed(k)) {
                        triggered_modalities.push(ModalityKind::Image);
                    }
                    if aud_key.is_some_and(|k| i.key_pressed(k)) {
                        triggered_modalities.push(ModalityKind::Audio);
                    }
                }
                if on_training && i.key_pressed(Key::F8) {
                    toggle_focus = true;
                }
                if on_training && idle_like {
                    if i.key_pressed(Key::M) && !i.modifiers.command {
                        toggle_manual = true;
                    }
                    if self.profile.manual_mode {
                        if i.key_pressed(Key::F1) {
                            manual_n_delta = -1;
                        }
                        if i.key_pressed(Key::F2) {
                            manual_n_delta = 1;
                        }
                    }
                }

                // Navigation hotkeys (disabled while running or when Ctrl/Cmd modifier is held)
                if !running && !i.modifiers.command && !i.modifiers.alt {
                    if i.key_pressed(Key::G) {
                        nav_target = Some(if self.screen == ActiveScreen::Graph {
                            ActiveScreen::Training
                        } else {
                            ActiveScreen::Graph
                        });
                    }
                    if i.key_pressed(Key::C) {
                        nav_target = Some(if self.screen == ActiveScreen::Config {
                            ActiveScreen::Training
                        } else {
                            ActiveScreen::Config
                        });
                    }
                    if i.key_pressed(Key::U) {
                        nav_target = Some(if self.screen == ActiveScreen::Profile {
                            ActiveScreen::Training
                        } else {
                            ActiveScreen::Profile
                        });
                    }
                    if i.key_pressed(Key::H) {
                        nav_target = Some(if self.screen == ActiveScreen::Help {
                            ActiveScreen::Training
                        } else {
                            ActiveScreen::Help
                        });
                    }
                }

                if i.key_pressed(Key::Escape) {
                    if on_training && self.session.is_active() {
                        cancel_pressed = true;
                    } else if !on_training {
                        nav_target = Some(ActiveScreen::Training);
                    }
                }
            });
        }

        if toggle_sidebar_shortcut {
            self.toggle_sidebar();
        }
        if let Some(target) = nav_target {
            self.navigate_to(target);
        }
        if cancel_pressed {
            self.reset_idle_session();
        }
        if toggle_space {
            self.handle_space_action();
        }
        if toggle_focus {
            self.profile.hide_text_during_training = !self.profile.hide_text_during_training;
            let _ = self.profile_mgr.save_profile(&self.profile);
        }
        if toggle_manual {
            self.profile.manual_mode = !self.profile.manual_mode;
            if self.profile.manual_mode {
                self.profile.manual_n = self.profile.mode_n(self.profile.game_mode);
            }
            let _ = self.profile_mgr.save_profile(&self.profile);
            self.reset_idle_session();
        }
        if manual_n_delta != 0 && self.profile.manual_mode {
            let next_n = (self.profile.manual_n as i32 + manual_n_delta).clamp(1, 15) as usize;
            self.profile.manual_n = next_n;
            let _ = self.profile_mgr.save_profile(&self.profile);
            self.reset_idle_session();
        }
        for kind in triggered_modalities {
            self.session.record_response(kind);
        }

        // Advance session clock & schedule precision wakeups (zero idle busy-spinning!)
        match self.session.state {
            SessionState::LeadIn => {
                let entered_trial = self.session.tick(dt);
                if entered_trial && self.session.state == SessionState::Running {
                    self.play_current_trial_audio();
                }
                ctx.request_repaint_after(Duration::from_millis(33));
            }
            SessionState::Running => {
                let transitioned = self.session.tick(dt);
                if transitioned {
                    if self.session.state == SessionState::Finished {
                        self.on_session_finished();
                    } else if self.session.state == SessionState::Running {
                        self.play_current_trial_audio();
                    }
                } else {
                    self.play_current_trial_audio();
                }

                if let Some(delay) = self.session.next_event_delay() {
                    ctx.request_repaint_after(delay);
                }
            }
            _ => {}
        }

        // Focus Mode (F8) collapses all navigation chrome strictly during active Running trials.
        // Outside Focus Mode, collapsing shrinks the sidebar to a 56px WinUI Compact icon rail.
        let focus_hidden = self.screen == ActiveScreen::Training
            && self.profile.hide_text_during_training
            && self.session.state == SessionState::Running;

        let raw_expand = ctx.animate_bool_with_time(
            Id::new("fluent_sidebar_expanded"),
            self.profile.sidebar_expanded,
            0.20,
        );
        let smooth_expand = raw_expand * raw_expand * (3.0 - 2.0 * raw_expand);

        let raw_visible = ctx.animate_bool_with_time(
            Id::new("fluent_sidebar_visible"),
            !focus_hidden,
            0.18,
        );
        let smooth_visible = raw_visible * raw_visible * (3.0 - 2.0 * raw_visible);

        let base_w =
            SIDEBAR_COMPACT_WIDTH + (SIDEBAR_EXPANDED_WIDTH - SIDEBAR_COMPACT_WIDTH) * smooth_expand;
        let sidebar_w = base_w * smooth_visible;

        let page_ease = ease_out_since(ctx, self.screen_changed_at, 0.18);
        let page_slide_y = (1.0 - page_ease) * 10.0;

        // Authentic WinUI 3 NavigationView Shell:
        // Mica Base fills the entire window, while the elevated main content layer sits inset
        // with a crisp 8px top-left rounded corner and delicate hairline stroke (animating seamlessly to full-bleed in Focus Mode).
        CentralPanel::default()
            .frame(Frame::none().fill(self.theme.shell_bg).inner_margin(Margin::ZERO))
            .show(ctx, |ui| {
                let full_rect = ui.max_rect();
                let clamped_sidebar_w = sidebar_w.clamp(0.0, full_rect.width() * 0.5);
                let sidebar_rect = Rect::from_min_max(
                    full_rect.min,
                    Pos2::new(full_rect.left() + clamped_sidebar_w, full_rect.bottom()),
                );
                let top_mica_strip = 6.0 * smooth_visible;
                let content_rect = Rect::from_min_max(
                    Pos2::new(sidebar_rect.right(), full_rect.top() + top_mica_strip),
                    full_rect.max,
                );

                if clamped_sidebar_w > 0.5 {
                    self.render_navigation_sidebar(ui, ctx, lang, sidebar_rect, smooth_expand);
                }

                // Draw WinUI 3 rounded top-left Layer surface for main content
                let layer_radius = AppTheme::RADIUS_CARD * smooth_visible;
                let layer_rounding = Rounding {
                    nw: layer_radius,
                    ne: 0.0,
                    sw: 0.0,
                    se: 0.0,
                };
                // Extend +1px right/bottom so stroke only shows cleanly on top and left edges
                let layer_draw_rect = Rect::from_min_max(
                    content_rect.min,
                    Pos2::new(content_rect.right() + 1.0, content_rect.bottom() + 1.0),
                );
                ui.painter()
                    .rect_filled(layer_draw_rect, layer_rounding, self.theme.background);
                if smooth_visible > 0.02 {
                    ui.painter().rect_stroke(
                        layer_draw_rect,
                        layer_rounding,
                        Stroke::new(1.0_f32, scale_alpha(self.theme.layer_border, smooth_visible)),
                    );
                }

                ui.allocate_new_ui(UiBuilder::new().max_rect(content_rect), |ui| {
                    ui.set_clip_rect(content_rect);
                    ui.set_min_size(content_rect.size());

                    match self.screen {
                        ActiveScreen::Training => {
                            // ZERO ScrollArea — strictly locked single-screen layout!
                            let avail = ui.available_size();
                            let grid_dim = compute_grid_dim(avail, focus_hidden);
                            let header_w = (avail.x - 40.0_f32).min(860.0_f32).max(grid_dim);
                            let controls_w = (avail.x - 40.0_f32).min(680.0_f32).max(grid_dim);

                            let content_h = if focus_hidden {
                                grid_dim
                            } else {
                                46.0 + 18.0 + grid_dim + 26.0 + 46.0
                            };
                            let top_pad = ((avail.y - content_h) * 0.5).max(16.0_f32);

                            ui.add_space(top_pad);

                            if !focus_hidden {
                                let header_pad = ((avail.x - header_w) * 0.5).max(0.0_f32);
                                let today = summarize_today(&self.cached_records, Local::now());
                                let header_actions = ui
                                    .horizontal(|ui| {
                                        ui.add_space(header_pad);
                                        render_training_header(
                                            ui,
                                            &self.theme,
                                            lang,
                                            &mut self.profile,
                                            &self.session,
                                            today,
                                            header_w,
                                        )
                                    })
                                    .inner;

                                if header_actions.cancel_session {
                                    self.reset_idle_session();
                                }
                                if header_actions.mode_changed {
                                    let _ = self.profile_mgr.save_profile(&self.profile);
                                    self.reset_idle_session();
                                }
                                if header_actions.toggle_variable {
                                    self.profile.variable_nback = !self.profile.variable_nback;
                                    let _ = self.profile_mgr.save_profile(&self.profile);
                                    self.reset_idle_session();
                                }
                                if header_actions.toggle_manual {
                                    self.profile.manual_mode = !self.profile.manual_mode;
                                    if self.profile.manual_mode {
                                        self.profile.manual_n =
                                            self.profile.mode_n(self.profile.game_mode);
                                    }
                                    let _ = self.profile_mgr.save_profile(&self.profile);
                                    self.reset_idle_session();
                                }
                                if header_actions.adjust_manual_n != 0 {
                                    let next_n = (self.profile.manual_n as i32
                                        + header_actions.adjust_manual_n)
                                        .clamp(1, 15)
                                        as usize;
                                    self.profile.manual_n = next_n;
                                    let _ = self.profile_mgr.save_profile(&self.profile);
                                    self.reset_idle_session();
                                }

                                ui.add_space(18.0_f32);
                            }

                            let grid_pad = ((avail.x - grid_dim) * 0.5).max(0.0_f32);
                            let render_data = self.build_grid_render_data();
                            let allow_mouse = self.profile.enable_mouse_input
                                && self.session.active_modalities.len() <= 2;

                            let grid_interaction = ui
                                .horizontal(|ui| {
                                    ui.add_space(grid_pad);
                                    render_grid_stage(
                                        ui,
                                        &self.theme,
                                        lang,
                                        &self.session,
                                        &render_data,
                                        grid_dim,
                                        allow_mouse,
                                    )
                                })
                                .inner;

                            if grid_interaction.left_click {
                                if let Some(&first_mod) = self.session.active_modalities.first() {
                                    self.session.record_response(first_mod);
                                }
                            }
                            if grid_interaction.right_click {
                                if let Some(&second_mod) = self.session.active_modalities.get(1) {
                                    self.session.record_response(second_mod);
                                }
                            }
                            if grid_interaction.resume_clicked {
                                self.session.toggle_pause();
                            }
                            if grid_interaction.cancel_clicked {
                                self.reset_idle_session();
                            }
                            if grid_interaction.next_session_clicked {
                                self.start_fresh_session();
                            }

                            if !focus_hidden {
                                ui.add_space(26.0_f32);

                                let ctrl_actions = render_training_controls(
                                    ui,
                                    &self.theme,
                                    lang,
                                    &self.session,
                                    &self.profile.key_bindings,
                                    self.profile.show_live_feedback,
                                    controls_w,
                                );
                                if ctrl_actions.toggle_session {
                                    self.handle_space_action();
                                }
                                for kind in ctrl_actions.responses {
                                    self.session.record_response(kind);
                                }
                            }
                        }
                        ActiveScreen::Graph => {
                            ui.add_space(page_slide_y);
                            render_graph_screen(
                                ui,
                                &self.theme,
                                lang,
                                &self.cached_records,
                                &mut self.graph_screen_state,
                                0.0,
                            );
                        }
                        ActiveScreen::Config => {
                            ui.add_space(page_slide_y);
                            let res = render_config_screen(
                                ui,
                                &self.theme,
                                lang,
                                &mut self.profile,
                                &self.available_sound_packs,
                                &mut self.config_screen_state,
                                self.brain_texture.as_ref(),
                                0.0,
                            );
                            if let Some(pack) = res.preview_pack {
                                self.audio.set_volume(self.profile.sound_volume);
                                self.audio.preview_pack(pack);
                            }
                            if res.export_config {
                                let default_name =
                                    format!("{}-config.json", self.profile.username);
                                if let Some(path) = pick_config_save_path(lang, &default_name) {
                                    self.config_screen_state.status_message =
                                        match self.profile.export_to_path(&path) {
                                            Ok(()) => Some((
                                                false,
                                                if lang == Language::Chinese {
                                                    format!("已导出配置：{}", path.display())
                                                } else {
                                                    format!("Exported config: {}", path.display())
                                                },
                                            )),
                                            Err(err) => Some((
                                                true,
                                                if lang == Language::Chinese {
                                                    format!("导出失败：{}", err)
                                                } else {
                                                    format!("Export failed: {}", err)
                                                },
                                            )),
                                        };
                                }
                            }
                            if res.import_config {
                                if let Some(path) = pick_config_open_path(lang) {
                                    match self.profile.import_from_path(&path) {
                                        Ok(()) => {
                                            self.audio.set_volume(self.profile.sound_volume);
                                            let _ = self.profile_mgr.save_profile(&self.profile);
                                            self.graph_screen_state.mode_filter =
                                                self.profile.game_mode;
                                            if !self.session.is_active() {
                                                self.reset_idle_session();
                                            }
                                            self.config_screen_state.status_message = Some((
                                                false,
                                                if lang == Language::Chinese {
                                                    format!("已导入配置：{}", path.display())
                                                } else {
                                                    format!("Imported config: {}", path.display())
                                                },
                                            ));
                                        }
                                        Err(err) => {
                                            self.config_screen_state.status_message = Some((
                                                true,
                                                if lang == Language::Chinese {
                                                    format!("导入失败（文件格式无效）：{}", err)
                                                } else {
                                                    format!("Import failed (invalid file): {}", err)
                                                },
                                            ));
                                        }
                                    }
                                }
                            }
                            if res.reset_defaults {
                                self.profile.reset_settings_to_default();
                                self.audio.set_volume(self.profile.sound_volume);
                                let _ = self.profile_mgr.save_profile(&self.profile);
                                self.graph_screen_state.mode_filter = self.profile.game_mode;
                                if !self.session.is_active() {
                                    self.reset_idle_session();
                                }
                                let next_lang = Language::from_code(&self.profile.language);
                                self.config_screen_state.status_message = Some((
                                    false,
                                    if next_lang == Language::Chinese {
                                        "已重置为默认配置（已保留个人训练进度）".to_string()
                                    } else {
                                        "Reset to default configuration (progression preserved)"
                                            .to_string()
                                    },
                                ));
                            }
                            if res.modified {
                                self.audio.set_volume(self.profile.sound_volume);
                                let _ = self.profile_mgr.save_profile(&self.profile);
                                if res.rebuild_session && !self.session.is_active() {
                                    self.reset_idle_session();
                                }
                            }
                        }
                        ActiveScreen::Profile => {
                            ui.add_space(page_slide_y);
                            if let Some(action) = render_profile_screen(
                                ui,
                                &self.theme,
                                lang,
                                &self.profile.username,
                                &self.cached_profiles,
                                &mut self.profile_screen_state,
                                0.0,
                            ) {
                                match action {
                                    ProfileScreenAction::SelectUser(name) => {
                                        self.switch_profile(&name);
                                        self.navigate_to(ActiveScreen::Training);
                                    }
                                    ProfileScreenAction::CreateUser(name) => {
                                        let new_prof = UserProfile {
                                            username: name.clone(),
                                            ..UserProfile::default()
                                        };
                                        let _ = self.profile_mgr.save_profile(&new_prof);
                                        self.switch_profile(&name);
                                        self.navigate_to(ActiveScreen::Training);
                                    }
                                    ProfileScreenAction::DeleteUser(name) => {
                                        match self.profile_mgr.delete_profile(&name) {
                                            Ok(()) => {
                                                self.cached_profiles =
                                                    self.profile_mgr.list_profiles();
                                                self.profile_screen_state.data_status = Some((
                                                    false,
                                                    if lang == Language::Chinese {
                                                        format!("已删除档案：{}", name)
                                                    } else {
                                                        format!("Deleted profile: {}", name)
                                                    },
                                                ));
                                            }
                                            Err(err) => {
                                                self.profile_screen_state.data_status = Some((
                                                    true,
                                                    if lang == Language::Chinese {
                                                        format!("删除失败：{}", err)
                                                    } else {
                                                        format!("Delete failed: {}", err)
                                                    },
                                                ));
                                            }
                                        }
                                    }
                                    ProfileScreenAction::ExportUserData => {
                                        let default_name =
                                            format!("{}-userdata.json", self.profile.username);
                                        if let Some(path) =
                                            pick_userdata_save_path(lang, &default_name)
                                        {
                                            self.profile_screen_state.data_status = match self
                                                .profile_mgr
                                                .export_user_data(&self.profile, &path)
                                            {
                                                Ok(()) => Some((
                                                    false,
                                                    if lang == Language::Chinese {
                                                        format!("已导出用户数据：{}", path.display())
                                                    } else {
                                                        format!(
                                                            "Exported user data: {}",
                                                            path.display()
                                                        )
                                                    },
                                                )),
                                                Err(err) => Some((
                                                    true,
                                                    if lang == Language::Chinese {
                                                        format!("导出失败：{}", err)
                                                    } else {
                                                        format!("Export failed: {}", err)
                                                    },
                                                )),
                                            };
                                        }
                                    }
                                    ProfileScreenAction::ImportUserData => {
                                        if let Some(path) = pick_userdata_open_path(lang) {
                                            match self
                                                .profile_mgr
                                                .import_user_data(&mut self.profile, &path)
                                            {
                                                Ok(()) => {
                                                    self.stats_storage = StatsStorage::new(
                                                        &self.data_dir,
                                                        &self.profile.stats_filename(),
                                                    );
                                                    self.cached_records =
                                                        self.stats_storage.load_records();
                                                    self.audio
                                                        .set_volume(self.profile.sound_volume);
                                                    self.audio.prepare_session_pool(
                                                        self.profile.sound_pack,
                                                    );
                                                    self.graph_screen_state.mode_filter =
                                                        self.profile.game_mode;
                                                    if !self.session.is_active() {
                                                        self.reset_idle_session();
                                                    }
                                                    self.profile_screen_state.data_status =
                                                        Some((
                                                            false,
                                                            if lang == Language::Chinese {
                                                                format!(
                                                                    "已导入用户数据：{}",
                                                                    path.display()
                                                                )
                                                            } else {
                                                                format!(
                                                                    "Imported user data: {}",
                                                                    path.display()
                                                                )
                                                            },
                                                        ));
                                                }
                                                Err(err) => {
                                                    self.profile_screen_state.data_status =
                                                        Some((
                                                            true,
                                                            if lang == Language::Chinese {
                                                                format!(
                                                                    "导入失败（文件格式无效）：{}",
                                                                    err
                                                                )
                                                            } else {
                                                                format!(
                                                                    "Import failed (invalid file): {}",
                                                                    err
                                                                )
                                                            },
                                                        ));
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        ActiveScreen::Help => {
                            ui.add_space(page_slide_y);
                            render_help_screen(
                                ui,
                                &self.theme,
                                lang,
                                &self.profile.key_bindings,
                                0.0,
                            );
                        }
                    }
                });
            });
    }
}

impl BrainWorkshopApp {
    fn viewport_theme(mode: ThemeMode) -> egui::SystemTheme {
        match mode {
            ThemeMode::System => egui::SystemTheme::SystemDefault,
            ThemeMode::Light => egui::SystemTheme::Light,
            ThemeMode::Dark => egui::SystemTheme::Dark,
        }
    }

    fn resolve_is_dark(ctx: &egui::Context, mode: ThemeMode) -> bool {
        match mode {
            ThemeMode::Light => false,
            ThemeMode::Dark => true,
            ThemeMode::System => {
                #[cfg(windows)]
                if let Some(dark) = windows_apps_use_dark_theme() {
                    return dark;
                }
                ctx.input(|i| i.raw.system_theme) != Some(egui::Theme::Light)
            }
        }
    }

    fn play_current_trial_audio(&mut self) {
        let current_idx = self.session.current_trial_idx;
        if self.last_played_audio_trial != Some(current_idx)
            && self.session.state == SessionState::Running
        {
            if let Some(trial) = self.session.current_trial() {
                if let Some(Stimulus::Audio(idx)) = trial.stimuli.get(&ModalityKind::Audio) {
                    self.audio.play_stimulus(*idx);
                }
            }
            self.last_played_audio_trial = Some(current_idx);
        }
    }
}

#[cfg(windows)]
fn windows_apps_use_dark_theme() -> Option<bool> {
    use std::ffi::c_void;

    #[link(name = "advapi32")]
    extern "system" {
        fn RegGetValueW(
            hkey: isize,
            lp_sub_key: *const u16,
            lp_value: *const u16,
            dw_flags: u32,
            pdw_type: *mut u32,
            pv_data: *mut c_void,
            pcb_data: *mut u32,
        ) -> i32;
    }

    const HKEY_CURRENT_USER: isize = 0x8000_0001_u32 as i32 as isize;
    const RRF_RT_REG_DWORD: u32 = 0x0000_0010;

    let subkey: Vec<u16> =
        "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\0"
            .encode_utf16()
            .collect();
    let value: Vec<u16> = "AppsUseLightTheme\0".encode_utf16().collect();
    let mut data: u32 = 1;
    let mut data_size: u32 = std::mem::size_of::<u32>() as u32;

    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&mut data as *mut u32).cast::<c_void>(),
            &mut data_size,
        )
    };
    if status == 0 {
        Some(data == 0)
    } else {
        None
    }
}
