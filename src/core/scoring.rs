use std::collections::BTreeMap;
use serde::{Deserialize, Serialize};

use super::modality::ModalityKind;
use super::trial::{ResponseEvaluation, Trial};

/// Evaluation formula used to compute session accuracy and progression decisions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScoringMode {
    /// Signal Detection Theory (SDT) discriminability `d'` (Hautus loglinear correction, Mangan 2026 WAND).
    #[default]
    SignalDetection,
    /// Legacy Brain Workshop scoring: `TP / (TP + FP + FN)` (ignores silent non-target trials).
    Standard,
    /// Jaeggi study scoring: `(TP + TN) / (TP + TN + FP + FN)` per modality; session score is the minimum.
    Jaeggi,
}

/// Actionable post-session cognitive diagnostic derived from SDT (`d'`, `c`), Lure FA rate, and RT.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionInsight {
    /// Significant impulsive errors on near-miss / conflict lures (Proactive Interference).
    HighLureInterference,
    /// Liberal response criterion (`c < -0.35`): too many false alarms relative to misses.
    ImpulsiveBias,
    /// Conservative response criterion (`c > 0.45`): withholding responses on valid targets.
    ConservativeBias,
    /// One sensory modality significantly lags behind the strongest modality.
    ModalityBottleneck(ModalityKind),
    /// Optimal ~85% challenge zone (high learning efficiency, Wilson et al. / Lintas et al. 2025).
    OptimalZone,
    /// Performance well above threshold; ready to escalate N, speed, or interference.
    MasteryReady,
    /// Overload / cognitive strain zone; easing difficulty preserves consolidation.
    OverloadStrain,
}

/// Performance statistics for a single modality across scored trials.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ModalityScore {
    pub hits: usize,
    pub misses: usize,
    pub false_alarms: usize,
    pub correct_rejections: usize,
    /// Number of scored non-target trials carrying an interference lure.
    pub lure_trials: usize,
    /// Number of false alarms specifically triggered on lure trials.
    pub lure_false_alarms: usize,
    /// Sum of reaction times (ms) for valid hits.
    pub hit_rt_sum_ms: u64,
    pub hit_rt_count: usize,
    /// Sum of reaction times (ms) for all recorded responses (hits + false alarms).
    pub all_rt_sum_ms: u64,
    pub all_rt_count: usize,
}

impl ModalityScore {
    /// Standard Brain Workshop score: `TP / (TP + FP + FN) * 100`.
    /// If there were zero targets and zero false alarms, returns `100.0`.
    pub fn standard_percent(&self) -> f32 {
        let denom = self.hits + self.misses + self.false_alarms;
        if denom == 0 {
            return 100.0;
        }
        (self.hits as f32 / denom as f32) * 100.0
    }

    /// Jaeggi protocol score: `(TP + TN) / (TP + TN + FP + FN) * 100`.
    pub fn jaeggi_percent(&self) -> f32 {
        let total = self.hits + self.misses + self.false_alarms + self.correct_rejections;
        if total == 0 {
            return 100.0;
        }
        let correct = self.hits + self.correct_rejections;
        (correct as f32 / total as f32) * 100.0
    }

    /// Loglinear-corrected hit rate (Hautus, 1995) avoiding infinite z-scores on 0% or 100%.
    pub fn corrected_hit_rate(&self) -> f64 {
        let targets = self.hits + self.misses;
        (self.hits as f64 + 0.5) / (targets as f64 + 1.0)
    }

    /// Loglinear-corrected false alarm rate (Hautus, 1995).
    pub fn corrected_fa_rate(&self) -> f64 {
        let non_targets = self.false_alarms + self.correct_rejections;
        (self.false_alarms as f64 + 0.5) / (non_targets as f64 + 1.0)
    }

    /// Signal Detection Theory discriminability index `d' = z(H) - z(FA)`.
    /// Separates genuine working memory sensitivity from response bias.
    pub fn d_prime(&self) -> f32 {
        let total = self.hits + self.misses + self.false_alarms + self.correct_rejections;
        if total == 0 {
            return 0.0;
        }
        let zh = inv_norm_cdf(self.corrected_hit_rate());
        let zf = inv_norm_cdf(self.corrected_fa_rate());
        (zh - zf) as f32
    }

    /// Signal Detection Theory response criterion `c = -0.5 * (z(H) + z(FA))`.
    /// Positive `c` = conservative (hesitant); negative `c` = liberal (impulsive).
    pub fn criterion_c(&self) -> f32 {
        let total = self.hits + self.misses + self.false_alarms + self.correct_rejections;
        if total == 0 {
            return 0.0;
        }
        let zh = inv_norm_cdf(self.corrected_hit_rate());
        let zf = inv_norm_cdf(self.corrected_fa_rate());
        (-0.5 * (zh + zf)) as f32
    }

    /// Maps `d'` to a normalized `0..100%` display/legacy score (`d' = 3.0 -> 100%`, `d' <= 0 -> 0%`).
    pub fn sdt_percent(&self) -> f32 {
        ((self.d_prime() / 3.0) * 100.0).clamp(0.0, 100.0)
    }

    /// Percentage (`0..100`) of lure trials that provoked an impulsive false alarm.
    pub fn lure_fa_percent(&self) -> Option<f32> {
        if self.lure_trials == 0 {
            None
        } else {
            Some((self.lure_false_alarms as f32 / self.lure_trials as f32) * 100.0)
        }
    }

    /// Mean reaction time (ms) across hit responses.
    pub fn mean_hit_rt_ms(&self) -> Option<f32> {
        if self.hit_rt_count == 0 {
            None
        } else {
            Some(self.hit_rt_sum_ms as f32 / self.hit_rt_count as f32)
        }
    }

    /// Mean reaction time (ms) across all responses.
    pub fn mean_rt_ms(&self) -> Option<f32> {
        if self.all_rt_count == 0 {
            None
        } else {
            Some(self.all_rt_sum_ms as f32 / self.all_rt_count as f32)
        }
    }

    pub fn score_percent(&self, mode: ScoringMode) -> f32 {
        match mode {
            ScoringMode::SignalDetection => self.sdt_percent(),
            ScoringMode::Standard => self.standard_percent(),
            ScoringMode::Jaeggi => self.jaeggi_percent(),
        }
    }

    pub fn total_errors(&self) -> usize {
        self.misses + self.false_alarms
    }
}

/// Consolidated performance score for a completed session across all active modalities.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionScore {
    pub n_level: usize,
    pub scoring_mode: ScoringMode,
    pub per_modality: BTreeMap<ModalityKind, ModalityScore>,
}

impl SessionScore {
    pub fn calculate(
        n_level: usize,
        scoring_mode: ScoringMode,
        active_modalities: &[ModalityKind],
        trials: &[Trial],
    ) -> Self {
        let mut per_modality = BTreeMap::new();

        for &kind in active_modalities {
            let mut score = ModalityScore::default();

            for trial in trials {
                // Respect per-modality lookback when decoupled, falling back to `n_level`.
                let lb = trial.lookback_for(kind);
                let is_scored = if trial.modality_lookbacks.contains_key(&kind) {
                    lb > 0 && trial.index >= lb
                } else {
                    trial.index >= n_level
                };
                if !is_scored {
                    continue;
                }

                let is_lure = trial.is_lure(kind);
                if is_lure {
                    score.lure_trials += 1;
                }

                let eval = trial.evaluate(kind);
                match eval {
                    ResponseEvaluation::Hit => {
                        score.hits += 1;
                        if let Some(rt) = trial.reaction_time_ms(kind) {
                            score.hit_rt_sum_ms += rt as u64;
                            score.hit_rt_count += 1;
                            score.all_rt_sum_ms += rt as u64;
                            score.all_rt_count += 1;
                        }
                    }
                    ResponseEvaluation::Miss => score.misses += 1,
                    ResponseEvaluation::FalseAlarm => {
                        score.false_alarms += 1;
                        if is_lure {
                            score.lure_false_alarms += 1;
                        }
                        if let Some(rt) = trial.reaction_time_ms(kind) {
                            score.all_rt_sum_ms += rt as u64;
                            score.all_rt_count += 1;
                        }
                    }
                    ResponseEvaluation::CorrectRejection => score.correct_rejections += 1,
                }
            }

            per_modality.insert(kind, score);
        }

        Self {
            n_level,
            scoring_mode,
            per_modality,
        }
    }

    /// Pooled SDT discriminability `d'` across all active modalities.
    pub fn overall_d_prime(&self) -> f32 {
        if self.per_modality.is_empty() {
            return 0.0;
        }
        let pooled = self.pooled_modality_score();
        pooled.d_prime()
    }

    /// Lowest `d'` across active modalities (useful for detecting bottleneck channels).
    pub fn min_d_prime(&self) -> f32 {
        self.per_modality
            .values()
            .map(ModalityScore::d_prime)
            .fold(f32::INFINITY, f32::min)
            .clamp(-5.0, 5.0)
    }

    /// Pooled SDT response criterion `c` across all active modalities.
    pub fn overall_criterion_c(&self) -> f32 {
        if self.per_modality.is_empty() {
            return 0.0;
        }
        self.pooled_modality_score().criterion_c()
    }

    /// Overall lure false alarm rate (`0..100%`) pooled across all active modalities.
    pub fn overall_lure_fa_percent(&self) -> Option<f32> {
        let total_lures: usize = self.per_modality.values().map(|s| s.lure_trials).sum();
        if total_lures == 0 {
            return None;
        }
        let total_lure_fa: usize = self
            .per_modality
            .values()
            .map(|s| s.lure_false_alarms)
            .sum();
        Some((total_lure_fa as f32 / total_lures as f32) * 100.0)
    }

    /// Overall mean reaction time (ms) across all responses in this session.
    pub fn overall_mean_rt_ms(&self) -> Option<f32> {
        let sum: u64 = self.per_modality.values().map(|s| s.all_rt_sum_ms).sum();
        let cnt: usize = self.per_modality.values().map(|s| s.all_rt_count).sum();
        if cnt == 0 {
            None
        } else {
            Some(sum as f32 / cnt as f32)
        }
    }

    fn pooled_modality_score(&self) -> ModalityScore {
        let mut pooled = ModalityScore::default();
        for s in self.per_modality.values() {
            pooled.hits += s.hits;
            pooled.misses += s.misses;
            pooled.false_alarms += s.false_alarms;
            pooled.correct_rejections += s.correct_rejections;
            pooled.lure_trials += s.lure_trials;
            pooled.lure_false_alarms += s.lure_false_alarms;
            pooled.hit_rt_sum_ms += s.hit_rt_sum_ms;
            pooled.hit_rt_count += s.hit_rt_count;
            pooled.all_rt_sum_ms += s.all_rt_sum_ms;
            pooled.all_rt_count += s.all_rt_count;
        }
        pooled
    }

    /// Overall session percentage following the configured `ScoringMode`.
    pub fn overall_percent(&self) -> f32 {
        if self.per_modality.is_empty() {
            return 100.0;
        }

        match self.scoring_mode {
            ScoringMode::SignalDetection => self.pooled_modality_score().sdt_percent(),
            ScoringMode::Standard => {
                // Legacy Brain Workshop pools TP and (FP + FN) across all active modalities.
                let total_hits: usize = self.per_modality.values().map(|s| s.hits).sum();
                let total_errors: usize = self.per_modality.values().map(|s| s.total_errors()).sum();
                let denom = total_hits + total_errors;
                if denom == 0 {
                    100.0
                } else {
                    (total_hits as f32 / denom as f32) * 100.0
                }
            }
            ScoringMode::Jaeggi => {
                // Legacy Jaeggi scoring takes the lowest individual modality accuracy.
                self.per_modality
                    .values()
                    .map(|s| s.jaeggi_percent())
                    .fold(100.0_f32, f32::min)
            }
        }
    }

    /// Generates an evidence-based metacognitive insight summarizing the dominant error source or zone.
    pub fn diagnostic_insight(&self) -> SessionInsight {
        let d_prime = self.overall_d_prime();
        let c = self.overall_criterion_c();
        let lure_fa = self.overall_lure_fa_percent().unwrap_or(0.0);

        // 1. Check proactive interference (high lure false alarm rate)
        if lure_fa >= 35.0 {
            return SessionInsight::HighLureInterference;
        }

        // 2. Check modality bottleneck when >= 2 modalities are active
        if self.per_modality.len() >= 2 {
            let mut min_mod: Option<(ModalityKind, f32)> = None;
            let mut max_d = f32::NEG_INFINITY;
            for (&kind, score) in &self.per_modality {
                let d = score.d_prime();
                if d > max_d {
                    max_d = d;
                }
                if min_mod.is_none_or(|(_, md)| d < md) {
                    min_mod = Some((kind, d));
                }
            }
            if let Some((weak_mod, min_d)) = min_mod {
                if max_d - min_d >= 0.85 && min_d < 1.8 {
                    return SessionInsight::ModalityBottleneck(weak_mod);
                }
            }
        }

        // 3. Check response criterion bias
        let pooled = self.pooled_modality_score();
        if c < -0.35 && pooled.false_alarms > pooled.misses {
            return SessionInsight::ImpulsiveBias;
        }
        if c > 0.45 && pooled.misses > pooled.false_alarms {
            return SessionInsight::ConservativeBias;
        }

        // 4. Cognitive load zones (Wilson 85% rule / Mangan 2026)
        if d_prime >= 2.2 {
            SessionInsight::MasteryReady
        } else if d_prime < 1.0 {
            SessionInsight::OverloadStrain
        } else {
            SessionInsight::OptimalZone
        }
    }
}

/// Rational approximation of the standard normal inverse CDF `Phi^-1(p)` (Acklam's algorithm).
/// Accurate to `< 1.15e-9` across `(0, 1)` with zero external dependencies.
pub fn inv_norm_cdf(p: f64) -> f64 {
    let p = p.clamp(1e-9, 1.0 - 1e-9);

    const A: [f64; 6] = [
        -3.969683028665376e+01,
        2.209460984245205e+02,
        -2.759285104469687e+02,
        1.383_577_518_672_69e2,
        -3.066479806614716e+01,
        2.506628277459239e+00,
    ];
    const B: [f64; 5] = [
        -5.447609879822406e+01,
        1.615858368580409e+02,
        -1.556989798598866e+02,
        6.680131188771972e+01,
        -1.328068155288572e+01,
    ];
    const C: [f64; 6] = [
        -7.784894002430293e-03,
        -3.223964580411365e-01,
        -2.400758277161838e+00,
        -2.549732539343734e+00,
        4.374664141464968e+00,
        2.938163982698783e+00,
    ];
    const D: [f64; 4] = [
        7.784695709041462e-03,
        3.224671290700398e-01,
        2.445134137142996e+00,
        3.754408661907416e+00,
    ];

    const P_LOW: f64 = 0.02425;
    const P_HIGH: f64 = 1.0 - P_LOW;

    if p < P_LOW {
        let q = (-2.0 * p.ln()).sqrt();
        (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    } else if p <= P_HIGH {
        let q = p - 0.5;
        let r = q * q;
        (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q
            / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    } else {
        let q = (-2.0 * (1.0 - p).ln()).sqrt();
        -(((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    }
}
