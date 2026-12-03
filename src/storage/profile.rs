use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{BufReader, BufWriter};
use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};

use crate::audio::SoundPack;
use crate::core::{
    AdaptiveAdjustment, AdaptiveStrategy, GameMode, ModalityKind, ScoringMode, ShapeSet,
    TrialCountFormula,
};

/// Independent progression & multi-axis adaptive state persisted per game mode.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ModeProgress {
    pub n_level: usize,
    pub fallback_strikes: u8,
    /// Independent per-modality N levels for Decoupled N-Back (keys: `"position"`, `"color"`, `"image"`, `"audio"`).
    pub modality_n: BTreeMap<String, usize>,
    /// Current dynamically adapted trial duration (ISI pacing) for this mode.
    pub adaptive_isi_secs: Option<f32>,
    /// Current dynamically adapted interference lure probability for this mode.
    pub adaptive_lure_chance: Option<f32>,
    /// Consecutive Maintain sessions at current difficulty (for Plateau Detection).
    pub plateau_sessions: u8,
}

impl Default for ModeProgress {
    fn default() -> Self {
        Self {
            n_level: 2,
            fallback_strikes: 0,
            modality_n: BTreeMap::new(),
            adaptive_isi_secs: None,
            adaptive_lure_chance: None,
            plateau_sessions: 0,
        }
    }
}

fn modality_key(kind: ModalityKind) -> &'static str {
    match kind {
        ModalityKind::Position => "position",
        ModalityKind::Color => "color",
        ModalityKind::Image => "image",
        ModalityKind::Audio => "audio",
    }
}

/// Complete portable user-data backup containing profile settings/progression, legacy CSV stats,
/// and companion research telemetry JSONL.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserDataBundle {
    pub version: u32,
    pub profile: UserProfile,
    #[serde(default)]
    pub stats_text: String,
    #[serde(default)]
    pub metrics_jsonl: String,
}

/// Application appearance preference (`System` follows OS light/dark theme).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

/// Customizable match key bindings for the four sensory modalities.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct KeyBindings {
    pub position: String,
    pub color: String,
    pub image: String,
    pub audio: String,
}

impl Default for KeyBindings {
    fn default() -> Self {
        Self {
            position: "A".to_string(),
            color: "F".to_string(),
            image: "J".to_string(),
            audio: "L".to_string(),
        }
    }
}

impl KeyBindings {
    pub fn key_for(&self, kind: ModalityKind) -> &str {
        match kind {
            ModalityKind::Position => &self.position,
            ModalityKind::Color => &self.color,
            ModalityKind::Image => &self.image,
            ModalityKind::Audio => &self.audio,
        }
    }

    pub fn set_key(&mut self, kind: ModalityKind, label: String) {
        match kind {
            ModalityKind::Position => self.position = label,
            ModalityKind::Color => self.color = label,
            ModalityKind::Image => self.image = label,
            ModalityKind::Audio => self.audio = label,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UserProfile {
    pub username: String,
    /// Legacy fallback field retained for seamless JSON migration.
    pub current_n: usize,
    pub game_mode: GameMode,
    pub variable_nback: bool,
    pub manual_mode: bool,
    pub manual_n: usize,
    pub mode_progress: BTreeMap<String, ModeProgress>,
    pub scoring_mode: ScoringMode,
    pub adaptive_strategy: AdaptiveStrategy,
    pub decoupled_modalities: bool,
    pub adaptive_isi: bool,
    pub adaptive_lures: bool,
    pub anti_chunking_jitter: bool,
    pub trial_count_formula: TrialCountFormula,
    pub base_trials: usize,
    pub auto_progression: bool,
    pub advance_threshold: f32,
    pub fallback_threshold: f32,
    pub d_prime_advance_threshold: f32,
    pub d_prime_fallback_threshold: f32,
    pub fallback_strikes_required: u8,
    pub trial_duration_secs: f32,
    pub stimulus_duration_secs: f32,
    pub force_match_chance: f32,
    pub lure_chance: f32,
    pub sound_pack: SoundPack,
    pub shape_set: ShapeSet,
    pub sound_volume: f32,
    pub enable_applause: bool,
    pub show_live_feedback: bool,
    pub enable_mouse_input: bool,
    pub hide_text_during_training: bool,
    pub key_bindings: KeyBindings,
    pub theme_mode: ThemeMode,
    pub sidebar_expanded: bool,
    pub language: String,
    pub total_sessions: u32,
}

impl Default for UserProfile {
    fn default() -> Self {
        Self {
            username: "default".to_string(),
            current_n: 2,
            game_mode: GameMode::Dual,
            variable_nback: false,
            manual_mode: false,
            manual_n: 2,
            mode_progress: BTreeMap::new(),
            scoring_mode: ScoringMode::SignalDetection,
            adaptive_strategy: AdaptiveStrategy::MultiAxisAdaptive,
            decoupled_modalities: true,
            adaptive_isi: true,
            adaptive_lures: true,
            anti_chunking_jitter: false,
            trial_count_formula: TrialCountFormula::Quadratic,
            base_trials: 20,
            auto_progression: true,
            advance_threshold: 85.0,
            fallback_threshold: 55.0,
            d_prime_advance_threshold: 2.2,
            d_prime_fallback_threshold: 1.0,
            fallback_strikes_required: 3,
            trial_duration_secs: 3.0,
            stimulus_duration_secs: 0.5,
            force_match_chance: 0.125,
            lure_chance: 0.18,
            sound_pack: SoundPack::Letters,
            shape_set: ShapeSet::Polygons,
            sound_volume: 1.0,
            enable_applause: true,
            show_live_feedback: true,
            enable_mouse_input: true,
            hide_text_during_training: false,
            key_bindings: KeyBindings::default(),
            theme_mode: ThemeMode::System,
            sidebar_expanded: true,
            language: "zh".to_string(),
            total_sessions: 0,
        }
    }
}

impl UserProfile {
    /// Returns the active N-level for the current game mode (or `manual_n` when in Manual Mode).
    pub fn effective_n(&self) -> usize {
        if self.manual_mode {
            return self.manual_n.clamp(1, 15);
        }
        self.mode_n(self.game_mode)
    }

    pub fn mode_n(&self, mode: GameMode) -> usize {
        self.mode_progress
            .get(mode.storage_key())
            .map(|p| p.n_level.clamp(1, 15))
            .unwrap_or_else(|| {
                if mode == GameMode::Dual {
                    self.current_n.clamp(1, 15)
                } else {
                    mode.default_n()
                }
            })
    }

    /// Returns per-modality N levels for the given mode (respecting `decoupled_modalities` and `manual_mode`).
    pub fn effective_modality_n(&self, mode: GameMode) -> BTreeMap<ModalityKind, usize> {
        let base_n = if self.manual_mode {
            self.manual_n.clamp(1, 15)
        } else {
            self.mode_n(mode)
        };
        let mut map = BTreeMap::new();
        let use_decoupled = !self.manual_mode
            && self.adaptive_strategy == AdaptiveStrategy::MultiAxisAdaptive
            && self.decoupled_modalities
            && mode.supports_decoupling();

        let saved = self.mode_progress.get(mode.storage_key());
        for &kind in mode.modalities() {
            let n = if use_decoupled {
                saved
                    .and_then(|p| p.modality_n.get(modality_key(kind)).copied())
                    .unwrap_or(base_n)
                    .clamp(1, 15)
            } else {
                base_n
            };
            map.insert(kind, n);
        }
        map
    }

    /// Returns the effective trial duration (seconds) for the active mode, factoring in adaptive ISI.
    pub fn effective_trial_duration_secs(&self, mode: GameMode) -> f32 {
        if self.manual_mode
            || self.adaptive_strategy != AdaptiveStrategy::MultiAxisAdaptive
            || !self.adaptive_isi
        {
            return self.trial_duration_secs.clamp(1.5, 5.0);
        }
        self.mode_progress
            .get(mode.storage_key())
            .and_then(|p| p.adaptive_isi_secs)
            .unwrap_or(self.trial_duration_secs)
            .clamp(1.5, self.trial_duration_secs.clamp(1.5, 5.0))
    }

    /// Returns the effective interference lure probability for the active mode, factoring in adaptive lures.
    pub fn effective_lure_chance(&self, mode: GameMode) -> f32 {
        if self.manual_mode
            || self.adaptive_strategy != AdaptiveStrategy::MultiAxisAdaptive
            || !self.adaptive_lures
        {
            return self.lure_chance.clamp(0.0, 0.5);
        }
        self.mode_progress
            .get(mode.storage_key())
            .and_then(|p| p.adaptive_lure_chance)
            .unwrap_or(self.lure_chance)
            .clamp(self.lure_chance.clamp(0.0, 0.5), 0.5)
    }

    pub fn mode_plateau_count(&self, mode: GameMode) -> u8 {
        if self.manual_mode {
            return 0;
        }
        self.mode_progress
            .get(mode.storage_key())
            .map(|p| p.plateau_sessions)
            .unwrap_or(0)
    }

    pub fn mode_strikes(&self, mode: GameMode) -> u8 {
        if self.manual_mode {
            return 0;
        }
        self.mode_progress
            .get(mode.storage_key())
            .map(|p| p.fallback_strikes)
            .unwrap_or(0)
    }

    pub fn set_mode_progress(&mut self, mode: GameMode, n_level: usize, strikes: u8) {
        let clamped_n = n_level.clamp(1, 15);
        let entry = self
            .mode_progress
            .entry(mode.storage_key().to_string())
            .or_default();
        entry.n_level = clamped_n;
        entry.fallback_strikes = strikes;
        entry.plateau_sessions = 0;
        entry.modality_n.clear();
        for &kind in mode.modalities() {
            entry.modality_n.insert(modality_key(kind).to_string(), clamped_n);
        }
        if mode == GameMode::Dual {
            self.current_n = clamped_n;
        }
    }

    /// Persists a full multi-axis adaptive adjustment for the given mode.
    pub fn apply_adaptive_adjustment(&mut self, mode: GameMode, adj: &AdaptiveAdjustment) {
        let clamped_n = adj.next_n.clamp(1, 15);
        let mut mod_map = BTreeMap::new();
        for (&kind, &mn) in &adj.next_modality_n {
            mod_map.insert(modality_key(kind).to_string(), mn.clamp(1, 15));
        }

        self.mode_progress.insert(
            mode.storage_key().to_string(),
            ModeProgress {
                n_level: clamped_n,
                fallback_strikes: adj.next_strikes,
                modality_n: mod_map,
                adaptive_isi_secs: Some(adj.next_isi_secs),
                adaptive_lure_chance: Some(adj.next_lure_chance),
                plateau_sessions: adj.next_plateau_count,
            },
        );
        if mode == GameMode::Dual {
            self.current_n = clamped_n;
        }
    }

    /// Resets per-mode adaptive ISI and lure offsets back to the user's configured baseline.
    pub fn reset_adaptive_offsets(&mut self, mode: GameMode) {
        if let Some(entry) = self.mode_progress.get_mut(mode.storage_key()) {
            entry.adaptive_isi_secs = None;
            entry.adaptive_lure_chance = None;
            entry.plateau_sessions = 0;
        }
    }

    /// Returns `(advance_threshold, fallback_threshold, fallback_strikes_required)` respecting `ScoringMode`.
    pub fn effective_progression_rules(&self) -> (f32, f32, u8) {
        match self.scoring_mode {
            ScoringMode::SignalDetection | ScoringMode::Standard => (
                self.advance_threshold,
                self.fallback_threshold,
                self.fallback_strikes_required.max(1),
            ),
            ScoringMode::Jaeggi => (90.0, 75.0, 1),
        }
    }

    /// Returns the legacy-compatible stats filename isolated to this profile.
    pub fn stats_filename(&self) -> String {
        Self::stats_filename_for(&self.username)
    }

    pub fn stats_filename_for(username: &str) -> String {
        if username.eq_ignore_ascii_case("default") {
            "stats.txt".to_string()
        } else {
            format!("{}-stats.txt", username)
        }
    }

    pub fn metrics_filename_for(username: &str) -> String {
        if username.eq_ignore_ascii_case("default") {
            "metrics.jsonl".to_string()
        } else {
            format!("{}-metrics.jsonl", username)
        }
    }

    /// Resets configurable training, scoring, audio, keybinding, and UI preferences to defaults
    /// while preserving the active profile identity, session count, and per-mode N-level progress.
    pub fn reset_settings_to_default(&mut self) {
        let username = self.username.clone();
        let current_n = self.current_n;
        let total_sessions = self.total_sessions;
        let mut mode_progress = self.mode_progress.clone();
        for entry in mode_progress.values_mut() {
            entry.adaptive_isi_secs = None;
            entry.adaptive_lure_chance = None;
            entry.plateau_sessions = 0;
        }
        *self = Self {
            username,
            current_n,
            mode_progress,
            total_sessions,
            ..Self::default()
        };
    }

    /// Exports the profile configuration as pretty JSON to `path`.
    pub fn export_to_path(&self, path: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(path, json).map_err(|e| e.to_string())
    }

    /// Imports configuration from a JSON file at `path`, preserving the active `username`.
    pub fn import_from_path(&mut self, path: &Path) -> Result<(), String> {
        let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
        let mut imported: UserProfile =
            serde_json::from_str(&content).map_err(|e| e.to_string())?;
        imported.username = self.username.clone();
        *self = imported;
        Ok(())
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct ActiveProfileMeta {
    active_username: String,
}

pub struct ProfileManager {
    data_dir: PathBuf,
    profiles_dir: PathBuf,
    active_username: String,
}

impl ProfileManager {
    pub fn new<P: AsRef<Path>>(data_dir: P) -> Self {
        let data_dir = data_dir.as_ref().to_path_buf();
        let profiles_dir = data_dir.join("profiles");
        let _ = fs::create_dir_all(&profiles_dir);

        let active_username = Self::read_persisted_active_user(&data_dir)
            .unwrap_or_else(|| "default".to_string());

        Self {
            data_dir,
            profiles_dir,
            active_username,
        }
    }

    fn meta_path(data_dir: &Path) -> PathBuf {
        data_dir.join("active_profile.json")
    }

    fn read_persisted_active_user(data_dir: &Path) -> Option<String> {
        let file = File::open(Self::meta_path(data_dir)).ok()?;
        let meta: ActiveProfileMeta = serde_json::from_reader(BufReader::new(file)).ok()?;
        let trimmed = meta.active_username.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    }

    fn write_persisted_active_user(&self) {
        let _ = fs::create_dir_all(&self.data_dir);
        if let Ok(file) = File::create(Self::meta_path(&self.data_dir)) {
            let meta = ActiveProfileMeta {
                active_username: self.active_username.clone(),
            };
            let _ = serde_json::to_writer_pretty(BufWriter::new(file), &meta);
        }
    }

    pub fn set_active_username(&mut self, name: &str) {
        let trimmed = name.trim();
        if !trimmed.is_empty() {
            self.active_username = trimmed.to_string();
            self.write_persisted_active_user();
        }
    }

    pub fn list_profiles(&self) -> Vec<String> {
        let mut list = Vec::new();
        if let Ok(entries) = fs::read_dir(&self.profiles_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) == Some("json") {
                    if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                        list.push(stem.to_string());
                    }
                }
            }
        }
        if list.is_empty()
            || (self.active_username.eq_ignore_ascii_case("default")
                && !list.iter().any(|u| u.eq_ignore_ascii_case("default")))
        {
            list.insert(0, "default".to_string());
        }
        list.sort();
        list
    }

    /// Deletes a non-active profile and its associated stats/metrics files.
    pub fn delete_profile(&self, username: &str) -> Result<(), String> {
        if username == self.active_username {
            return Err("Cannot delete the currently active profile".to_string());
        }
        let prof_path = self.profiles_dir.join(format!("{}.json", username));
        if prof_path.exists() {
            fs::remove_file(&prof_path).map_err(|e| e.to_string())?;
        }
        let stats_path = self.data_dir.join(UserProfile::stats_filename_for(username));
        if stats_path.exists() {
            fs::remove_file(&stats_path).map_err(|e| e.to_string())?;
        }
        let metrics_path = self
            .data_dir
            .join(UserProfile::metrics_filename_for(username));
        if metrics_path.exists() {
            fs::remove_file(&metrics_path).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    /// Exports the active profile's settings, progression, and historical stats/metrics to `path`.
    pub fn export_user_data(&self, profile: &UserProfile, path: &Path) -> Result<(), String> {
        let stats_path = self.data_dir.join(profile.stats_filename());
        let metrics_path = self
            .data_dir
            .join(UserProfile::metrics_filename_for(&profile.username));

        let stats_text = if stats_path.exists() {
            fs::read_to_string(&stats_path).map_err(|e| e.to_string())?
        } else {
            String::new()
        };
        let metrics_jsonl = if metrics_path.exists() {
            fs::read_to_string(&metrics_path).map_err(|e| e.to_string())?
        } else {
            String::new()
        };

        let bundle = UserDataBundle {
            version: 1,
            profile: profile.clone(),
            stats_text,
            metrics_jsonl,
        };
        let json = serde_json::to_string_pretty(&bundle).map_err(|e| e.to_string())?;
        fs::write(path, json).map_err(|e| e.to_string())
    }

    /// Imports a user-data bundle from `path` into the active profile (preserving `username`).
    pub fn import_user_data(
        &self,
        current_profile: &mut UserProfile,
        path: &Path,
    ) -> Result<(), String> {
        let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
        let mut bundle: UserDataBundle =
            serde_json::from_str(&content).map_err(|e| e.to_string())?;
        let active_name = current_profile.username.clone();
        bundle.profile.username = active_name.clone();
        *current_profile = bundle.profile;

        self.save_profile(current_profile)
            .map_err(|e| e.to_string())?;

        fs::create_dir_all(&self.data_dir).map_err(|e| e.to_string())?;
        let stats_path = self
            .data_dir
            .join(UserProfile::stats_filename_for(&active_name));
        if bundle.stats_text.is_empty() {
            if stats_path.exists() {
                fs::remove_file(&stats_path).map_err(|e| e.to_string())?;
            }
        } else {
            fs::write(&stats_path, &bundle.stats_text).map_err(|e| e.to_string())?;
        }

        let metrics_path = self
            .data_dir
            .join(UserProfile::metrics_filename_for(&active_name));
        if bundle.metrics_jsonl.is_empty() {
            if metrics_path.exists() {
                fs::remove_file(&metrics_path).map_err(|e| e.to_string())?;
            }
        } else {
            fs::write(&metrics_path, &bundle.metrics_jsonl).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn load_active_profile(&self) -> UserProfile {
        self.load_profile(&self.active_username)
    }

    pub fn load_profile(&self, username: &str) -> UserProfile {
        let path = self.profiles_dir.join(format!("{}.json", username));
        if path.exists() {
            if let Ok(file) = File::open(&path) {
                let reader = BufReader::new(file);
                if let Ok(mut profile) = serde_json::from_reader::<_, UserProfile>(reader) {
                    profile.username = username.to_string();
                    return profile;
                }
            }
        }

        UserProfile {
            username: username.to_string(),
            ..UserProfile::default()
        }
    }

    pub fn save_profile(&self, profile: &UserProfile) -> std::io::Result<()> {
        fs::create_dir_all(&self.profiles_dir)?;
        let path = self.profiles_dir.join(format!("{}.json", profile.username));
        let file = File::create(path)?;
        let writer = BufWriter::new(file);
        serde_json::to_writer_pretty(writer, profile)?;
        Ok(())
    }
}
