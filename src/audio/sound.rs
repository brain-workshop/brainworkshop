use std::collections::HashMap;
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use rand::seq::SliceRandom;
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink};
use serde::{Deserialize, Serialize};

use crate::core::STIMULUS_POOL_SIZE;

// Embedded fallback WAV clips for the 8 standard letters (zero-crash single-binary guarantee).
const SOUND_C: &[u8] = include_bytes!("../../res/sounds/letters/c.wav");
const SOUND_H: &[u8] = include_bytes!("../../res/sounds/letters/h.wav");
const SOUND_K: &[u8] = include_bytes!("../../res/sounds/letters/k.wav");
const SOUND_L: &[u8] = include_bytes!("../../res/sounds/letters/l.wav");
const SOUND_Q: &[u8] = include_bytes!("../../res/sounds/letters/q.wav");
const SOUND_R: &[u8] = include_bytes!("../../res/sounds/letters/r.wav");
const SOUND_S: &[u8] = include_bytes!("../../res/sounds/letters/s.wav");
const SOUND_T: &[u8] = include_bytes!("../../res/sounds/letters/t.wav");

/// Zero-copy wrapper around `Arc<[u8]>` so `rodio::Decoder` can read directly without cloning WAV buffers.
#[derive(Clone)]
struct ArcBytes(Arc<[u8]>);

impl AsRef<[u8]> for ArcBytes {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

/// Available WAV stimulus sound packs under `res/sounds/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SoundPack {
    #[default]
    Letters,
    CorsicaLetters,
    Nato,
    Numbers,
    Piano,
    Morse,
}

impl SoundPack {
    pub const ALL: [SoundPack; 6] = [
        Self::Letters,
        Self::CorsicaLetters,
        Self::Nato,
        Self::Numbers,
        Self::Piano,
        Self::Morse,
    ];

    pub fn dir_name(self) -> &'static str {
        match self {
            Self::Letters => "letters",
            Self::CorsicaLetters => "corsica-letters",
            Self::Nato => "nato",
            Self::Numbers => "numbers",
            Self::Piano => "piano",
            Self::Morse => "morse",
        }
    }
}

pub struct AudioManager {
    _stream: Option<OutputStream>,
    stream_handle: Option<OutputStreamHandle>,
    res_dir: PathBuf,
    pack_cache: HashMap<SoundPack, Vec<Arc<[u8]>>>,
    active_session_pool: Vec<Arc<[u8]>>,
    applause_bytes: Option<Arc<[u8]>>,
    applause_checked: bool,
    volume: f32,
}

impl AudioManager {
    pub fn new<P: AsRef<Path>>(res_dir: P) -> Self {
        let (stream, stream_handle) = match OutputStream::try_default() {
            Ok((s, h)) => {
                log::info!("Audio output device initialized successfully");
                (Some(s), Some(h))
            }
            Err(err) => {
                log::warn!("No active audio output device found (silent fallback): {}", err);
                (None, None)
            }
        };

        let mut mgr = Self {
            _stream: stream,
            stream_handle,
            res_dir: res_dir.as_ref().to_path_buf(),
            pack_cache: HashMap::new(),
            active_session_pool: Vec::new(),
            applause_bytes: None,
            applause_checked: false,
            volume: 1.0,
        };
        mgr.prepare_session_pool(SoundPack::Letters);
        mgr
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
    }

    /// Returns which sound packs have WAV files available on disk (always includes embedded `Letters`).
    pub fn available_packs(&self) -> Vec<SoundPack> {
        SoundPack::ALL
            .iter()
            .copied()
            .filter(|&pack| {
                if pack == SoundPack::Letters {
                    return true;
                }
                let dir = self.res_dir.join("sounds").join(pack.dir_name());
                dir.is_dir()
                    && fs::read_dir(&dir)
                        .map(|rd| {
                            rd.flatten().any(|e| {
                                e.path()
                                    .extension()
                                    .and_then(|ext| ext.to_str())
                                    .is_some_and(|ext| ext.eq_ignore_ascii_case("wav"))
                            })
                        })
                        .unwrap_or(false)
            })
            .collect()
    }

    /// Samples 8 distinct clips from the selected sound pack for uniform 1/8 stimulus probability.
    pub fn prepare_session_pool(&mut self, pack: SoundPack) {
        let clips = self.ensure_pack_loaded(pack).clone();
        let mut indices: Vec<usize> = (0..clips.len()).collect();
        let mut rng = rand::thread_rng();
        indices.shuffle(&mut rng);

        let target = STIMULUS_POOL_SIZE as usize;
        self.active_session_pool = indices
            .into_iter()
            .take(target)
            .map(|idx| Arc::clone(&clips[idx]))
            .collect();
    }

    /// Plays a stimulus clip from the current session's 8-clip pool (zero-copy buffer).
    pub fn play_stimulus(&self, index: u8) {
        if self.volume <= 0.0 || self.active_session_pool.is_empty() {
            return;
        }
        let clip = &self.active_session_pool[(index as usize) % self.active_session_pool.len()];
        self.play_arc_wav(clip);
    }

    /// Plays a sample clip from a pack so the user can audition it in Settings.
    pub fn preview_pack(&mut self, pack: SoundPack) {
        if self.volume <= 0.0 {
            return;
        }
        let clips = self.ensure_pack_loaded(pack);
        if let Some(first) = clips.first().cloned() {
            self.play_arc_wav(&first);
        }
    }

    /// Plays the optional level-up applause WAV if present under `res/misc/applause/applause.wav`.
    pub fn play_applause(&mut self) {
        if self.volume <= 0.0 {
            return;
        }
        if !self.applause_checked {
            self.applause_checked = true;
            let path = self.res_dir.join("misc").join("applause").join("applause.wav");
            if let Ok(bytes) = fs::read(&path) {
                self.applause_bytes = Some(Arc::from(bytes));
            }
        }
        if let Some(clip) = self.applause_bytes.clone() {
            self.play_arc_wav(&clip);
        }
    }

    fn ensure_pack_loaded(&mut self, pack: SoundPack) -> &Vec<Arc<[u8]>> {
        if !self.pack_cache.contains_key(&pack) {
            let loaded = self.load_pack_from_disk_or_embedded(pack);
            self.pack_cache.insert(pack, loaded);
        }
        &self.pack_cache[&pack]
    }

    fn load_pack_from_disk_or_embedded(&self, pack: SoundPack) -> Vec<Arc<[u8]>> {
        let dir = self.res_dir.join("sounds").join(pack.dir_name());
        let mut files: Vec<PathBuf> = Vec::new();
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("wav"))
                {
                    files.push(path);
                }
            }
        }
        files.sort();

        let mut clips: Vec<Arc<[u8]>> = Vec::with_capacity(files.len());
        for path in files {
            if let Ok(bytes) = fs::read(&path) {
                clips.push(Arc::from(bytes));
            }
        }

        if clips.is_empty() {
            // Guaranteed embedded fallback
            return Self::embedded_letters();
        }
        clips
    }

    fn embedded_letters() -> Vec<Arc<[u8]>> {
        [
            SOUND_C, SOUND_H, SOUND_K, SOUND_L, SOUND_Q, SOUND_R, SOUND_S, SOUND_T,
        ]
        .iter()
        .map(|slice| Arc::from(*slice))
        .collect()
    }

    fn play_arc_wav(&self, bytes: &Arc<[u8]>) {
        if let Some(handle) = &self.stream_handle {
            let cursor = Cursor::new(ArcBytes(Arc::clone(bytes)));
            if let Ok(source) = Decoder::new_wav(cursor) {
                if let Ok(sink) = Sink::try_new(handle) {
                    sink.set_volume(self.volume);
                    sink.append(source);
                    sink.detach();
                }
            }
        }
    }
}
