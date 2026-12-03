use std::collections::BTreeMap;
use serde::{Deserialize, Serialize};

use super::modality::ModalityKind;
use super::scoring::{ScoringMode, SessionScore};

/// Decision for the next training session's N-Back level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProgressionDecision {
    /// Advance difficulty (higher N, faster ISI, or denser interference lures).
    Advance,
    /// Maintain current difficulty zone (optimal ~85% learning sweet spot).
    Maintain,
    /// Ease difficulty (fallback N, relax ISI, or reduce lure pressure).
    Fallback,
}

/// High-level adaptation strategy governing how difficulty scales across sessions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AdaptiveStrategy {
    /// Multi-axis research engine (2025-2026): coordinates Decoupled N, ISI compression,
    /// adaptive lure density, SDT `d'` sweet-spot targeting, and plateau breaking.
    #[default]
    MultiAxisAdaptive,
    /// Legacy 1D staircase: discrete integer N adjusted solely by accuracy percentage.
    ClassicStaircase,
}

/// Full multi-dimensional difficulty update produced at the end of a session.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdaptiveAdjustment {
    pub decision: ProgressionDecision,
    pub next_n: usize,
    pub next_modality_n: BTreeMap<ModalityKind, usize>,
    pub next_strikes: u8,
    pub next_isi_secs: f32,
    pub next_lure_chance: f32,
    pub next_plateau_count: u8,
    /// True when the engine detected a plateau and adapted ISI or lure density to break through.
    pub plateau_intervention: bool,
}

/// Adaptive difficulty evaluator supporting both Classic Staircase and 2026 Multi-Axis Adaptive engines.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgressionConfig {
    pub strategy: AdaptiveStrategy,
    /// Score percentage required to advance to N + 1 (Standard default 80% / Jaeggi 90%).
    pub advance_threshold: f32,
    /// Score percentage below which a fallback strike is recorded (Standard default 50% / Jaeggi 75%).
    pub fallback_threshold: f32,
    /// Signal Detection `d'` threshold to advance (default 2.2, ~85-90% discriminability).
    pub d_prime_advance_threshold: f32,
    /// Signal Detection `d'` threshold below which a fallback strike is recorded (default 1.0).
    pub d_prime_fallback_threshold: f32,
    /// Number of below-threshold sessions required to trigger a fallback (default 3 Standard / 1 Jaeggi).
    pub fallback_strikes_required: u8,
    /// Maximum N level allowable (default 15).
    pub max_n: usize,
    /// Minimum N level allowable (default 1).
    pub min_n: usize,
    /// Whether automatic progression is enabled (false in Manual Mode).
    pub auto_progression: bool,
    /// Whether multi-channel modes adapt each modality's N level independently.
    pub decoupled_modalities: bool,
    /// Whether MultiAxisAdaptive dynamically compresses/relaxes ISI pacing.
    pub adaptive_isi: bool,
    /// Whether MultiAxisAdaptive dynamically scales lure interference density.
    pub adaptive_lures: bool,
    /// Baseline user-configured trial duration (used as ceiling when relaxing ISI).
    pub base_isi_secs: f32,
    /// Baseline user-configured lure probability (used as floor when relaxing lures).
    pub base_lure_chance: f32,
}

impl Default for ProgressionConfig {
    fn default() -> Self {
        Self {
            strategy: AdaptiveStrategy::MultiAxisAdaptive,
            advance_threshold: 80.0,
            fallback_threshold: 50.0,
            d_prime_advance_threshold: 2.2,
            d_prime_fallback_threshold: 1.0,
            fallback_strikes_required: 3,
            max_n: 15,
            min_n: 1,
            auto_progression: true,
            decoupled_modalities: true,
            adaptive_isi: true,
            adaptive_lures: true,
            base_isi_secs: 3.0,
            base_lure_chance: 0.18,
        }
    }
}

impl ProgressionConfig {
    /// Legacy 1D percentage evaluator retained for ClassicStaircase and compatibility tests.
    pub fn evaluate(
        &self,
        current_n: usize,
        current_strikes: u8,
        score_percent: f32,
    ) -> (ProgressionDecision, usize, u8) {
        if !self.auto_progression {
            return (ProgressionDecision::Maintain, current_n, current_strikes);
        }

        if score_percent >= self.advance_threshold {
            let next_n = (current_n + 1).min(self.max_n);
            (ProgressionDecision::Advance, next_n, 0)
        } else if score_percent < self.fallback_threshold && current_n > self.min_n {
            let required = self.fallback_strikes_required.max(1);
            let updated_strikes = current_strikes.saturating_add(1);
            if updated_strikes >= required {
                let next_n = current_n.saturating_sub(1).max(self.min_n);
                (ProgressionDecision::Fallback, next_n, 0)
            } else {
                (ProgressionDecision::Maintain, current_n, updated_strikes)
            }
        } else {
            (ProgressionDecision::Maintain, current_n, current_strikes)
        }
    }

    /// Evaluates a completed session across N-level(s), ISI pacing, lure interference, and plateau detection.
    #[allow(clippy::too_many_arguments)]
    pub fn evaluate_session(
        &self,
        current_n: usize,
        current_modality_n: &BTreeMap<ModalityKind, usize>,
        current_strikes: u8,
        current_isi_secs: f32,
        current_lure_chance: f32,
        current_plateau_count: u8,
        score: &SessionScore,
    ) -> AdaptiveAdjustment {
        let mut next_mod_n = current_modality_n.clone();
        for &kind in score.per_modality.keys() {
            next_mod_n.entry(kind).or_insert(current_n);
        }

        if !self.auto_progression {
            return AdaptiveAdjustment {
                decision: ProgressionDecision::Maintain,
                next_n: current_n,
                next_modality_n: next_mod_n,
                next_strikes: current_strikes,
                next_isi_secs: current_isi_secs,
                next_lure_chance: current_lure_chance,
                next_plateau_count: current_plateau_count,
                plateau_intervention: false,
            };
        }

        // Classic 1D staircase mode
        if self.strategy == AdaptiveStrategy::ClassicStaircase {
            let (decision, next_n, next_strikes) = match score.scoring_mode {
                ScoringMode::SignalDetection => {
                    self.evaluate_d_prime_1d(current_n, current_strikes, score.overall_d_prime())
                }
                ScoringMode::Standard | ScoringMode::Jaeggi => {
                    self.evaluate(current_n, current_strikes, score.overall_percent())
                }
            };
            for val in next_mod_n.values_mut() {
                *val = next_n;
            }
            return AdaptiveAdjustment {
                decision,
                next_n,
                next_modality_n: next_mod_n,
                next_strikes,
                next_isi_secs: current_isi_secs,
                next_lure_chance: current_lure_chance,
                next_plateau_count: 0,
                plateau_intervention: false,
            };
        }

        // --- Multi-Axis Adaptive Engine (2025-2026 Research Protocol) ---
        let min_isi = (self.base_isi_secs - 0.9).clamp(1.8, 2.4);
        let max_isi = self.base_isi_secs.clamp(2.2, 5.0);
        let min_lure = self.base_lure_chance.clamp(0.05, 0.25);
        let max_lure = 0.36_f32;

        let mut next_isi = current_isi_secs.clamp(min_isi, max_isi);
        let mut next_lure = current_lure_chance.clamp(min_lure, max_lure);
        let mut plateau_intervention = false;

        let overall_d = score.overall_d_prime();
        let lure_fa = score.overall_lure_fa_percent().unwrap_or(0.0);

        let is_advance_level = self.meets_advance(score);
        let is_fallback_level = self.meets_fallback(score);

        // 1. Decoupled per-modality N adaptation (when >= 2 modalities and enabled)
        let use_decoupled = self.decoupled_modalities && score.per_modality.len() >= 2;
        if use_decoupled {
            let mut any_advanced = false;
            let mut any_fell = false;

            let min_existing = next_mod_n.values().copied().min().unwrap_or(current_n);
            let max_existing = next_mod_n.values().copied().max().unwrap_or(current_n);

            for (&kind, m_score) in &score.per_modality {
                let cur_m_n = next_mod_n.get(&kind).copied().unwrap_or(current_n);
                let m_adv = self.modality_meets_advance(m_score, score.scoring_mode);
                let m_flb = self.modality_meets_fallback(m_score, score.scoring_mode);
                let m_lure_fa = m_score.lure_fa_percent().unwrap_or(0.0);

                if m_adv && m_lure_fa < 38.0 {
                    // Prevent extreme drift (>3 levels apart between channels)
                    if cur_m_n < self.max_n && cur_m_n < min_existing + 3 {
                        next_mod_n.insert(kind, cur_m_n + 1);
                        any_advanced = true;
                    }
                } else if m_flb
                    && cur_m_n > self.min_n
                    && cur_m_n >= max_existing.saturating_sub(3)
                    && (m_score.d_prime() < 0.6
                        || current_strikes + 1 >= self.fallback_strikes_required.max(1))
                {
                    // Require strikes for coupled fallback, or immediate ease if severely overloaded (d' < 0.6)
                    next_mod_n.insert(kind, cur_m_n - 1);
                    any_fell = true;
                }
            }

            let next_primary_n = next_mod_n
                .values()
                .copied()
                .max()
                .unwrap_or(current_n)
                .clamp(self.min_n, self.max_n);

            if any_advanced {
                // Cushion N jump slightly on ISI if it was previously compressed
                if self.adaptive_isi && next_isi < max_isi {
                    next_isi = (next_isi + 0.15).min(max_isi);
                }
                return AdaptiveAdjustment {
                    decision: ProgressionDecision::Advance,
                    next_n: next_primary_n,
                    next_modality_n: next_mod_n,
                    next_strikes: 0,
                    next_isi_secs: round_tenths(next_isi),
                    next_lure_chance: round_hundredths(next_lure),
                    next_plateau_count: 0,
                    plateau_intervention: false,
                };
            }

            if any_fell {
                if self.adaptive_isi {
                    next_isi = (next_isi + 0.2).min(max_isi);
                }
                if self.adaptive_lures {
                    next_lure = (next_lure - 0.04).max(min_lure);
                }
                return AdaptiveAdjustment {
                    decision: ProgressionDecision::Fallback,
                    next_n: next_primary_n,
                    next_modality_n: next_mod_n,
                    next_strikes: 0,
                    next_isi_secs: round_tenths(next_isi),
                    next_lure_chance: round_hundredths(next_lure),
                    next_plateau_count: 0,
                    plateau_intervention: false,
                };
            }
        }

        // 2. Coupled / Primary N evaluation with Multi-Axis smooth ramping
        if is_advance_level {
            // High proactive interference check (Szmalec / Jaeggi lure principle):
            // If overall score passes but user is still failing > 40% of lures, boost lure training first
            if self.adaptive_lures && lure_fa >= 40.0 && next_lure < max_lure {
                next_lure = (next_lure + 0.05).min(max_lure);
                return AdaptiveAdjustment {
                    decision: ProgressionDecision::Maintain,
                    next_n: current_n,
                    next_modality_n: next_mod_n,
                    next_strikes: 0,
                    next_isi_secs: round_tenths(next_isi),
                    next_lure_chance: round_hundredths(next_lure),
                    next_plateau_count: 0,
                    plateau_intervention: true,
                };
            }

            let next_n = (current_n + 1).min(self.max_n);
            for val in next_mod_n.values_mut() {
                *val = next_n;
            }
            // Gently cushion ISI when stepping up an integer N
            if self.adaptive_isi && next_n > current_n && next_isi < max_isi {
                next_isi = (next_isi + 0.2).min(max_isi);
            }
            // Gently scale lure density upward if user crushed lures (< 15% lure FA)
            if self.adaptive_lures && lure_fa < 15.0 {
                next_lure = (next_lure + 0.03).min(max_lure);
            }

            AdaptiveAdjustment {
                decision: ProgressionDecision::Advance,
                next_n,
                next_modality_n: next_mod_n,
                next_strikes: 0,
                next_isi_secs: round_tenths(next_isi),
                next_lure_chance: round_hundredths(next_lure),
                next_plateau_count: 0,
                plateau_intervention: false,
            }
        } else if is_fallback_level {
            let required = self.fallback_strikes_required.max(1);
            let updated_strikes = current_strikes.saturating_add(1);

            // First relax secondary axes (ISI/lures) before dropping N if strikes haven't maxed out
            if updated_strikes < required {
                if self.adaptive_isi && next_isi < max_isi {
                    next_isi = (next_isi + 0.2).min(max_isi);
                }
                if self.adaptive_lures && next_lure > min_lure {
                    next_lure = (next_lure - 0.04).max(min_lure);
                }
                return AdaptiveAdjustment {
                    decision: ProgressionDecision::Maintain,
                    next_n: current_n,
                    next_modality_n: next_mod_n,
                    next_strikes: updated_strikes,
                    next_isi_secs: round_tenths(next_isi),
                    next_lure_chance: round_hundredths(next_lure),
                    next_plateau_count: 0,
                    plateau_intervention: false,
                };
            }

            let next_n = current_n.saturating_sub(1).max(self.min_n);
            for val in next_mod_n.values_mut() {
                *val = next_n;
            }
            if self.adaptive_isi {
                next_isi = (next_isi + 0.2).min(max_isi);
            }
            if self.adaptive_lures {
                next_lure = (next_lure - 0.05).max(min_lure);
            }

            AdaptiveAdjustment {
                decision: if next_n < current_n {
                    ProgressionDecision::Fallback
                } else {
                    ProgressionDecision::Maintain
                },
                next_n,
                next_modality_n: next_mod_n,
                next_strikes: 0,
                next_isi_secs: round_tenths(next_isi),
                next_lure_chance: round_hundredths(next_lure),
                next_plateau_count: 0,
                plateau_intervention: false,
            }
        } else {
            // Optimal challenge / Maintain zone — apply Plateau Detection (Mangan 2026 WAND)
            let mut next_plateau = current_plateau_count.saturating_add(1);
            if next_plateau >= 3 && overall_d >= 1.5 {
                // Break plateau via secondary axis micro-escalation (ISI compression or lure increase)
                if self.adaptive_isi && next_isi > min_isi + 0.05 {
                    next_isi = (next_isi - 0.2).max(min_isi);
                    plateau_intervention = true;
                    next_plateau = 0;
                } else if self.adaptive_lures && next_lure < max_lure - 0.02 {
                    next_lure = (next_lure + 0.04).min(max_lure);
                    plateau_intervention = true;
                    next_plateau = 0;
                }
            }

            AdaptiveAdjustment {
                decision: ProgressionDecision::Maintain,
                next_n: current_n,
                next_modality_n: next_mod_n,
                next_strikes: current_strikes,
                next_isi_secs: round_tenths(next_isi),
                next_lure_chance: round_hundredths(next_lure),
                next_plateau_count: next_plateau,
                plateau_intervention,
            }
        }
    }

    fn evaluate_d_prime_1d(
        &self,
        current_n: usize,
        current_strikes: u8,
        d_prime: f32,
    ) -> (ProgressionDecision, usize, u8) {
        if d_prime >= self.d_prime_advance_threshold {
            let next_n = (current_n + 1).min(self.max_n);
            (ProgressionDecision::Advance, next_n, 0)
        } else if d_prime < self.d_prime_fallback_threshold && current_n > self.min_n {
            let required = self.fallback_strikes_required.max(1);
            let updated_strikes = current_strikes.saturating_add(1);
            if updated_strikes >= required {
                let next_n = current_n.saturating_sub(1).max(self.min_n);
                (ProgressionDecision::Fallback, next_n, 0)
            } else {
                (ProgressionDecision::Maintain, current_n, updated_strikes)
            }
        } else {
            (ProgressionDecision::Maintain, current_n, current_strikes)
        }
    }

    fn meets_advance(&self, score: &SessionScore) -> bool {
        match score.scoring_mode {
            ScoringMode::SignalDetection => score.overall_d_prime() >= self.d_prime_advance_threshold,
            ScoringMode::Standard | ScoringMode::Jaeggi => {
                score.overall_percent() >= self.advance_threshold
            }
        }
    }

    fn meets_fallback(&self, score: &SessionScore) -> bool {
        match score.scoring_mode {
            ScoringMode::SignalDetection => score.overall_d_prime() < self.d_prime_fallback_threshold,
            ScoringMode::Standard | ScoringMode::Jaeggi => {
                score.overall_percent() < self.fallback_threshold
            }
        }
    }

    fn modality_meets_advance(
        &self,
        m: &super::scoring::ModalityScore,
        mode: ScoringMode,
    ) -> bool {
        match mode {
            ScoringMode::SignalDetection => m.d_prime() >= self.d_prime_advance_threshold,
            ScoringMode::Standard | ScoringMode::Jaeggi => {
                m.score_percent(mode) >= self.advance_threshold
            }
        }
    }

    fn modality_meets_fallback(
        &self,
        m: &super::scoring::ModalityScore,
        mode: ScoringMode,
    ) -> bool {
        match mode {
            ScoringMode::SignalDetection => m.d_prime() < self.d_prime_fallback_threshold,
            ScoringMode::Standard | ScoringMode::Jaeggi => {
                m.score_percent(mode) < self.fallback_threshold
            }
        }
    }
}

fn round_tenths(v: f32) -> f32 {
    (v * 10.0).round() / 10.0
}

fn round_hundredths(v: f32) -> f32 {
    (v * 100.0).round() / 100.0
}
