use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use chrono::{DateTime, Duration as ChronoDuration, Local, NaiveDate, Timelike};
use serde::{Deserialize, Serialize};

use crate::core::{GameMode, ModalityKind};

/// Hour of day when daily stats roll over (matches legacy Brain Workshop `ROLLOVER_HOUR = 4`).
pub const ROLLOVER_HOUR: u32 = 4;

/// Represents a single historical training record in `stats.txt` or `<username>-stats.txt`.
#[derive(Debug, Clone)]
pub struct SessionStatRecord {
    pub timestamp: String,
    /// Calendar date adjusted by `ROLLOVER_HOUR` (4:00 AM cutoff).
    pub training_day: NaiveDate,
    pub mode_name: String,
    pub overall_percent: u32,
    pub mode_number: u32,
    pub n_level: u32,
    pub ticks: u32,
    pub trials: u32,
    pub is_manual: bool,
    pub session_number: u32,
    pub position_percent: u32,
    pub audio_percent: u32,
    pub color_percent: u32,
    pub image_percent: u32,
    pub duration_secs: f32,
    /// Research telemetry fields populated from companion `metrics.jsonl` (None for legacy CSV-only rows).
    pub d_prime: Option<f32>,
    pub criterion_c: Option<f32>,
    pub mean_rt_ms: Option<f32>,
    pub lure_fa_percent: Option<f32>,
    pub lure_chance: Option<f32>,
}

/// Rich per-session research telemetry persisted in companion JSONL without breaking legacy `stats.txt`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchMetricRecord {
    pub timestamp: String,
    pub mode_number: u32,
    pub mode_name: String,
    pub n_level: u32,
    pub modality_n: BTreeMap<String, usize>,
    pub overall_percent: u32,
    pub d_prime: f32,
    pub criterion_c: f32,
    pub mean_rt_ms: Option<f32>,
    pub lure_fa_percent: Option<f32>,
    pub trial_duration_secs: f32,
    pub lure_chance: f32,
    pub is_manual: bool,
}

/// Fatigue and spaced-practice assessment derived from today's session telemetry (Mangan 2026 WAND).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FatigueStatus {
    #[default]
    Fresh,
    /// Recommended distributed practice window reached (e.g. >= 15 sessions or >= 25 min today).
    RecommendedBreak,
    /// Objective performance dip detected today (`d'` dropped >= 0.45 or RT slowed >= 120ms vs early baseline).
    FatigueDetected,
}

/// Summary of training completed during the current training day (with 4:00 AM rollover).
#[derive(Debug, Clone, Copy, Default)]
pub struct TodaySummary {
    pub sessions: usize,
    pub total_seconds: u32,
    pub fatigue: FatigueStatus,
}

/// Daily aggregated progression data point for the Daily Progress Graph.
#[derive(Debug, Clone)]
pub struct DailyProgressPoint {
    pub date: NaiveDate,
    pub mean_score: f64,
    pub max_score: f64,
    pub session_count: usize,
}

/// Computes the Brain Workshop training day (sessions before 4:00 AM count toward the previous day).
pub fn training_day_for(date: NaiveDate, hour: u32) -> NaiveDate {
    if hour < ROLLOVER_HOUR {
        date - ChronoDuration::days(1)
    } else {
        date
    }
}

pub fn current_training_day(now: DateTime<Local>) -> NaiveDate {
    training_day_for(now.date_naive(), now.hour())
}

/// Summarizes today's sessions, elapsed training seconds, and cognitive fatigue status.
pub fn summarize_today(records: &[SessionStatRecord], now: DateTime<Local>) -> TodaySummary {
    let today = current_training_day(now);
    let mut summary = TodaySummary::default();
    let mut today_d_primes: Vec<f32> = Vec::new();
    let mut today_rts: Vec<f32> = Vec::new();

    for rec in records {
        if rec.training_day == today {
            summary.sessions += 1;
            summary.total_seconds += rec.duration_secs.round().max(0.0) as u32;
            if let Some(d) = rec.d_prime {
                today_d_primes.push(d);
            }
            if let Some(rt) = rec.mean_rt_ms {
                today_rts.push(rt);
            }
        }
    }

    // Detect objective cognitive fatigue (comparing recent 3 sessions vs first 3 baseline sessions today)
    let mut fatigued = false;
    if today_d_primes.len() >= 6 {
        let early_d: f32 = today_d_primes[..3].iter().sum::<f32>() / 3.0;
        let late_d: f32 = today_d_primes[today_d_primes.len() - 3..].iter().sum::<f32>() / 3.0;
        if early_d - late_d >= 0.45 {
            fatigued = true;
        }
    }
    if today_rts.len() >= 6 {
        let early_rt: f32 = today_rts[..3].iter().sum::<f32>() / 3.0;
        let late_rt: f32 = today_rts[today_rts.len() - 3..].iter().sum::<f32>() / 3.0;
        if late_rt - early_rt >= 140.0 {
            fatigued = true;
        }
    }

    summary.fatigue = if fatigued {
        FatigueStatus::FatigueDetected
    } else if summary.sessions >= 15 || summary.total_seconds >= 25 * 60 {
        FatigueStatus::RecommendedBreak
    } else {
        FatigueStatus::Fresh
    };

    summary
}

/// Aggregates standard (non-manual) sessions by day for the selected mode using continuous score `N + accuracy/100`.
pub fn aggregate_daily_progress(
    records: &[SessionStatRecord],
    mode_filter: Option<GameMode>,
) -> Vec<DailyProgressPoint> {
    let mut by_day: BTreeMap<NaiveDate, Vec<f64>> = BTreeMap::new();

    for rec in records {
        if rec.is_manual {
            continue;
        }
        if let Some(mode) = mode_filter {
            if rec.mode_number != mode.mode_number() {
                continue;
            }
        }
        let composite = rec.n_level as f64 + (rec.overall_percent.min(100) as f64 / 100.0);
        by_day.entry(rec.training_day).or_default().push(composite);
    }

    by_day
        .into_iter()
        .map(|(date, scores)| {
            let count = scores.len();
            let sum: f64 = scores.iter().sum();
            let max = scores.iter().copied().fold(0.0_f64, f64::max);
            DailyProgressPoint {
                date,
                mean_score: sum / count as f64,
                max_score: max,
                session_count: count,
            }
        })
        .collect()
}

pub struct StatsStorage {
    file_path: PathBuf,
    metrics_path: PathBuf,
}

impl StatsStorage {
    pub fn new<P: AsRef<Path>>(data_dir: P, filename: &str) -> Self {
        let dir = data_dir.as_ref();
        let path = dir.join(filename);
        let metrics_name = if let Some(prefix) = filename.strip_suffix("-stats.txt") {
            format!("{}-metrics.jsonl", prefix)
        } else {
            "metrics.jsonl".to_string()
        };
        let metrics_path = dir.join(metrics_name);
        Self {
            file_path: path,
            metrics_path,
        }
    }

    fn load_research_metrics_map(&self) -> BTreeMap<(String, u32), ResearchMetricRecord> {
        let mut map = BTreeMap::new();
        let Ok(file) = File::open(&self.metrics_path) else {
            return map;
        };
        let reader = BufReader::new(file);
        for line in reader.lines().map_while(Result::ok) {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Ok(rec) = serde_json::from_str::<ResearchMetricRecord>(trimmed) {
                map.insert((rec.timestamp.clone(), rec.mode_number), rec);
            }
        }
        map
    }

    /// Parses existing records from the profile's stats file, enriched with companion research metrics.
    pub fn load_records(&self) -> Vec<SessionStatRecord> {
        let mut records = Vec::new();
        if !self.file_path.exists() {
            return records;
        }

        let metrics_map = self.load_research_metrics_map();

        let file = match File::open(&self.file_path) {
            Ok(f) => f,
            Err(_) => return records,
        };

        let reader = BufReader::new(file);
        for line in reader.lines().map_while(Result::ok) {
            let line = line.trim();
            if line.is_empty() || !line.starts_with(|c: char| c.is_ascii_digit()) {
                continue;
            }

            let separator = if line.contains('\t') { '\t' } else { ',' };
            let parts: Vec<&str> = line.split(separator).collect();
            if parts.len() < 9 {
                continue;
            }

            let timestamp = parts[0].to_string();
            let raw_date = if timestamp.len() >= 10 {
                NaiveDate::parse_from_str(&timestamp[0..10], "%Y-%m-%d")
                    .unwrap_or_else(|_| Local::now().date_naive())
            } else {
                Local::now().date_naive()
            };
            let hour: u32 = if timestamp.len() >= 13 {
                timestamp[11..13].parse().unwrap_or(12)
            } else {
                12
            };
            let training_day = training_day_for(raw_date, hour);

            let mode_name = parts[1].to_string();
            let overall_percent = parts[2].parse().unwrap_or(0);
            let mode_number = parts[3].parse().unwrap_or(2);
            let n_level = parts[4].parse().unwrap_or(2);
            let ticks = parts[5].parse().unwrap_or(30);
            let trials = parts[6].parse().unwrap_or(20);
            let is_manual = parts[7].parse::<u32>().unwrap_or(0) != 0;
            let session_number = parts[8].parse().unwrap_or(0);

            let position_percent = parts.get(9).and_then(|s| s.parse().ok()).unwrap_or(0);
            let audio_percent = parts.get(10).and_then(|s| s.parse().ok()).unwrap_or(0);
            let color_percent = parts.get(11).and_then(|s| s.parse().ok()).unwrap_or(0);
            let image_percent = parts.get(15).and_then(|s| s.parse().ok()).unwrap_or(0);

            let fallback_duration = (ticks as f32) * 0.1 * (trials as f32);
            let duration_secs = parts
                .get(25)
                .and_then(|s| s.parse::<f32>().ok())
                .filter(|&d| d > 0.0)
                .unwrap_or(fallback_duration);

            let metrics = metrics_map.get(&(timestamp.clone(), mode_number));

            records.push(SessionStatRecord {
                timestamp,
                training_day,
                mode_name,
                overall_percent,
                mode_number,
                n_level,
                ticks,
                trials,
                is_manual,
                session_number,
                position_percent,
                audio_percent,
                color_percent,
                image_percent,
                duration_secs,
                d_prime: metrics.map(|m| m.d_prime),
                criterion_c: metrics.map(|m| m.criterion_c),
                mean_rt_ms: metrics.and_then(|m| m.mean_rt_ms),
                lure_fa_percent: metrics.and_then(|m| m.lure_fa_percent),
                lure_chance: metrics.map(|m| m.lure_chance),
            });
        }

        records
    }

    /// Appends a completed session adhering strictly to the 27-column legacy Brain Workshop stats format.
    #[allow(clippy::too_many_arguments)]
    pub fn append_record(
        &self,
        now: DateTime<Local>,
        mode_name: &str,
        overall_percent: u32,
        mode_number: u32,
        n_level: u32,
        ticks: u32,
        trials: u32,
        is_manual: bool,
        session_num: u32,
        position_percent: u32,
        audio_percent: u32,
        color_percent: u32,
        image_percent: u32,
        duration_secs: f32,
    ) -> std::io::Result<SessionStatRecord> {
        self.append_record_with_metrics(
            now,
            mode_name,
            overall_percent,
            mode_number,
            n_level,
            &BTreeMap::new(),
            ticks,
            trials,
            is_manual,
            session_num,
            position_percent,
            audio_percent,
            color_percent,
            image_percent,
            duration_secs,
            None,
            None,
            None,
            None,
            None,
        )
    }

    /// Appends both a 27-column legacy `stats.txt` line and a rich JSONL research telemetry record.
    #[allow(clippy::too_many_arguments)]
    pub fn append_record_with_metrics(
        &self,
        now: DateTime<Local>,
        mode_name: &str,
        overall_percent: u32,
        mode_number: u32,
        n_level: u32,
        modality_n: &BTreeMap<ModalityKind, usize>,
        ticks: u32,
        trials: u32,
        is_manual: bool,
        session_num: u32,
        position_percent: u32,
        audio_percent: u32,
        color_percent: u32,
        image_percent: u32,
        duration_secs: f32,
        d_prime: Option<f32>,
        criterion_c: Option<f32>,
        mean_rt_ms: Option<f32>,
        lure_fa_percent: Option<f32>,
        lure_chance: Option<f32>,
    ) -> std::io::Result<SessionStatRecord> {
        if let Some(parent) = self.file_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.file_path)?;

        let timestamp = now.format("%Y-%m-%d %H:%M:%S").to_string();
        let manual_flag = if is_manual { 1 } else { 0 };

        // Legacy Brain Workshop CSV schema (27 columns):
        // 0:date, 1:modename, 2:percent, 3:mode, 4:n, 5:ticks, 6:trials, 7:manual, 8:session,
        // 9:pos1, 10:aud, 11:color, 12:visvis, 13:audiovis, 14:arith, 15:image,
        // 16..24:other legacy modalities (0), 25:duration_secs, 26:0
        let line = format!(
            "{},{},{},{},{},{},{},{},{},{},{},{},0,0,0,{},0,0,0,0,0,0,0,0,0,{:.1},0\n",
            timestamp,
            mode_name,
            overall_percent,
            mode_number,
            n_level,
            ticks,
            trials,
            manual_flag,
            session_num,
            position_percent,
            audio_percent,
            color_percent,
            image_percent,
            duration_secs
        );

        file.write_all(line.as_bytes())?;
        file.flush()?;

        // Append companion research metrics if SDT data is supplied
        if let (Some(dp), Some(cc)) = (d_prime, criterion_c) {
            let mut mod_n_str = BTreeMap::new();
            for (&kind, &mn) in modality_n {
                let key = match kind {
                    ModalityKind::Position => "position",
                    ModalityKind::Color => "color",
                    ModalityKind::Image => "image",
                    ModalityKind::Audio => "audio",
                };
                mod_n_str.insert(key.to_string(), mn);
            }
            let metric_rec = ResearchMetricRecord {
                timestamp: timestamp.clone(),
                mode_number,
                mode_name: mode_name.to_string(),
                n_level,
                modality_n: mod_n_str,
                overall_percent,
                d_prime: dp,
                criterion_c: cc,
                mean_rt_ms,
                lure_fa_percent,
                trial_duration_secs: (ticks as f32) * 0.1,
                lure_chance: lure_chance.unwrap_or(0.18),
                is_manual,
            };
            if let Ok(mut mf) = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.metrics_path)
            {
                if let Ok(json_line) = serde_json::to_string(&metric_rec) {
                    let _ = writeln!(mf, "{}", json_line);
                    let _ = mf.flush();
                }
            }
        }

        Ok(SessionStatRecord {
            timestamp,
            training_day: current_training_day(now),
            mode_name: mode_name.to_string(),
            overall_percent,
            mode_number,
            n_level,
            ticks,
            trials,
            is_manual,
            session_number: session_num,
            position_percent,
            audio_percent,
            color_percent,
            image_percent,
            duration_secs,
            d_prime,
            criterion_c,
            mean_rt_ms,
            lure_fa_percent,
            lure_chance,
        })
    }
}
