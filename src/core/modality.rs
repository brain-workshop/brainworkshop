use serde::{Deserialize, Serialize};

/// The four curated sensory modalities supported by Brain Workshop (Rust Edition).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ModalityKind {
    Position,
    Color,
    Image,
    Audio,
}

impl ModalityKind {
    pub const ALL: [ModalityKind; 4] = [
        ModalityKind::Position,
        ModalityKind::Color,
        ModalityKind::Image,
        ModalityKind::Audio,
    ];
}

/// A specific stimulus value presented within a modality (uniform pool size of 8 per modality).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Stimulus {
    /// Index 0..8 into `OUTER_GRID_CELLS` (the 8 perimeter cells of the 3x3 grid).
    Position(u8),
    /// Palette index 0..8.
    Color(u8),
    /// Vector shape index 0..8 within the active `ShapeSet`.
    Image(u8),
    /// Sample index 0..8 within the session's active audio pool.
    Audio(u8),
}

/// Uniform stimulus pool size (8 items => 12.5% base random match probability across all modalities).
pub const STIMULUS_POOL_SIZE: u8 = 8;

/// The 8 outer cells of the 3x3 grid (excluding center fixation cell index 4).
pub const OUTER_GRID_CELLS: [u8; 8] = [0, 1, 2, 3, 5, 6, 7, 8];

/// Center fixation cell index on the 3x3 grid.
pub const CENTER_GRID_CELL: u8 = 4;

/// Maps a `Position` stimulus value (`0..8`) to its 3x3 grid cell index (`0..=8`, skipping `4`).
pub fn outer_cell_index(pos: u8) -> u8 {
    OUTER_GRID_CELLS[(pos as usize) % OUTER_GRID_CELLS.len()]
}

/// Maps a `Position` stimulus value (`0..8`) to its exact 180-degree opposite outer cell across center.
/// Because `OUTER_GRID_CELLS = [0, 1, 2, 3, 5, 6, 7, 8]`, `7 - pos` is an involution with zero fixed points:
/// `0 <-> 7` (cells 0 <-> 8), `1 <-> 6` (cells 1 <-> 7), `2 <-> 5` (cells 2 <-> 6), `3 <-> 4` (cells 3 <-> 5).
pub fn opposite_position(pos: u8) -> u8 {
    let idx = pos % STIMULUS_POOL_SIZE;
    (STIMULUS_POOL_SIZE - 1) - idx
}

/// Active cognitive rule for Executive Rule-Switching N-Back (inspired by Cao et al., 2026).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutiveRule {
    /// Standard direct matching against the stimulus `N` trials back.
    #[default]
    Direct,
    /// Spatial transformation rule: Position matches iff the 180-degree opposite cell matches `N` trials back.
    OppositePosition,
}

/// Curated set of Brain Workshop game modes with legacy-compatible mode numbers and modern research paradigms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameMode {
    #[default]
    Dual,
    /// Executive Rule-Switching Dual N-Back (Cao et al., 2026): alternates Direct and 180-degree Opposite spatial rules.
    ExecutiveDual,
    /// Cross-Modal Feature-Binding Dual N-Back: single response when BOTH Position and Audio jointly match `N` trials back.
    BindingDual,
    Triple,
    Quad,
    Position,
    Audio,
    PositionColor,
    PositionImage,
}

impl GameMode {
    pub const ALL: [GameMode; 9] = [
        GameMode::Dual,
        GameMode::ExecutiveDual,
        GameMode::BindingDual,
        GameMode::Triple,
        GameMode::Quad,
        GameMode::Position,
        GameMode::Audio,
        GameMode::PositionColor,
        GameMode::PositionImage,
    ];

    /// Legacy Brain Workshop numeric mode identifier used in `stats.txt`.
    pub fn mode_number(self) -> u32 {
        match self {
            Self::Dual => 2,
            Self::Triple => 3,
            Self::Quad => 28,
            Self::Position => 10,
            Self::Audio => 11,
            Self::PositionColor => 20,
            Self::PositionImage => 21,
            Self::ExecutiveDual => 30,
            Self::BindingDual => 31,
        }
    }

    pub fn from_mode_number(num: u32) -> Option<Self> {
        match num {
            2 => Some(Self::Dual),
            3 => Some(Self::Triple),
            28 => Some(Self::Quad),
            10 => Some(Self::Position),
            11 => Some(Self::Audio),
            20 => Some(Self::PositionColor),
            21 => Some(Self::PositionImage),
            30 => Some(Self::ExecutiveDual),
            31 => Some(Self::BindingDual),
            _ => None,
        }
    }

    /// Legacy Brain Workshop short mode prefix used in `stats.txt` (e.g. `D2B`, `ED2B`, `BD2B`, `PCA3B`, `Q2B`).
    pub fn short_prefix(self) -> &'static str {
        match self {
            Self::Dual => "D",
            Self::ExecutiveDual => "ED",
            Self::BindingDual => "BD",
            Self::Triple => "PCA",
            Self::Quad => "Q",
            Self::Position => "Po",
            Self::Audio => "Au",
            Self::PositionColor => "PC",
            Self::PositionImage => "PI",
        }
    }

    /// Full legacy short name for `stats.txt` (e.g., `D2B`, `ED2B`, `BD2B`, `PCA3B`, `Q2B`).
    pub fn short_name(self, n_level: usize) -> String {
        format!("{}{}B", self.short_prefix(), n_level)
    }

    /// Stable identifier used as persistence key for per-mode N-level & adaptive state.
    pub fn storage_key(self) -> &'static str {
        match self {
            Self::Dual => "dual",
            Self::ExecutiveDual => "exec_dual",
            Self::BindingDual => "binding_dual",
            Self::Triple => "triple",
            Self::Quad => "quad",
            Self::Position => "position",
            Self::Audio => "audio",
            Self::PositionColor => "pos_color",
            Self::PositionImage => "pos_image",
        }
    }

    /// Ordered list of active response modalities evaluated for this mode.
    /// Note: `BindingDual` presents both Position and Audio stimuli, evaluated via a single joint response channel (`Position`).
    pub fn modalities(self) -> &'static [ModalityKind] {
        match self {
            Self::Dual | Self::ExecutiveDual => &[ModalityKind::Position, ModalityKind::Audio],
            Self::BindingDual => &[ModalityKind::Position],
            Self::Triple => &[
                ModalityKind::Position,
                ModalityKind::Color,
                ModalityKind::Audio,
            ],
            Self::Quad => &[
                ModalityKind::Position,
                ModalityKind::Color,
                ModalityKind::Image,
                ModalityKind::Audio,
            ],
            Self::Position => &[ModalityKind::Position],
            Self::Audio => &[ModalityKind::Audio],
            Self::PositionColor => &[ModalityKind::Position, ModalityKind::Color],
            Self::PositionImage => &[ModalityKind::Position, ModalityKind::Image],
        }
    }

    /// Whether this mode uses multiple independent response channels that can be decoupled in N-level.
    pub fn supports_decoupling(self) -> bool {
        self.modalities().len() >= 2
    }

    /// Whether this mode presents audio cues during trials.
    pub fn uses_audio(self) -> bool {
        matches!(
            self,
            Self::Dual
                | Self::ExecutiveDual
                | Self::BindingDual
                | Self::Triple
                | Self::Quad
                | Self::Audio
        )
    }

    pub fn has_modality(self, kind: ModalityKind) -> bool {
        self.modalities().contains(&kind)
    }

    pub fn default_n(self) -> usize {
        2
    }
}

/// Crisp built-in vector shape sets for Image N-Back modalities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShapeSet {
    #[default]
    Polygons,
    Polyominoes,
    Symbols,
}

impl ShapeSet {
    pub const ALL: [ShapeSet; 3] = [Self::Polygons, Self::Polyominoes, Self::Symbols];
}
