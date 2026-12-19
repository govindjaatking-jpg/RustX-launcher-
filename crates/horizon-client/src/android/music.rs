//! Built-in local music player & background Spotify/system media remote for Vortex Launcher.
//! Uses Android's native `MediaPlayer` + SAF audio picker (no storage permissions required) and
//! `AudioManager.dispatchMediaKeyEvent` for controlling Spotify or other music apps in the background.
use serde::{Deserialize, Serialize};
use std::{
    path::Path,
    time::{Duration, Instant},
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct MusicTrack {
    pub uri: String,
    pub title: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum RepeatMode {
    Off,
    #[default]
    All,
    One,
}

impl RepeatMode {
    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::All,
            Self::All => Self::One,
            Self::One => Self::Off,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Repeat: Off",
            Self::All => "Repeat: All",
            Self::One => "Repeat: 1",
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
struct SavedPlaylist {
    #[serde(default)]
    tracks: Vec<MusicTrack>,
    #[serde(default = "default_vol")]
    volume: f32,
    #[serde(default)]
    repeat: RepeatMode,
    #[serde(default)]
    shuffle: bool,
}

fn default_vol() -> f32 {
    0.85
}

pub(crate) struct MusicPlayer {
    pub tracks: Vec<MusicTrack>,
    pub current: Option<usize>,
    pub playing: bool,
    pub pos_ms: u32,
    pub dur_ms: u32,
    pub volume: f32,
    pub repeat: RepeatMode,
    pub shuffle: bool,
    pub status: String,
    last_poll: Instant,
    shuffle_seed: u64,
}

impl MusicPlayer {
    pub fn load(home: &Path) -> Self {
        let saved: SavedPlaylist = std::fs::read(home.join("music-playlist.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or(SavedPlaylist {
                tracks: Vec::new(),
                volume: 0.85,
                repeat: RepeatMode::All,
                shuffle: false,
            });
        let vol = saved.volume.clamp(0.0, 1.0);
        crate::platform::music_set_volume(vol);
        Self {
            tracks: saved.tracks,
            current: None,
            playing: false,
            pos_ms: 0,
            dur_ms: 0,
            volume: vol,
            repeat: saved.repeat,
            shuffle: saved.shuffle,
            status: String::new(),
            last_poll: Instant::now() - Duration::from_secs(1),
            shuffle_seed: 0x9E37_79B9_7F4A_7C15,
        }
    }

    fn save(&self, home: &Path) {
        let saved = SavedPlaylist {
            tracks: self.tracks.clone(),
            volume: self.volume,
            repeat: self.repeat,
            shuffle: self.shuffle,
        };
        if let Ok(bytes) = serde_json::to_vec_pretty(&saved) {
            let _ = std::fs::write(home.join("music-playlist.json"), bytes);
        }
    }

    pub fn current_title(&self) -> Option<&str> {
        self.current
            .and_then(|i| self.tracks.get(i))
            .map(|t| t.title.as_str())
    }

    pub fn pick_songs(&mut self) {
        crate::platform::music_pick_songs();
        self.status = "Choose MP3/OGG/WAV/M4A/FLAC audio files...".into();
    }

    pub fn poll(&mut self, home: &Path, active_page: bool) {
        let interval = if active_page {
            Duration::from_millis(160)
        } else if self.playing || self.current.is_some() {
            Duration::from_millis(500)
        } else {
            return;
        };
        if self.last_poll.elapsed() < interval {
            return;
        }
        self.last_poll = Instant::now();

        let picked = crate::platform::music_drain_picked();
        if !picked.is_empty() {
            let first_new_idx = self.tracks.len();
            let mut added = 0usize;
            for (uri, raw_name) in picked {
                if uri.is_empty() || self.tracks.iter().any(|t| t.uri == uri) {
                    continue;
                }
                let title = clean_track_title(&raw_name);
                self.tracks.push(MusicTrack { uri, title });
                added += 1;
            }
            if added > 0 {
                self.save(home);
                self.status = if added == 1 {
                    "Added 1 song to playlist.".into()
                } else {
                    format!("Added {added} songs to playlist.")
                };
                if !self.playing && first_new_idx < self.tracks.len() {
                    self.play_index(first_new_idx);
                }
            }
        }

        if active_page || self.current.is_some() || self.playing {
            let (playing, pos_ms, dur_ms, completed, err) = crate::platform::music_get_state();
            if self.current.is_some() || self.playing || playing {
                self.playing = playing;
                self.pos_ms = pos_ms;
                self.dur_ms = dur_ms;
            }
            if !err.is_empty() && self.status != err {
                self.status = err;
                if !playing {
                    self.playing = false;
                }
            }
            if completed {
                self.on_track_completed();
            }
        }
    }

    fn on_track_completed(&mut self) {
        let Some(cur) = self.current else {
            self.playing = false;
            return;
        };
        if self.tracks.is_empty() {
            self.current = None;
            self.playing = false;
            return;
        }
        match self.repeat {
            RepeatMode::One => self.play_index(cur),
            RepeatMode::All => self.next(),
            RepeatMode::Off => {
                if cur + 1 < self.tracks.len() {
                    self.play_index(cur + 1);
                } else {
                    self.playing = false;
                    self.pos_ms = self.dur_ms;
                }
            }
        }
    }

    pub fn play_index(&mut self, idx: usize) {
        let Some(track) = self.tracks.get(idx) else {
            return;
        };
        self.current = Some(idx);
        self.playing = true;
        self.pos_ms = 0;
        self.dur_ms = 0;
        self.status = format!("Playing: {}", track.title);
        crate::platform::music_play(&track.uri);
        crate::platform::music_set_volume(self.volume);
    }

    pub fn toggle_pause(&mut self) {
        let Some(cur) = self.current else {
            if !self.tracks.is_empty() {
                self.play_index(0);
            } else {
                self.status = "Tap + Add Songs to load audio files.".into();
            }
            return;
        };
        let was_playing = self.playing;
        self.playing = crate::platform::music_toggle_pause();
        // If the player wasn't active yet (e.g. after Stop, an error, or an app restart),
        // restart the selected track instead of staying stuck paused.
        if !was_playing && !self.playing {
            self.play_index(cur);
            return;
        }
        if let Some(title) = self.current_title() {
            self.status = if self.playing {
                format!("Playing: {title}")
            } else {
                format!("Paused: {title}")
            };
        }
    }

    pub fn stop(&mut self) {
        crate::platform::music_stop();
        self.playing = false;
        self.pos_ms = 0;
        self.status = "Playback stopped.".into();
    }

    pub fn next(&mut self) {
        if self.tracks.is_empty() {
            return;
        }
        let next_idx = if self.shuffle && self.tracks.len() > 1 {
            let cur = self.current.unwrap_or(0);
            self.shuffle_seed = self
                .shuffle_seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let mut pick = (self.shuffle_seed >> 33) as usize % self.tracks.len();
            if pick == cur {
                pick = (pick + 1) % self.tracks.len();
            }
            pick
        } else {
            self.current
                .map(|i| (i + 1) % self.tracks.len())
                .unwrap_or(0)
        };
        self.play_index(next_idx);
    }

    pub fn prev(&mut self) {
        if self.tracks.is_empty() {
            return;
        }
        if self.pos_ms > 3500 {
            crate::platform::music_seek(0);
            self.pos_ms = 0;
            return;
        }
        let prev_idx = match self.current {
            Some(0) | None => self.tracks.len() - 1,
            Some(i) => i - 1,
        };
        self.play_index(prev_idx);
    }

    pub fn seek_delta(&mut self, delta_ms: i32) {
        if self.dur_ms == 0 {
            return;
        }
        let target = (self.pos_ms as i32 + delta_ms).clamp(0, self.dur_ms as i32);
        self.pos_ms = target as u32;
        crate::platform::music_seek(target);
    }

    pub fn set_volume(&mut self, vol: f32, home: &Path) {
        self.volume = vol.clamp(0.0, 1.0);
        crate::platform::music_set_volume(self.volume);
        self.save(home);
    }

    pub fn cycle_repeat(&mut self, home: &Path) {
        self.repeat = self.repeat.next();
        self.save(home);
    }

    pub fn toggle_shuffle(&mut self, home: &Path) {
        self.shuffle = !self.shuffle;
        self.save(home);
    }

    pub fn remove(&mut self, idx: usize, home: &Path) {
        if idx >= self.tracks.len() {
            return;
        }
        let removed = self.tracks.remove(idx);
        if removed.uri.starts_with('/')
            && removed.uri.contains("/vortex_music/")
            && !self.tracks.iter().any(|t| t.uri == removed.uri)
        {
            let _ = std::fs::remove_file(&removed.uri);
        }
        match self.current {
            Some(c) if c == idx => {
                crate::platform::music_stop();
                self.current = None;
                self.playing = false;
                self.pos_ms = 0;
                self.dur_ms = 0;
            }
            Some(c) if c > idx => self.current = Some(c - 1),
            _ => {}
        }
        self.save(home);
    }

    pub fn open_spotify(&mut self) {
        if crate::platform::music_open_spotify() {
            self.status = "Opening Spotify — use the remote below once playing.".into();
        } else {
            self.status = "Could not open Spotify on this device.".into();
        }
    }

    pub fn media_key(&mut self, keycode: i32, label: &str) {
        crate::platform::music_media_key(keycode);
        self.status = format!("Sent {label} to active media app.");
    }
}

fn clean_track_title(raw: &str) -> String {
    let trimmed = raw.trim();
    let base = trimmed.rsplit('/').next().unwrap_or(trimmed);
    let stem = base
        .rsplit_once('.')
        .filter(|(s, ext)| !s.is_empty() && ext.len() <= 5)
        .map(|(s, _)| s)
        .unwrap_or(base);
    let cleaned = stem.replace('_', " ").trim().to_owned();
    if cleaned.is_empty() {
        "Audio Track".into()
    } else {
        cleaned
    }
}

pub(crate) fn format_time(ms: u32) -> String {
    let total = ms / 1000;
    format!("{}:{:02}", total / 60, total % 60)
}
