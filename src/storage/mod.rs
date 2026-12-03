pub mod profile;
pub mod stats;

pub use profile::{
    KeyBindings, ModeProgress, ProfileManager, ThemeMode, UserDataBundle, UserProfile,
};
pub use stats::{
    aggregate_daily_progress, current_training_day, summarize_today, training_day_for,
    DailyProgressPoint, FatigueStatus, ResearchMetricRecord, SessionStatRecord, StatsStorage,
    TodaySummary, ROLLOVER_HOUR,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::GameMode;
    use chrono::{Local, NaiveDate};

    #[test]
    fn test_profile_creation_and_active_persistence() {
        let temp_dir =
            std::env::temp_dir().join(format!("bw_test_prof_{}", rand::random::<u32>()));
        {
            let mut mgr = ProfileManager::new(&temp_dir);
            let mut prof = mgr.load_profile("alice");
            prof.set_mode_progress(GameMode::Dual, 4, 1);
            prof.set_mode_progress(GameMode::Quad, 2, 0);
            prof.language = "en".to_string();
            mgr.save_profile(&prof).expect("Failed to save profile");
            mgr.set_active_username("alice");
        }

        // Re-instantiate ProfileManager to verify active user persistence across restarts
        let mgr2 = ProfileManager::new(&temp_dir);
        let loaded = mgr2.load_active_profile();
        assert_eq!(loaded.username, "alice");
        assert_eq!(loaded.mode_n(GameMode::Dual), 4);
        assert_eq!(loaded.mode_strikes(GameMode::Dual), 1);
        assert_eq!(loaded.mode_n(GameMode::Quad), 2);
        assert_eq!(loaded.stats_filename(), "alice-stats.txt");
        assert_eq!(UserProfile::stats_filename_for("default"), "stats.txt");

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_legacy_stats_roundtrip_and_rollover() {
        let temp_dir =
            std::env::temp_dir().join(format!("bw_test_stats_{}", rand::random::<u32>()));
        let storage = StatsStorage::new(&temp_dir, "stats.txt");

        let now = Local::now();
        storage
            .append_record(now, "Q3B", 85, 28, 3, 30, 29, false, 1, 90, 80, 88, 82, 87.0)
            .expect("Failed to append stats");

        let records = storage.load_records();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].mode_name, "Q3B");
        assert_eq!(records[0].mode_number, 28);
        assert_eq!(records[0].overall_percent, 85);
        assert_eq!(records[0].n_level, 3);
        assert_eq!(records[0].position_percent, 90);
        assert_eq!(records[0].audio_percent, 80);
        assert_eq!(records[0].color_percent, 88);
        assert_eq!(records[0].image_percent, 82);
        assert!((records[0].duration_secs - 87.0).abs() < 0.2);

        // Verify 4:00 AM rollover rule
        let d = NaiveDate::from_ymd_opt(2026, 5, 10).unwrap();
        assert_eq!(
            training_day_for(d, 3),
            NaiveDate::from_ymd_opt(2026, 5, 9).unwrap()
        );
        assert_eq!(training_day_for(d, 4), d);

        let daily = aggregate_daily_progress(&records, Some(GameMode::Quad));
        assert_eq!(daily.len(), 1);
        assert!((daily[0].mean_score - 3.85).abs() < 0.001);

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_research_metrics_jsonl_roundtrip_and_fatigue_detection() {
        use crate::core::ModalityKind;
        use chrono::Duration as ChronoDuration;
        use std::collections::BTreeMap;

        let temp_dir =
            std::env::temp_dir().join(format!("bw_test_metrics_{}", rand::random::<u32>()));
        let storage = StatsStorage::new(&temp_dir, "stats.txt");

        let mut mod_n = BTreeMap::new();
        mod_n.insert(ModalityKind::Position, 3);
        mod_n.insert(ModalityKind::Audio, 2);

        let base_time = Local::now();
        // 3 fresh early sessions (high d', fast RT) + 3 fatigued late sessions (low d', slow RT)
        for i in 0..6 {
            let t = base_time + ChronoDuration::seconds(i * 10);
            let (dp, rt) = if i < 3 { (2.4, 580.0) } else { (1.5, 780.0) };
            storage
                .append_record_with_metrics(
                    t,
                    "ED3B",
                    80,
                    30,
                    3,
                    &mod_n,
                    28,
                    29,
                    false,
                    (i + 1) as u32,
                    85,
                    75,
                    0,
                    0,
                    81.2,
                    Some(dp),
                    Some(0.1),
                    Some(rt),
                    Some(15.0),
                    Some(0.22),
                )
                .expect("Failed to append metrics record");
        }

        let loaded = storage.load_records();
        assert_eq!(loaded.len(), 6);
        assert!((loaded[0].d_prime.unwrap() - 2.4).abs() < 0.001);
        assert!((loaded[5].mean_rt_ms.unwrap() - 780.0).abs() < 0.01);
        assert!((loaded[0].lure_fa_percent.unwrap() - 15.0).abs() < 0.01);

        let summary = summarize_today(&loaded, base_time + ChronoDuration::seconds(60));
        assert_eq!(summary.sessions, 6);
        assert_eq!(summary.fatigue, FatigueStatus::FatigueDetected);

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_profile_export_import_and_reset_defaults() {
        let temp_dir =
            std::env::temp_dir().join(format!("bw_test_cfg_{}", rand::random::<u32>()));
        std::fs::create_dir_all(&temp_dir).expect("create temp dir");
        let export_path = temp_dir.join("exported.json");

        let mut source = UserProfile {
            username: "source_user".to_string(),
            game_mode: GameMode::ExecutiveDual,
            lure_chance: 0.30,
            sound_volume: 0.45,
            theme_mode: ThemeMode::Light,
            language: "en".to_string(),
            ..UserProfile::default()
        };
        source.set_mode_progress(GameMode::ExecutiveDual, 5, 1);
        source.export_to_path(&export_path).expect("export config");

        let mut target = UserProfile {
            username: "target_user".to_string(),
            total_sessions: 12,
            ..UserProfile::default()
        };
        target.import_from_path(&export_path).expect("import config");
        assert_eq!(target.username, "target_user");
        assert_eq!(target.game_mode, GameMode::ExecutiveDual);
        assert!((target.lure_chance - 0.30).abs() < 1e-4);
        assert_eq!(target.language, "en");
        assert_eq!(target.mode_n(GameMode::ExecutiveDual), 5);

        target.reset_settings_to_default();
        assert_eq!(target.username, "target_user");
        assert_eq!(target.game_mode, GameMode::Dual);
        assert!((target.lure_chance - 0.18).abs() < 1e-4);
        assert_eq!(target.theme_mode, ThemeMode::System);
        assert_eq!(target.language, "zh");
        assert!(target.adaptive_lures);
        // Progression is preserved across settings reset
        assert_eq!(target.mode_n(GameMode::ExecutiveDual), 5);

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_user_data_backup_restore_and_profile_deletion() {
        let temp_dir =
            std::env::temp_dir().join(format!("bw_test_userdata_{}", rand::random::<u32>()));
        let mut mgr = ProfileManager::new(&temp_dir);

        let mut alice = mgr.load_profile("alice");
        alice.set_mode_progress(GameMode::Dual, 4, 0);
        alice.total_sessions = 3;
        mgr.save_profile(&alice).expect("save alice");

        let alice_stats = StatsStorage::new(&temp_dir, &alice.stats_filename());
        alice_stats
            .append_record(Local::now(), "D4B", 88, 2, 4, 36, 36, false, 1, 90, 86, 0, 0, 108.0)
            .expect("append alice record");

        let backup_path = temp_dir.join("alice-backup.json");
        mgr.export_user_data(&alice, &backup_path)
            .expect("export user data");

        // Switch active profile to bob and restore alice's backup into bob
        mgr.set_active_username("bob");
        let mut bob = mgr.load_profile("bob");
        mgr.import_user_data(&mut bob, &backup_path)
            .expect("import user data");
        assert_eq!(bob.username, "bob");
        assert_eq!(bob.mode_n(GameMode::Dual), 4);
        assert_eq!(bob.total_sessions, 3);

        let bob_stats = StatsStorage::new(&temp_dir, &bob.stats_filename());
        let bob_records = bob_stats.load_records();
        assert_eq!(bob_records.len(), 1);
        assert_eq!(bob_records[0].mode_name, "D4B");

        // Deleting active profile bob must be rejected; deleting inactive alice succeeds
        assert!(mgr.delete_profile("bob").is_err());
        mgr.delete_profile("alice").expect("delete alice");
        assert!(!mgr.list_profiles().iter().any(|u| u == "alice"));
        assert!(!temp_dir.join("alice-stats.txt").exists());

        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}
