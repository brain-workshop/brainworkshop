pub mod generator;
pub mod modality;
pub mod progression;
pub mod scoring;
pub mod session;
pub mod trial;

pub use generator::{GeneratorConfig, SequenceGenerator, TrialCountFormula};
pub use modality::{
    opposite_position, outer_cell_index, ExecutiveRule, GameMode, ModalityKind, ShapeSet,
    Stimulus, CENTER_GRID_CELL, OUTER_GRID_CELLS, STIMULUS_POOL_SIZE,
};
pub use progression::{
    AdaptiveAdjustment, AdaptiveStrategy, ProgressionConfig, ProgressionDecision,
};
pub use scoring::{inv_norm_cdf, ModalityScore, ScoringMode, SessionInsight, SessionScore};
pub use session::{LiveFeedback, Session, SessionOutcome, SessionState, LEAD_IN_DURATION};
pub use trial::{LureKind, ResponseEvaluation, Trial};

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::time::Duration;

    #[test]
    fn test_position_never_uses_center_cell() {
        let gen = SequenceGenerator::new(GeneratorConfig::default());
        let mut rng = rand::thread_rng();
        let trials = gen.generate(&mut rng, 3, GameMode::Quad.modalities());
        assert_eq!(trials.len(), 20 + 9); // Quadratic: 20 + 3^2

        for trial in &trials {
            if let Some(Stimulus::Position(pos)) = trial.stimuli.get(&ModalityKind::Position) {
                assert!(*pos < STIMULUS_POOL_SIZE);
                assert_ne!(outer_cell_index(*pos), CENTER_GRID_CELL);
            }
        }
    }

    #[test]
    fn test_opposite_position_is_involution_without_fixed_points() {
        for p in 0..STIMULUS_POOL_SIZE {
            let opp = opposite_position(p);
            assert_ne!(opp, p, "180-degree opposite must never equal self");
            assert_eq!(opposite_position(opp), p, "opposite must be an involution");
        }
    }

    #[test]
    fn test_targets_and_variable_nback_annotations() {
        let config = GeneratorConfig {
            base_trials: 20,
            trial_count_formula: TrialCountFormula::Linear,
            force_match_chance: 0.4,
            lure_chance: 0.25,
            variable_nback: true,
            ..Default::default()
        };
        let generator = SequenceGenerator::new(config);
        let mut rng = rand::thread_rng();
        let modalities = GameMode::Triple.modalities();
        let n = 3;

        let trials = generator.generate(&mut rng, n, modalities);
        assert_eq!(trials.len(), 20 + n);

        for trial in trials.iter().take(n) {
            assert_eq!(trial.lookback_n, 0);
            assert!(trial.targets.is_empty());
        }

        for i in n..trials.len() {
            let lb = trials[i].lookback_n;
            assert!((1..=n).contains(&lb));
            for &m in modalities {
                let expected_match = trials[i].stimuli[&m] == trials[i - lb].stimuli[&m];
                assert_eq!(trials[i].targets.contains(&m), expected_match);
            }
        }
    }

    #[test]
    fn test_executive_dual_rule_switching_targets() {
        let config = GeneratorConfig {
            base_trials: 40,
            trial_count_formula: TrialCountFormula::Linear,
            force_match_chance: 0.35,
            lure_chance: 0.25,
            game_mode: GameMode::ExecutiveDual,
            executive_switch_chance: 0.5,
            ..Default::default()
        };
        let generator = SequenceGenerator::new(config);
        let mut rng = rand::thread_rng();
        let modalities = GameMode::ExecutiveDual.modalities();
        let n = 2;

        let trials = generator.generate(&mut rng, n, modalities);
        let mut saw_opposite = false;
        for i in n..trials.len() {
            if trials[i].rule == ExecutiveRule::OppositePosition {
                saw_opposite = true;
                if let (
                    Some(Stimulus::Position(cur_p)),
                    Some(Stimulus::Position(past_p)),
                ) = (
                    trials[i].stimuli.get(&ModalityKind::Position),
                    trials[i - n].stimuli.get(&ModalityKind::Position),
                ) {
                    assert_eq!(
                        trials[i].targets.contains(&ModalityKind::Position),
                        opposite_position(*cur_p) == *past_p
                    );
                }
            }
        }
        assert!(saw_opposite, "ExecutiveDual must generate OppositePosition rule-switch trials");
    }

    #[test]
    fn test_binding_dual_conjunction_targets_and_recombination_lures() {
        let config = GeneratorConfig {
            base_trials: 40,
            trial_count_formula: TrialCountFormula::Linear,
            force_match_chance: 0.25,
            lure_chance: 0.25,
            game_mode: GameMode::BindingDual,
            ..Default::default()
        };
        let generator = SequenceGenerator::new(config);
        let mut rng = rand::thread_rng();
        let modalities = GameMode::BindingDual.modalities();
        let n = 2;

        let trials = generator.generate(&mut rng, n, modalities);
        let mut saw_recomb_lure = false;
        for i in n..trials.len() {
            let pos_eq =
                trials[i].stimuli[&ModalityKind::Position] == trials[i - n].stimuli[&ModalityKind::Position];
            let aud_eq =
                trials[i].stimuli[&ModalityKind::Audio] == trials[i - n].stimuli[&ModalityKind::Audio];
            assert_eq!(trials[i].targets.contains(&ModalityKind::Position), pos_eq && aud_eq);
            if pos_eq ^ aud_eq {
                assert_eq!(
                    trials[i].lures.get(&ModalityKind::Position),
                    Some(&LureKind::Recombination)
                );
                saw_recomb_lure = true;
            }
        }
        assert!(saw_recomb_lure, "BindingDual must produce recombination lures");
    }

    #[test]
    fn test_sdt_d_prime_and_criterion_accuracy() {
        // Near-perfect sensitivity: 8 hits, 0 misses, 0 FA, 22 CR
        let high = ModalityScore {
            hits: 8,
            misses: 0,
            false_alarms: 0,
            correct_rejections: 22,
            ..Default::default()
        };
        assert!(high.d_prime() > 2.8, "Perfect detection should yield high d'");

        // Pure guessing / AFK: 0 hits, 8 misses, 0 FA, 22 CR -> low d' and high conservative c
        let afk = ModalityScore {
            hits: 0,
            misses: 8,
            false_alarms: 0,
            correct_rejections: 22,
            ..Default::default()
        };
        assert!(afk.d_prime() < 0.8, "AFK must yield low d'");
        assert!(afk.criterion_c() > 1.0, "AFK must show strong conservative bias c > 1");

        // Spamming every key: 8 hits, 0 misses, 22 FA, 0 CR -> low d' and strong liberal bias c < -1
        let spam = ModalityScore {
            hits: 8,
            misses: 0,
            false_alarms: 22,
            correct_rejections: 0,
            ..Default::default()
        };
        assert!(spam.d_prime() < 0.8, "Key spamming must yield low d'");
        assert!(spam.criterion_c() < -1.0, "Key spamming must show liberal bias c < -1");
    }

    #[test]
    fn test_decoupled_multi_axis_adaptation() {
        let mut per_mod = BTreeMap::new();
        // Position mastered (d' > 2.5), Audio moderate (d' ~ 1.4)
        per_mod.insert(
            ModalityKind::Position,
            ModalityScore {
                hits: 8,
                misses: 0,
                false_alarms: 0,
                correct_rejections: 20,
                ..Default::default()
            },
        );
        per_mod.insert(
            ModalityKind::Audio,
            ModalityScore {
                hits: 5,
                misses: 3,
                false_alarms: 3,
                correct_rejections: 17,
                ..Default::default()
            },
        );
        let score = SessionScore {
            n_level: 2,
            scoring_mode: ScoringMode::SignalDetection,
            per_modality: per_mod,
        };

        let prog = ProgressionConfig::default();
        let mut cur_mod_n = BTreeMap::new();
        cur_mod_n.insert(ModalityKind::Position, 2);
        cur_mod_n.insert(ModalityKind::Audio, 2);

        let adj = prog.evaluate_session(2, &cur_mod_n, 0, 3.0, 0.18, 0, &score);
        assert_eq!(adj.decision, ProgressionDecision::Advance);
        assert_eq!(adj.next_modality_n[&ModalityKind::Position], 3);
        assert_eq!(adj.next_modality_n[&ModalityKind::Audio], 2);
    }

    #[test]
    fn test_standard_scoring_blocks_afk_auto_promotion() {
        let config = GeneratorConfig {
            base_trials: 20,
            trial_count_formula: TrialCountFormula::Linear,
            force_match_chance: 0.5,
            lure_chance: 0.0,
            variable_nback: false,
            ..Default::default()
        };
        let generator = SequenceGenerator::new(config);
        let mut rng = rand::thread_rng();
        let modalities = GameMode::Dual.modalities();
        let trials = generator.generate(&mut rng, 2, modalities);

        // Participant never presses a single key (AFK)
        let score = SessionScore::calculate(2, ScoringMode::Standard, modalities, &trials);
        assert_eq!(
            score.overall_percent(),
            0.0,
            "AFK session with targets must score 0% under Standard Scoring"
        );
    }

    #[test]
    fn test_jaeggi_scoring_uses_lowest_modality() {
        let mut trials = vec![
            Trial::new(0, 0, Default::default()),
            Trial::new(1, 0, Default::default()),
        ];
        for i in 2..12 {
            let mut t = Trial::new(i, 2, Default::default());
            t.targets.insert(ModalityKind::Position);
            t.targets.insert(ModalityKind::Audio);
            // Perfect on Position, 50% on Audio
            t.record_response(ModalityKind::Position);
            if i < 7 {
                t.record_response(ModalityKind::Audio);
            }
            trials.push(t);
        }

        let score =
            SessionScore::calculate(2, ScoringMode::Jaeggi, GameMode::Dual.modalities(), &trials);
        assert!((score.overall_percent() - 50.0).abs() < 0.01);
    }

    #[test]
    fn test_three_strikes_fallback_and_advance_reset() {
        let prog = ProgressionConfig::default();

        // Strike 1
        let (d1, n1, s1) = prog.evaluate(3, 0, 40.0);
        assert_eq!((d1, n1, s1), (ProgressionDecision::Maintain, 3, 1));

        // Strike 2
        let (d2, n2, s2) = prog.evaluate(3, s1, 45.0);
        assert_eq!((d2, n2, s2), (ProgressionDecision::Maintain, 3, 2));

        // Strike 3 triggers fallback & resets strikes
        let (d3, n3, s3) = prog.evaluate(3, s2, 30.0);
        assert_eq!((d3, n3, s3), (ProgressionDecision::Fallback, 2, 0));

        // Advance resets strikes
        let (da, na, sa) = prog.evaluate(3, 2, 85.0);
        assert_eq!((da, na, sa), (ProgressionDecision::Advance, 4, 0));
    }

    #[test]
    fn test_session_lead_in_and_full_lifecycle() {
        let mut session = Session::new(
            GameMode::Dual,
            2,
            0,
            ScoringMode::Standard,
            GeneratorConfig {
                base_trials: 10,
                trial_count_formula: TrialCountFormula::Linear,
                ..Default::default()
            },
            ProgressionConfig::default(),
            Duration::from_millis(100),
            Duration::from_millis(30),
        );

        assert_eq!(session.state, SessionState::Idle);
        session.start();
        assert_eq!(session.state, SessionState::LeadIn);

        // Advance through 1.0s lead-in
        assert!(session.tick(LEAD_IN_DURATION));
        assert_eq!(session.state, SessionState::Running);
        assert_eq!(session.current_trial_idx, 0);
        assert!(session.is_stimulus_visible());

        // Complete all trials
        let total = session.trials.len();
        for _ in 0..total {
            session.record_response(ModalityKind::Position);
            session.tick(Duration::from_millis(100));
        }

        assert_eq!(session.state, SessionState::Finished);
        assert!(session.outcome.is_some());
    }
}
