use std::collections::BTreeMap;

use crate::audio::SoundPack;
use crate::core::{
    AdaptiveStrategy, GameMode, ModalityKind, ScoringMode, SessionInsight, ShapeSet,
    TrialCountFormula,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    English,
    Chinese,
}

impl Language {
    pub fn from_code(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "zh" | "chinese" | "zh-cn" => Self::Chinese,
            _ => Self::English,
        }
    }
}

pub struct I18n;

impl I18n {
    pub fn nav_training(lang: Language) -> &'static str {
        match lang {
            Language::English => "Training",
            Language::Chinese => "训练",
        }
    }

    pub fn nav_graph(lang: Language) -> &'static str {
        match lang {
            Language::English => "Progress",
            Language::Chinese => "趋势",
        }
    }

    pub fn nav_config(lang: Language) -> &'static str {
        match lang {
            Language::English => "Settings",
            Language::Chinese => "设置",
        }
    }

    pub fn nav_user(lang: Language) -> &'static str {
        match lang {
            Language::English => "Profile",
            Language::Chinese => "档案",
        }
    }

    pub fn nav_help(lang: Language) -> &'static str {
        match lang {
            Language::English => "Help",
            Language::Chinese => "帮助",
        }
    }

    pub fn version_label(lang: Language) -> String {
        match lang {
            Language::English => format!("Version {}", env!("CARGO_PKG_VERSION")),
            Language::Chinese => format!("版本 {}", env!("CARGO_PKG_VERSION")),
        }
    }

    pub fn focus_mode_name(lang: Language) -> &'static str {
        match lang {
            Language::English => "Focus Mode",
            Language::Chinese => "专注模式",
        }
    }

    pub fn sidebar_toggle_tip(lang: Language, expanded: bool) -> &'static str {
        match (lang, expanded) {
            (Language::Chinese, true) => "收起导航栏 [Ctrl+B]",
            (Language::Chinese, false) => "展开导航栏 [Ctrl+B]",
            (Language::English, true) => "Collapse navigation [Ctrl+B]",
            (Language::English, false) => "Expand navigation [Ctrl+B]",
        }
    }

    pub fn theme_toggle(lang: Language, is_dark: bool) -> &'static str {
        match (lang, is_dark) {
            (Language::Chinese, true) => "浅色",
            (Language::Chinese, false) => "深色",
            (Language::English, true) => "Light",
            (Language::English, false) => "Dark",
        }
    }

    pub fn modality_name(lang: Language, kind: ModalityKind) -> &'static str {
        match (lang, kind) {
            (Language::Chinese, ModalityKind::Position) => "位置",
            (Language::Chinese, ModalityKind::Color) => "颜色",
            (Language::Chinese, ModalityKind::Image) => "图形",
            (Language::Chinese, ModalityKind::Audio) => "声音",
            (Language::English, ModalityKind::Position) => "Position",
            (Language::English, ModalityKind::Color) => "Color",
            (Language::English, ModalityKind::Image) => "Image",
            (Language::English, ModalityKind::Audio) => "Audio",
        }
    }

    pub fn modality_short(lang: Language, kind: ModalityKind) -> &'static str {
        match (lang, kind) {
            (Language::Chinese, ModalityKind::Position) => "位",
            (Language::Chinese, ModalityKind::Color) => "色",
            (Language::Chinese, ModalityKind::Image) => "图",
            (Language::Chinese, ModalityKind::Audio) => "音",
            (Language::English, ModalityKind::Position) => "P",
            (Language::English, ModalityKind::Color) => "C",
            (Language::English, ModalityKind::Image) => "I",
            (Language::English, ModalityKind::Audio) => "A",
        }
    }

    pub fn mode_name(lang: Language, mode: GameMode) -> &'static str {
        match (lang, mode) {
            (Language::Chinese, GameMode::Dual) => "双重 Dual (位置+声音)",
            (Language::Chinese, GameMode::ExecutiveDual) => "双任务切换 (对角变换)",
            (Language::Chinese, GameMode::BindingDual) => "联合记忆 (位置+声音绑定)",
            (Language::Chinese, GameMode::Triple) => "三重 Triple (位/色/音)",
            (Language::Chinese, GameMode::Quad) => "四重 Quad (位/色/图/音)",
            (Language::Chinese, GameMode::Position) => "单维 · 仅位置",
            (Language::Chinese, GameMode::Audio) => "单维 · 仅声音",
            (Language::Chinese, GameMode::PositionColor) => "双维 · 位置+颜色",
            (Language::Chinese, GameMode::PositionImage) => "双维 · 位置+图形",
            (Language::English, GameMode::Dual) => "Dual (Pos + Audio)",
            (Language::English, GameMode::ExecutiveDual) => "Rule-Switching Dual (180° Flip)",
            (Language::English, GameMode::BindingDual) => "Combined Binding (Pos + Audio)",
            (Language::English, GameMode::Triple) => "Triple (Pos + Color + Audio)",
            (Language::English, GameMode::Quad) => "Quad (Pos + Color + Image + Audio)",
            (Language::English, GameMode::Position) => "Single · Position",
            (Language::English, GameMode::Audio) => "Single · Audio",
            (Language::English, GameMode::PositionColor) => "Position + Color",
            (Language::English, GameMode::PositionImage) => "Position + Image",
        }
    }

    pub fn mode_display_name(lang: Language, mode: GameMode) -> &'static str {
        match (lang, mode) {
            (Language::Chinese, GameMode::Dual) => "双重 Dual",
            (Language::Chinese, GameMode::ExecutiveDual) => "双任务切换",
            (Language::Chinese, GameMode::BindingDual) => "联合记忆",
            (Language::Chinese, GameMode::Triple) => "三重 Triple",
            (Language::Chinese, GameMode::Quad) => "四重 Quad",
            (Language::Chinese, GameMode::Position) => "单维 · 仅位置",
            (Language::Chinese, GameMode::Audio) => "单维 · 仅声音",
            (Language::Chinese, GameMode::PositionColor) => "双维 · 位置+颜色",
            (Language::Chinese, GameMode::PositionImage) => "双维 · 位置+图形",
            (Language::English, GameMode::Dual) => "Dual",
            (Language::English, GameMode::ExecutiveDual) => "Rule-Switching Dual",
            (Language::English, GameMode::BindingDual) => "Combined Binding",
            (Language::English, GameMode::Triple) => "Triple",
            (Language::English, GameMode::Quad) => "Quad",
            (Language::English, GameMode::Position) => "Single · Position",
            (Language::English, GameMode::Audio) => "Single · Audio",
            (Language::English, GameMode::PositionColor) => "Position + Color",
            (Language::English, GameMode::PositionImage) => "Position + Image",
        }
    }

    pub fn mode_short_label(lang: Language, mode: GameMode) -> &'static str {
        match (lang, mode) {
            (Language::Chinese, GameMode::Dual) => "双重",
            (Language::Chinese, GameMode::ExecutiveDual) => "对角切换",
            (Language::Chinese, GameMode::BindingDual) => "联合绑定",
            (Language::Chinese, GameMode::Triple) => "三重",
            (Language::Chinese, GameMode::Quad) => "四重",
            (Language::Chinese, GameMode::Position) => "仅位置",
            (Language::Chinese, GameMode::Audio) => "仅声音",
            (Language::Chinese, GameMode::PositionColor) => "位+色",
            (Language::Chinese, GameMode::PositionImage) => "位+图",
            (Language::English, GameMode::Dual) => "Dual",
            (Language::English, GameMode::ExecutiveDual) => "Rule Flip",
            (Language::English, GameMode::BindingDual) => "Binding",
            (Language::English, GameMode::Triple) => "Triple",
            (Language::English, GameMode::Quad) => "Quad",
            (Language::English, GameMode::Position) => "Position",
            (Language::English, GameMode::Audio) => "Audio",
            (Language::English, GameMode::PositionColor) => "Pos+Color",
            (Language::English, GameMode::PositionImage) => "Pos+Image",
        }
    }

    pub fn n_level_badge(lang: Language, mode: GameMode, n: usize, variable: bool) -> String {
        let base = Self::mode_display_name(lang, mode);
        if variable {
            match lang {
                Language::Chinese => format!("{} · 可变 {}-Back", base, n),
                Language::English => format!("{} · Var {}-Back", base, n),
            }
        } else {
            format!("{} {}-Back", base, n)
        }
    }

    pub fn decoupled_n_summary(
        lang: Language,
        active_modalities: &[ModalityKind],
        modality_n: &BTreeMap<ModalityKind, usize>,
        fallback_n: usize,
    ) -> String {
        let first = active_modalities
            .first()
            .and_then(|m| modality_n.get(m).copied())
            .unwrap_or(fallback_n);
        let all_same = active_modalities
            .iter()
            .all(|m| modality_n.get(m).copied().unwrap_or(fallback_n) == first);
        if all_same || active_modalities.len() < 2 {
            return format!("{}-Back", first);
        }
        active_modalities
            .iter()
            .map(|&m| {
                let n = modality_n.get(&m).copied().unwrap_or(fallback_n);
                format!("{}{}", Self::modality_short(lang, m), n)
            })
            .collect::<Vec<_>>()
            .join(" · ")
    }

    pub fn sound_pack_name(lang: Language, pack: SoundPack) -> &'static str {
        match (lang, pack) {
            (Language::Chinese, SoundPack::Letters) => "标准字母 (C H K L Q R S T)",
            (Language::Chinese, SoundPack::CorsicaLetters) => "清晰女声字母 (Corsica)",
            (Language::Chinese, SoundPack::Nato) => "北约音标字母 (NATO)",
            (Language::Chinese, SoundPack::Numbers) => "英文数字 (0-13)",
            (Language::Chinese, SoundPack::Piano) => "钢琴音阶 (C大调)",
            (Language::Chinese, SoundPack::Morse) => "摩斯电码 (Morse)",
            (Language::English, SoundPack::Letters) => "Letters (Default)",
            (Language::English, SoundPack::CorsicaLetters) => "Corsica Letters",
            (Language::English, SoundPack::Nato) => "NATO Phonetic",
            (Language::English, SoundPack::Numbers) => "Numbers (0-13)",
            (Language::English, SoundPack::Piano) => "Piano Notes",
            (Language::English, SoundPack::Morse) => "Morse Code",
        }
    }

    pub fn shape_set_name(lang: Language, set: ShapeSet) -> &'static str {
        match (lang, set) {
            (Language::Chinese, ShapeSet::Polygons) => "基础几何图形",
            (Language::Chinese, ShapeSet::Polyominoes) => "多联骨牌方块",
            (Language::Chinese, ShapeSet::Symbols) => "极简矢量符号",
            (Language::English, ShapeSet::Polygons) => "Basic Polygons",
            (Language::English, ShapeSet::Polyominoes) => "Polyominoes",
            (Language::English, ShapeSet::Symbols) => "Minimal Symbols",
        }
    }

    pub fn scoring_mode_name(lang: Language, mode: ScoringMode) -> &'static str {
        match (lang, mode) {
            (Language::Chinese, ScoringMode::SignalDetection) => "科学辨别力评分 (推荐)",
            (Language::Chinese, ScoringMode::Standard) => "标准计分 TP/(TP+FP+FN)",
            (Language::Chinese, ScoringMode::Jaeggi) => "Jaeggi 计分 (各维取最低)",
            (Language::English, ScoringMode::SignalDetection) => "Memory Accuracy Score (Recommended)",
            (Language::English, ScoringMode::Standard) => "Standard TP/(TP+FP+FN)",
            (Language::English, ScoringMode::Jaeggi) => "Jaeggi (Lowest Modality)",
        }
    }

    pub fn adaptive_strategy_name(lang: Language, strategy: AdaptiveStrategy) -> &'static str {
        match (lang, strategy) {
            (Language::Chinese, AdaptiveStrategy::MultiAxisAdaptive) => "智能多维调难度 (推荐)",
            (Language::Chinese, AdaptiveStrategy::ClassicStaircase) => "经典固定阶梯 (仅调 N)",
            (Language::English, AdaptiveStrategy::MultiAxisAdaptive) => "Smart Adaptive (Recommended)",
            (Language::English, AdaptiveStrategy::ClassicStaircase) => "Classic Staircase (N only)",
        }
    }

    pub fn trial_formula_name(lang: Language, formula: TrialCountFormula) -> &'static str {
        match (lang, formula) {
            (Language::Chinese, TrialCountFormula::Quadratic) => "原版二次增长 (20 + N²)",
            (Language::Chinese, TrialCountFormula::Linear) => "线性增长 (20 + N)",
            (Language::English, TrialCountFormula::Quadratic) => "Standard (20 + N²)",
            (Language::English, TrialCountFormula::Linear) => "Linear (20 + N)",
        }
    }

    pub fn session_insight_text(lang: Language, insight: SessionInsight) -> String {
        match (lang, insight) {
            (Language::Chinese, SessionInsight::HighLureInterference) => {
                "提示：容易被“差一步”的干扰项迷惑，注意确认是不是刚好隔了 N 步。".to_string()
            }
            (Language::English, SessionInsight::HighLureInterference) => {
                "Tip: Near-miss distractors caused extra misses — verify the exact N-step gap."
                    .to_string()
            }
            (Language::Chinese, SessionInsight::ImpulsiveBias) => {
                "提示：按键偏急、误按较多，不确定时可以稍微稳一下再按。".to_string()
            }
            (Language::English, SessionInsight::ImpulsiveBias) => {
                "Tip: Pressing too eagerly caused extra false alarms — wait until sure."
                    .to_string()
            }
            (Language::Chinese, SessionInsight::ConservativeBias) => {
                "提示：按键偏谨慎、漏按较多，觉得有把握时可以更果断一点。".to_string()
            }
            (Language::English, SessionInsight::ConservativeBias) => {
                "Tip: A bit too cautious with missed matches — trust your memory more."
                    .to_string()
            }
            (Language::Chinese, SessionInsight::ModalityBottleneck(m)) => format!(
                "提示：{}这一项相对较弱，系统会自动单独调节它的难度，帮你补齐短板。",
                Self::modality_name(lang, m)
            ),
            (Language::English, SessionInsight::ModalityBottleneck(m)) => format!(
                "Tip: {} is lagging slightly — its difficulty will adapt independently.",
                Self::modality_name(lang, m)
            ),
            (Language::Chinese, SessionInsight::MasteryReady) => {
                "提示：掌握得很稳！已经达标，下一场会自动帮你提升一点难度。".to_string()
            }
            (Language::English, SessionInsight::MasteryReady) => {
                "Tip: Great mastery! Stepping up the challenge for the next session."
                    .to_string()
            }
            (Language::Chinese, SessionInsight::OverloadStrain) => {
                "提示：这轮难度偏高、压力较大，系统会自动稍微放缓帮你稳固记忆。".to_string()
            }
            (Language::English, SessionInsight::OverloadStrain) => {
                "Tip: High load this round — easing pace slightly to keep memory steady.".to_string()
            }
            (Language::Chinese, SessionInsight::OptimalZone) => {
                "提示：当前难度刚刚好（约 85% 舒适挑战区），这是大脑进步最快的状态！".to_string()
            }
            (Language::English, SessionInsight::OptimalZone) => {
                "Tip: Right in the ~85% optimal challenge zone — keep this steady pace!"
                    .to_string()
            }
        }
    }
}
