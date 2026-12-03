use std::collections::{BTreeMap, BTreeSet};
use rand::seq::SliceRandom;
use rand::Rng;
use serde::{Deserialize, Serialize};

use super::modality::{
    opposite_position, ExecutiveRule, GameMode, ModalityKind, Stimulus, STIMULUS_POOL_SIZE,
};
use super::trial::{LureKind, Trial};

/// Formula controlling how many trials are generated for a session at level N.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrialCountFormula {
    /// Original Brain Workshop formula: `base_trials + N^2` (e.g. 24 at N=2, 29 at N=3).
    #[default]
    Quadratic,
    /// Original Jaeggi study formula: `base_trials + N` (e.g. 22 at N=2, 23 at N=3).
    Linear,
}

/// Parameters governing pseudo-random generation of stimuli in a session.
#[derive(Debug, Clone)]
pub struct GeneratorConfig {
    /// Baseline trial count excluding N-dependent padding (default: 20).
    pub base_trials: usize,
    /// Formula for total trials per session.
    pub trial_count_formula: TrialCountFormula,
    /// Probability of forcing a target match at `t - lookback_n` (default: 0.125).
    pub force_match_chance: f32,
    /// Probability of presenting an interference lure matching `N-1`, `N+1`, or `2N` (default: 0.18).
    pub lure_chance: f32,
    /// Whether each trial after the initial N baseline trials uses a dynamic `1..=N` lookback.
    pub variable_nback: bool,
    /// Active game mode governing rule-switching or cross-modal binding logic.
    pub game_mode: GameMode,
    /// Base trial duration in milliseconds (used to stamp per-trial timing).
    pub base_trial_duration_ms: u32,
    /// Symmetric Anti-Chunking ISI jitter in milliseconds (0 = fixed rhythmic pacing; e.g. 350 = ±350ms).
    pub isi_jitter_ms: u32,
    /// Minimum allowed trial duration in milliseconds when jitter is active.
    pub min_trial_duration_ms: u32,
    /// Probability of switching to `ExecutiveRule::OppositePosition` on post-baseline trials in `ExecutiveDual`.
    pub executive_switch_chance: f32,
}

impl Default for GeneratorConfig {
    fn default() -> Self {
        Self {
            base_trials: 20,
            trial_count_formula: TrialCountFormula::Quadratic,
            force_match_chance: 0.125,
            lure_chance: 0.18,
            variable_nback: false,
            game_mode: GameMode::Dual,
            base_trial_duration_ms: 3000,
            isi_jitter_ms: 0,
            min_trial_duration_ms: 1200,
            executive_switch_chance: 0.42,
        }
    }
}

pub struct SequenceGenerator {
    config: GeneratorConfig,
}

impl SequenceGenerator {
    pub fn new(config: GeneratorConfig) -> Self {
        Self { config }
    }

    /// Calculates total trials for a given N-level.
    pub fn total_trials(&self, n_level: usize) -> usize {
        let extra = match self.config.trial_count_formula {
            TrialCountFormula::Quadratic => n_level.saturating_mul(n_level),
            TrialCountFormula::Linear => n_level,
        };
        self.config.base_trials + extra
    }

    /// Generates a complete sequence of trials with uniform N across modalities.
    pub fn generate<R: Rng>(
        &self,
        rng: &mut R,
        n_level: usize,
        active_modalities: &[ModalityKind],
    ) -> Vec<Trial> {
        let n_level = n_level.max(1);
        let modality_n: BTreeMap<ModalityKind, usize> = active_modalities
            .iter()
            .map(|&m| (m, n_level))
            .collect();
        self.generate_with_modality_levels(rng, n_level, active_modalities, &modality_n)
    }

    /// Generates a complete sequence supporting Decoupled N-Back, Executive Rule-Switching,
    /// Cross-Modal Binding, explicit Lure tagging, and Anti-Chunking ISI Jitter.
    pub fn generate_with_modality_levels<R: Rng>(
        &self,
        rng: &mut R,
        primary_n: usize,
        active_modalities: &[ModalityKind],
        modality_n: &BTreeMap<ModalityKind, usize>,
    ) -> Vec<Trial> {
        let max_n = modality_n
            .values()
            .copied()
            .max()
            .unwrap_or(primary_n)
            .max(1);
        let total_trials = self.total_trials(max_n);

        if self.config.game_mode == GameMode::BindingDual {
            return self.generate_binding_dual(rng, max_n, total_trials);
        }

        // Precompute active executive rules for each trial (used in ExecutiveDual)
        let mut rules = vec![ExecutiveRule::Direct; total_trials];
        if self.config.game_mode == GameMode::ExecutiveDual {
            for rule in rules.iter_mut().skip(max_n) {
                if rng.gen::<f32>() < self.config.executive_switch_chance {
                    *rule = ExecutiveRule::OppositePosition;
                }
            }
        }

        // Precompute effective lookback distance per modality per trial.
        let mut lookbacks_by_mod: BTreeMap<ModalityKind, Vec<usize>> = BTreeMap::new();
        // Shared variable lookback schedule when variable_nback is active and modalities share N
        let mut shared_var_lookbacks = vec![0usize; total_trials];
        for slot in shared_var_lookbacks.iter_mut().skip(max_n) {
            *slot = if self.config.variable_nback && max_n > 1 {
                self.sample_variable_lookback(rng, max_n)
            } else {
                max_n
            };
        }

        let is_decoupled = active_modalities
            .iter()
            .map(|m| modality_n.get(m).copied().unwrap_or(primary_n).max(1))
            .collect::<BTreeSet<_>>()
            .len()
            > 1;

        for &kind in active_modalities {
            let m_n = modality_n.get(&kind).copied().unwrap_or(primary_n).max(1);
            let mut lbs = vec![0usize; total_trials];
            for i in m_n..total_trials {
                lbs[i] = if self.config.variable_nback && m_n > 1 {
                    if !is_decoupled && i >= max_n {
                        shared_var_lookbacks[i]
                    } else {
                        self.sample_variable_lookback(rng, m_n)
                    }
                } else {
                    m_n
                };
            }
            lookbacks_by_mod.insert(kind, lbs);
        }

        let mut modality_sequences: BTreeMap<ModalityKind, Vec<Stimulus>> = BTreeMap::new();
        for &kind in active_modalities {
            let m_n = modality_n.get(&kind).copied().unwrap_or(primary_n).max(1);
            let lbs = &lookbacks_by_mod[&kind];
            let seq = self.generate_modality_sequence(rng, kind, m_n, lbs, &rules);
            modality_sequences.insert(kind, seq);
        }

        let mut trials = Vec::with_capacity(total_trials);
        for i in 0..total_trials {
            let mut stimuli = BTreeMap::new();
            let mut targets = BTreeSet::new();
            let mut lures = BTreeMap::new();
            let mut mod_lbs = BTreeMap::new();
            let mut primary_lb = 0usize;
            let rule = rules[i];

            for &kind in active_modalities {
                let lb = lookbacks_by_mod[&kind][i];
                mod_lbs.insert(kind, lb);
                primary_lb = primary_lb.max(lb);

                let stim = modality_sequences[&kind][i];
                stimuli.insert(kind, stim);

                if lb > 0 && i >= lb {
                    let past_stim = modality_sequences[&kind][i - lb];
                    let is_target = Self::matches_under_rule(kind, stim, past_stim, rule);
                    if is_target {
                        targets.insert(kind);
                    } else if let Some(lure_kind) = self.classify_lure(
                        kind,
                        &modality_sequences[&kind],
                        i,
                        lb,
                        modality_n.get(&kind).copied().unwrap_or(primary_n).max(1),
                        rule,
                    ) {
                        lures.insert(kind, lure_kind);
                    }
                }
            }

            let mut trial = Trial::new(i, primary_lb, stimuli);
            trial.modality_lookbacks = mod_lbs;
            trial.rule = rule;
            trial.targets = targets;
            trial.lures = lures;
            trial.duration_ms = self.sample_trial_duration_ms(rng);
            trials.push(trial);
        }

        trials
    }

    /// Generates Cross-Modal Binding Dual N-Back trials:
    /// Both Position and Audio stimuli play every trial, evaluated on a single joint channel (`Position`).
    /// Target = BOTH Position and Audio match `N` trials back.
    /// Recombination Lure = exactly ONE of Position or Audio matches `N` trials back.
    fn generate_binding_dual<R: Rng>(
        &self,
        rng: &mut R,
        n_level: usize,
        total_trials: usize,
    ) -> Vec<Trial> {
        let mut pos_seq: Vec<Stimulus> = Vec::with_capacity(total_trials);
        let mut aud_seq: Vec<Stimulus> = Vec::with_capacity(total_trials);
        let mut lookbacks = vec![0usize; total_trials];

        for slot in lookbacks.iter_mut().skip(n_level) {
            *slot = if self.config.variable_nback && n_level > 1 {
                self.sample_variable_lookback(rng, n_level)
            } else {
                n_level
            };
        }

        // Target rate around 25% (force_match_chance boosted for joint conjunction, since natural chance is 1/64)
        let joint_target_chance = (self.config.force_match_chance + 0.14).clamp(0.18, 0.35);
        // Recombination lure rate scales with configured lure_chance
        let recomb_lure_chance = (self.config.lure_chance + 0.14).clamp(0.15, 0.45);

        for (i, &lb) in lookbacks.iter().enumerate() {
            if lb == 0 || i < lb {
                pos_seq.push(self.random_stimulus(rng, ModalityKind::Position));
                aud_seq.push(self.random_stimulus(rng, ModalityKind::Audio));
                continue;
            }

            let past_pos = pos_seq[i - lb];
            let past_aud = aud_seq[i - lb];
            let roll: f32 = rng.gen();

            if roll < joint_target_chance {
                // True joint binding target
                pos_seq.push(past_pos);
                aud_seq.push(past_aud);
            } else if roll < joint_target_chance + recomb_lure_chance {
                // Recombination lure: exactly one modality matches, the other differs
                if rng.gen_bool(0.5) {
                    pos_seq.push(past_pos);
                    aud_seq.push(self.random_stimulus_excluding(rng, ModalityKind::Audio, past_aud));
                } else {
                    pos_seq.push(self.random_stimulus_excluding(
                        rng,
                        ModalityKind::Position,
                        past_pos,
                    ));
                    aud_seq.push(past_aud);
                }
            } else {
                // Random non-target (may also naturally form a temporal lure)
                pos_seq.push(self.random_stimulus(rng, ModalityKind::Position));
                aud_seq.push(self.random_stimulus(rng, ModalityKind::Audio));
            }
        }

        let mut trials = Vec::with_capacity(total_trials);
        for i in 0..total_trials {
            let lb = lookbacks[i];
            let mut stimuli = BTreeMap::new();
            stimuli.insert(ModalityKind::Position, pos_seq[i]);
            stimuli.insert(ModalityKind::Audio, aud_seq[i]);

            let mut targets = BTreeSet::new();
            let mut lures = BTreeMap::new();
            let mut mod_lbs = BTreeMap::new();
            mod_lbs.insert(ModalityKind::Position, lb);

            if lb > 0 && i >= lb {
                let pos_match = pos_seq[i] == pos_seq[i - lb];
                let aud_match = aud_seq[i] == aud_seq[i - lb];
                if pos_match && aud_match {
                    targets.insert(ModalityKind::Position);
                } else if pos_match || aud_match {
                    lures.insert(ModalityKind::Position, LureKind::Recombination);
                } else {
                    // Check if joint pair appeared at N-1 or N+1
                    for dist in [lb.saturating_sub(1), lb + 1] {
                        if dist > 0 && dist != lb && i >= dist && pos_seq[i] == pos_seq[i - dist] && aud_seq[i] == aud_seq[i - dist] {
                            lures.insert(ModalityKind::Position, LureKind::Temporal(dist));
                            break;
                        }
                    }
                }
            }

            let mut trial = Trial::new(i, lb, stimuli);
            trial.modality_lookbacks = mod_lbs;
            trial.targets = targets;
            trial.lures = lures;
            trial.duration_ms = self.sample_trial_duration_ms(rng);
            trials.push(trial);
        }

        trials
    }

    fn matches_under_rule(
        kind: ModalityKind,
        current: Stimulus,
        past: Stimulus,
        rule: ExecutiveRule,
    ) -> bool {
        if kind == ModalityKind::Position && rule == ExecutiveRule::OppositePosition {
            if let (Stimulus::Position(cur_p), Stimulus::Position(past_p)) = (current, past) {
                return opposite_position(cur_p) == past_p;
            }
        }
        current == past
    }

    fn expected_target_stimulus(
        kind: ModalityKind,
        past: Stimulus,
        rule: ExecutiveRule,
    ) -> Stimulus {
        if kind == ModalityKind::Position && rule == ExecutiveRule::OppositePosition {
            if let Stimulus::Position(past_p) = past {
                return Stimulus::Position(opposite_position(past_p));
            }
        }
        past
    }

    /// Detects whether a non-target stimulus is an interference lure (RuleConflict or Temporal N±1 / 2N).
    fn classify_lure(
        &self,
        kind: ModalityKind,
        sequence: &[Stimulus],
        current_idx: usize,
        lookback: usize,
        n_level: usize,
        rule: ExecutiveRule,
    ) -> Option<LureKind> {
        let cur = sequence[current_idx];

        // Rule-conflict lure: under OppositePosition, an identical cell at `t - lookback` strongly triggers impulsive direct match
        if kind == ModalityKind::Position
            && rule == ExecutiveRule::OppositePosition
            && current_idx >= lookback
            && cur == sequence[current_idx - lookback]
        {
            return Some(LureKind::RuleConflict);
        }

        // Temporal near-miss lures (prioritize immediate neighbors N-1, N+1, then 2N)
        let mut distances = Vec::with_capacity(3);
        if lookback >= 2 {
            distances.push(lookback - 1);
        }
        distances.push(lookback + 1);
        if n_level >= 2 {
            distances.push(lookback + n_level);
        }

        for dist in distances {
            if dist > 0 && dist != lookback && current_idx >= dist && cur == sequence[current_idx - dist] {
                return Some(LureKind::Temporal(dist));
            }
        }
        None
    }

    /// Samples a variable lookback in `1..=n_level`, gently favoring larger distances like legacy Brain Workshop.
    fn sample_variable_lookback<R: Rng>(&self, rng: &mut R, n_level: usize) -> usize {
        let total_weight: usize = (1..=n_level).sum();
        let mut pick = rng.gen_range(0..total_weight);
        for candidate in 1..=n_level {
            if pick < candidate {
                return candidate;
            }
            pick -= candidate;
        }
        n_level
    }

    fn sample_trial_duration_ms<R: Rng>(&self, rng: &mut R) -> u32 {
        let base = self.config.base_trial_duration_ms.max(self.config.min_trial_duration_ms);
        if self.config.isi_jitter_ms == 0 {
            return base;
        }
        let jitter = self.config.isi_jitter_ms as i32;
        let offset = rng.gen_range(-jitter..=jitter);
        (base as i32 + offset).max(self.config.min_trial_duration_ms as i32) as u32
    }

    fn generate_modality_sequence<R: Rng>(
        &self,
        rng: &mut R,
        kind: ModalityKind,
        n_level: usize,
        lookbacks: &[usize],
        rules: &[ExecutiveRule],
    ) -> Vec<Stimulus> {
        let total_trials = lookbacks.len();
        let mut sequence = Vec::with_capacity(total_trials);

        for (i, &lookback) in lookbacks.iter().enumerate() {
            if lookback == 0 || i < lookback {
                sequence.push(self.random_stimulus(rng, kind));
                continue;
            }

            let rule = rules[i];
            let past_stim = sequence[i - lookback];
            let target_stim = Self::expected_target_stimulus(kind, past_stim, rule);

            // 1. Force match check
            if rng.gen::<f32>() < self.config.force_match_chance {
                sequence.push(target_stim);
                continue;
            }

            // 2. Interference lure check (RuleConflict in ExecutiveDual, or Temporal N-1 / N+1 / 2N)
            if self.config.lure_chance > 0.0 && rng.gen::<f32>() < self.config.lure_chance {
                if kind == ModalityKind::Position
                    && rule == ExecutiveRule::OppositePosition
                    && rng.gen_bool(0.45)
                {
                    // Inject rule-conflict lure (identical position when opposite is required)
                    sequence.push(past_stim);
                    continue;
                }
                if let Some(lure) =
                    self.pick_lure_stimulus(rng, &sequence, i, lookback, n_level, target_stim)
                {
                    sequence.push(lure);
                    continue;
                }
            }

            // 3. Natural random draw (uniform over 8 items, retaining natural 1/8 baseline probability)
            sequence.push(self.random_stimulus(rng, kind));
        }

        sequence
    }

    fn pick_lure_stimulus<R: Rng>(
        &self,
        rng: &mut R,
        sequence: &[Stimulus],
        current_idx: usize,
        lookback: usize,
        n_level: usize,
        target_stim: Stimulus,
    ) -> Option<Stimulus> {
        let mut candidate_distances: Vec<usize> = Vec::with_capacity(3);
        if lookback >= 2 {
            candidate_distances.push(lookback - 1);
        }
        candidate_distances.push(lookback + 1);
        if n_level >= 2 {
            candidate_distances.push(lookback + n_level);
        }
        candidate_distances.shuffle(rng);

        for dist in candidate_distances {
            if dist > 0 && dist != lookback && current_idx >= dist {
                let candidate = sequence[current_idx - dist];
                if candidate != target_stim {
                    return Some(candidate);
                }
            }
        }
        None
    }

    fn random_stimulus<R: Rng>(&self, rng: &mut R, kind: ModalityKind) -> Stimulus {
        let idx = rng.gen_range(0..STIMULUS_POOL_SIZE);
        Self::make_stimulus(kind, idx)
    }

    fn random_stimulus_excluding<R: Rng>(
        &self,
        rng: &mut R,
        kind: ModalityKind,
        excluded: Stimulus,
    ) -> Stimulus {
        let mut idx = rng.gen_range(0..STIMULUS_POOL_SIZE);
        let candidate = Self::make_stimulus(kind, idx);
        if candidate == excluded {
            idx = (idx + 1 + rng.gen_range(0..(STIMULUS_POOL_SIZE - 1))) % STIMULUS_POOL_SIZE;
        }
        Self::make_stimulus(kind, idx)
    }

    fn make_stimulus(kind: ModalityKind, idx: u8) -> Stimulus {
        match kind {
            ModalityKind::Position => Stimulus::Position(idx),
            ModalityKind::Color => Stimulus::Color(idx),
            ModalityKind::Image => Stimulus::Image(idx),
            ModalityKind::Audio => Stimulus::Audio(idx),
        }
    }
}
