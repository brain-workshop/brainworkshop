use std::collections::{BTreeMap, BTreeSet};
use serde::{Deserialize, Serialize};

use super::modality::{ExecutiveRule, ModalityKind, Stimulus};

/// Classification of a participant's response for a given modality in a trial.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResponseEvaluation {
    /// Correctly reported a match that existed.
    Hit,
    /// Failed to report a match that existed.
    Miss,
    /// Reported a match when none existed.
    FalseAlarm,
    /// Correctly remained silent when no match existed.
    CorrectRejection,
}

/// Categorization of an interference lure presented on a non-target trial.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LureKind {
    /// Temporal near-miss lure matching an item at a non-target lag (e.g. `N-1`, `N+1`, or `2N`).
    Temporal(usize),
    /// Rule-conflict lure in Executive N-Back (e.g. direct identical position when `OppositePosition` rule is active).
    RuleConflict,
    /// Cross-modal recombination lure in Binding N-Back (one modality matches `N` back, the other does not).
    Recombination,
}

/// Represents a single presentation event within a training session.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trial {
    pub index: usize,
    /// Effective primary lookback distance N for this trial (0 for initial baseline trials).
    pub lookback_n: usize,
    /// Per-modality lookback distance (supports Decoupled N-Back where channels run at independent N levels).
    pub modality_lookbacks: BTreeMap<ModalityKind, usize>,
    /// Active rule for Executive N-Back (`Direct` for standard modes).
    pub rule: ExecutiveRule,
    /// Stimuli presented across active modalities in this trial.
    pub stimuli: BTreeMap<ModalityKind, Stimulus>,
    /// Modalities where the stimulus matches according to the active rule and lookback.
    pub targets: BTreeSet<ModalityKind>,
    /// Non-target interference lures detected or injected on this trial, keyed by modality.
    pub lures: BTreeMap<ModalityKind, LureKind>,
    /// Modalities for which the participant signaled a match.
    pub user_responses: BTreeSet<ModalityKind>,
    /// Reaction time in milliseconds from trial onset for each modality's first response.
    pub response_times_ms: BTreeMap<ModalityKind, u32>,
    /// Allocated duration of this trial in milliseconds (supports Anti-Chunking ISI Jitter).
    pub duration_ms: u32,
}

impl Trial {
    pub fn new(index: usize, lookback_n: usize, stimuli: BTreeMap<ModalityKind, Stimulus>) -> Self {
        Self {
            index,
            lookback_n,
            modality_lookbacks: BTreeMap::new(),
            rule: ExecutiveRule::Direct,
            stimuli,
            targets: BTreeSet::new(),
            lures: BTreeMap::new(),
            user_responses: BTreeSet::new(),
            response_times_ms: BTreeMap::new(),
            duration_ms: 3000,
        }
    }

    pub fn lookback_for(&self, kind: ModalityKind) -> usize {
        self.modality_lookbacks
            .get(&kind)
            .copied()
            .unwrap_or(self.lookback_n)
    }

    pub fn is_scored_for(&self, kind: ModalityKind) -> bool {
        let lb = self.lookback_for(kind);
        lb > 0 && self.index >= lb
    }

    pub fn record_response(&mut self, kind: ModalityKind) {
        self.record_response_at(kind, None);
    }

    pub fn record_response_at(&mut self, kind: ModalityKind, reaction_time_ms: Option<u32>) {
        if self.user_responses.insert(kind) {
            if let Some(rt) = reaction_time_ms {
                self.response_times_ms.insert(kind, rt);
            }
        }
    }

    pub fn is_target(&self, kind: ModalityKind) -> bool {
        self.targets.contains(&kind)
    }

    pub fn is_lure(&self, kind: ModalityKind) -> bool {
        self.lures.contains_key(&kind)
    }

    pub fn has_user_response(&self, kind: ModalityKind) -> bool {
        self.user_responses.contains(&kind)
    }

    pub fn reaction_time_ms(&self, kind: ModalityKind) -> Option<u32> {
        self.response_times_ms.get(&kind).copied()
    }

    pub fn evaluate(&self, kind: ModalityKind) -> ResponseEvaluation {
        let is_target = self.is_target(kind);
        let responded = self.has_user_response(kind);

        match (is_target, responded) {
            (true, true) => ResponseEvaluation::Hit,
            (true, false) => ResponseEvaluation::Miss,
            (false, true) => ResponseEvaluation::FalseAlarm,
            (false, false) => ResponseEvaluation::CorrectRejection,
        }
    }
}
