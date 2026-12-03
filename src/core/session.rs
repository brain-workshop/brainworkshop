use std::collections::BTreeMap;
use std::time::Duration;
use serde::{Deserialize, Serialize};

use super::generator::{GeneratorConfig, SequenceGenerator};
use super::modality::{GameMode, ModalityKind};
use super::progression::{AdaptiveAdjustment, ProgressionConfig, ProgressionDecision};
use super::scoring::{ScoringMode, SessionInsight, SessionScore};
use super::trial::{ResponseEvaluation, Trial};

/// Pre-session preparation buffer before Trial 1 flashes (matches legacy Brain Workshop 1.0s delay).
pub const LEAD_IN_DURATION: Duration = Duration::from_secs(1);

/// Window at the end of each trial where missed targets flash blue if live feedback is enabled.
pub const MISSED_FEEDBACK_WINDOW: Duration = Duration::from_millis(250);

/// Life-cycle state of a training session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionState {
    /// Waiting to begin.
    Idle,
    /// Brief 1-second preparation delay before Trial 1 begins.
    LeadIn,
    /// Active trial presentation in progress.
    Running,
    /// Temporarily paused.
    Paused,
    /// Session concluded; performance evaluated.
    Finished,
}

/// Final evaluated result of a completed session.
#[derive(Debug, Clone)]
pub struct SessionOutcome {
    pub score: SessionScore,
    pub insight: SessionInsight,
    pub adjustment: AdaptiveAdjustment,
    pub decision: ProgressionDecision,
    pub next_n: usize,
    pub next_strikes: u8,
}

/// Real-time visual feedback classification for a modality button during a running trial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveFeedback {
    None,
    /// User pressed and it was a true match (green).
    Correct,
    /// User pressed and it was a false alarm (red).
    Incorrect,
    /// User pressed during initial baseline trials where N-back matching is not yet possible (blue/neutral).
    Baseline,
    /// User missed a true match during the end-of-trial missed feedback window (blue).
    Missed,
}

/// A complete N-Back training run.
pub struct Session {
    pub game_mode: GameMode,
    pub variable_nback: bool,
    pub n_level: usize,
    /// Per-modality N levels active during this session (supports Decoupled N-Back).
    pub modality_n: BTreeMap<ModalityKind, usize>,
    pub current_strikes: u8,
    pub current_plateau_count: u8,
    pub lure_chance: f32,
    pub scoring_mode: ScoringMode,
    pub active_modalities: Vec<ModalityKind>,
    pub trials: Vec<Trial>,
    pub current_trial_idx: usize,
    pub state: SessionState,
    /// Elapsed time within the 1-second lead-in countdown.
    pub lead_in_elapsed: Duration,
    /// Elapsed time within the current trial.
    pub trial_elapsed: Duration,
    /// Base duration allocated for each trial (e.g. 3.0 seconds).
    pub trial_duration: Duration,
    /// Duration during which the visual stimulus is actively shown (e.g. 0.5s).
    pub stimulus_duration: Duration,
    pub progression_config: ProgressionConfig,
    /// Final score and progression outcome (available when Finished).
    pub outcome: Option<SessionOutcome>,
}

impl Session {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        game_mode: GameMode,
        n_level: usize,
        current_strikes: u8,
        scoring_mode: ScoringMode,
        generator_config: GeneratorConfig,
        progression_config: ProgressionConfig,
        trial_duration: Duration,
        stimulus_duration: Duration,
    ) -> Self {
        let active_modalities = game_mode.modalities().to_vec();
        let modality_n: BTreeMap<ModalityKind, usize> = active_modalities
            .iter()
            .map(|&m| (m, n_level.max(1)))
            .collect();
        Self::new_with_adaptive(
            game_mode,
            n_level,
            modality_n,
            current_strikes,
            0,
            scoring_mode,
            generator_config,
            progression_config,
            trial_duration,
            stimulus_duration,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new_with_adaptive(
        game_mode: GameMode,
        n_level: usize,
        mut modality_n: BTreeMap<ModalityKind, usize>,
        current_strikes: u8,
        current_plateau_count: u8,
        scoring_mode: ScoringMode,
        mut generator_config: GeneratorConfig,
        progression_config: ProgressionConfig,
        trial_duration: Duration,
        stimulus_duration: Duration,
    ) -> Self {
        let active_modalities = game_mode.modalities().to_vec();
        let clamped_n = n_level.max(1);
        for &m in &active_modalities {
            modality_n.entry(m).or_insert(clamped_n);
        }
        let max_n = modality_n.values().copied().max().unwrap_or(clamped_n).max(1);

        let variable_nback = generator_config.variable_nback;
        let lure_chance = generator_config.lure_chance;
        generator_config.game_mode = game_mode;
        generator_config.base_trial_duration_ms = trial_duration.as_millis().clamp(50, 10_000) as u32;
        generator_config.min_trial_duration_ms =
            (stimulus_duration.as_millis() as u32 + 500).min(generator_config.base_trial_duration_ms);

        let generator = SequenceGenerator::new(generator_config);
        let mut rng = rand::thread_rng();
        let trials =
            generator.generate_with_modality_levels(&mut rng, max_n, &active_modalities, &modality_n);

        Self {
            game_mode,
            variable_nback,
            n_level: max_n,
            modality_n,
            current_strikes,
            current_plateau_count,
            lure_chance,
            scoring_mode,
            active_modalities,
            trials,
            current_trial_idx: 0,
            state: SessionState::Idle,
            lead_in_elapsed: Duration::ZERO,
            trial_elapsed: Duration::ZERO,
            trial_duration,
            stimulus_duration: stimulus_duration.min(trial_duration),
            progression_config,
            outcome: None,
        }
    }

    /// Returns whether active modalities currently run at distinct N levels (Decoupled N-Back).
    pub fn is_decoupled(&self) -> bool {
        if self.active_modalities.len() < 2 {
            return false;
        }
        let first = self
            .modality_n
            .get(&self.active_modalities[0])
            .copied()
            .unwrap_or(self.n_level);
        self.active_modalities
            .iter()
            .any(|m| self.modality_n.get(m).copied().unwrap_or(self.n_level) != first)
    }

    /// Exact duration allocated to the current trial (supports Anti-Chunking ISI Jitter).
    pub fn current_trial_duration(&self) -> Duration {
        self.current_trial()
            .map(|t| Duration::from_millis(t.duration_ms as u64))
            .unwrap_or(self.trial_duration)
    }

    /// Starts the session with the 1-second preparation lead-in.
    pub fn start(&mut self) {
        if self.state == SessionState::Idle {
            self.state = SessionState::LeadIn;
            self.lead_in_elapsed = Duration::ZERO;
            self.trial_elapsed = Duration::ZERO;
        }
    }

    pub fn toggle_pause(&mut self) {
        match self.state {
            SessionState::Running => self.state = SessionState::Paused,
            SessionState::Paused => self.state = SessionState::Running,
            _ => {}
        }
    }

    pub fn pause_if_active(&mut self) {
        if self.state == SessionState::Running {
            self.state = SessionState::Paused;
        } else if self.state == SessionState::LeadIn {
            self.state = SessionState::Idle;
            self.lead_in_elapsed = Duration::ZERO;
        }
    }

    pub fn is_active(&self) -> bool {
        matches!(
            self.state,
            SessionState::LeadIn | SessionState::Running | SessionState::Paused
        )
    }

    /// Advance the session by `dt`. Returns `true` when entering Trial 0 (after lead-in),
    /// advancing to a new trial, or finishing the session.
    pub fn tick(&mut self, dt: Duration) -> bool {
        match self.state {
            SessionState::LeadIn => {
                self.lead_in_elapsed += dt;
                if self.lead_in_elapsed >= LEAD_IN_DURATION {
                    self.trial_elapsed = self.lead_in_elapsed - LEAD_IN_DURATION;
                    self.lead_in_elapsed = LEAD_IN_DURATION;
                    self.state = SessionState::Running;
                    return true;
                }
                false
            }
            SessionState::Running => {
                let dur = self.current_trial_duration();
                self.trial_elapsed += dt;
                if self.trial_elapsed >= dur {
                    // Preserve sub-frame remainder to eliminate cumulative clock drift.
                    let overflow = self.trial_elapsed - dur;
                    self.trial_elapsed = overflow.min(dur / 4);
                    if self.current_trial_idx + 1 < self.trials.len() {
                        self.current_trial_idx += 1;
                        return true;
                    } else {
                        self.finish();
                        return true;
                    }
                }
                false
            }
            _ => false,
        }
    }

    /// Computes exact time until the next visual/audio state transition for low-CPU scheduling.
    pub fn next_event_delay(&self) -> Option<Duration> {
        match self.state {
            SessionState::LeadIn => Some(LEAD_IN_DURATION.saturating_sub(self.lead_in_elapsed)),
            SessionState::Running => {
                let dur = self.current_trial_duration();
                let mut next = dur.saturating_sub(self.trial_elapsed);
                if self.trial_elapsed < self.stimulus_duration {
                    next = next.min(self.stimulus_duration - self.trial_elapsed);
                }
                if dur > MISSED_FEEDBACK_WINDOW {
                    let missed_start = dur - MISSED_FEEDBACK_WINDOW;
                    if self.trial_elapsed < missed_start {
                        next = next.min(missed_start - self.trial_elapsed);
                    }
                }
                Some(next)
            }
            _ => None,
        }
    }

    /// Records the user's response and exact reaction time (ms) for an active modality in the current trial.
    pub fn record_response(&mut self, kind: ModalityKind) -> bool {
        if self.state != SessionState::Running || !self.active_modalities.contains(&kind) {
            return false;
        }
        let rt_ms = self.trial_elapsed.as_millis().min(u32::MAX as u128) as u32;
        if let Some(trial) = self.trials.get_mut(self.current_trial_idx) {
            let already = trial.has_user_response(kind);
            trial.record_response_at(kind, Some(rt_ms));
            return !already;
        }
        false
    }

    /// Checks if the visual stimulus should be visibly rendered on the grid.
    pub fn is_stimulus_visible(&self) -> bool {
        self.state == SessionState::Running && self.trial_elapsed < self.stimulus_duration
    }

    /// Returns whether we are inside the end-of-trial missed-target feedback window for a given modality.
    pub fn is_in_missed_feedback_window(&self, kind: ModalityKind) -> bool {
        let Some(trial) = self.current_trial() else {
            return false;
        };
        let dur = Duration::from_millis(trial.duration_ms as u64);
        self.state == SessionState::Running
            && trial.is_scored_for(kind)
            && self.trial_elapsed + MISSED_FEEDBACK_WINDOW >= dur
    }

    /// Evaluates real-time visual feedback for a modality button in the current trial.
    pub fn live_feedback(&self, kind: ModalityKind, show_feedback: bool) -> LiveFeedback {
        if self.state != SessionState::Running {
            return LiveFeedback::None;
        }
        let Some(trial) = self.current_trial() else {
            return LiveFeedback::None;
        };

        let responded = trial.has_user_response(kind);
        if !show_feedback {
            return if responded {
                LiveFeedback::Baseline
            } else {
                LiveFeedback::None
            };
        }

        if responded {
            if !trial.is_scored_for(kind) {
                LiveFeedback::Baseline
            } else {
                match trial.evaluate(kind) {
                    ResponseEvaluation::Hit => LiveFeedback::Correct,
                    ResponseEvaluation::FalseAlarm => LiveFeedback::Incorrect,
                    _ => LiveFeedback::Baseline,
                }
            }
        } else if self.is_in_missed_feedback_window(kind) && trial.is_target(kind) {
            LiveFeedback::Missed
        } else {
            LiveFeedback::None
        }
    }

    pub fn current_trial(&self) -> Option<&Trial> {
        self.trials.get(self.current_trial_idx)
    }

    /// Total planned session duration in seconds (sums per-trial durations including jitter).
    pub fn planned_duration_secs(&self) -> f32 {
        let total_ms: u64 = self.trials.iter().map(|t| t.duration_ms as u64).sum();
        total_ms as f32 / 1000.0
    }

    fn finish(&mut self) {
        self.state = SessionState::Finished;
        let score = SessionScore::calculate(
            self.n_level,
            self.scoring_mode,
            &self.active_modalities,
            &self.trials,
        );
        let insight = score.diagnostic_insight();
        let adjustment = self.progression_config.evaluate_session(
            self.n_level,
            &self.modality_n,
            self.current_strikes,
            self.trial_duration.as_secs_f32(),
            self.lure_chance,
            self.current_plateau_count,
            &score,
        );
        let decision = adjustment.decision;
        let next_n = adjustment.next_n;
        let next_strikes = adjustment.next_strikes;

        self.outcome = Some(SessionOutcome {
            score,
            insight,
            adjustment,
            decision,
            next_n,
            next_strikes,
        });
    }
}
