use rodio::decoder::Decoder;
use rodio::source::Source;
use rodio::{DeviceSinkBuilder, MixerDeviceSink, Player};
use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::time::Duration;

#[derive(Debug)]
pub enum AudioError {
    #[allow(dead_code)]
    IoError(std::io::Error),
    PlayError,
    DecoderError,
}

impl From<std::io::Error> for AudioError {
    fn from(err: std::io::Error) -> Self {
        AudioError::IoError(err)
    }
}

#[derive(Clone, Copy, Debug)]
pub enum AudioChannel {
    Music,
    Ambience,
    Sfx,
}

pub struct Track {
    pub player: Player,
    pub volume: f32,
    pub loop_enabled: bool,
    pub duration: Duration,
    pub seek_offset_ms: u64,
}

#[derive(serde::Serialize, Debug, Clone)]
pub struct TrackStatus {
    pub position_ms: u64,
    pub duration_ms: u64,
    pub is_playing: bool,
    pub is_looping: bool,
}

pub struct AudioManager {
    pub _sink_handle: MixerDeviceSink,
    pub music_tracks: HashMap<String, Track>,
    pub ambience_tracks: HashMap<String, Track>,
    pub sfx_tracks: HashMap<String, Track>,
    pub master_volume: f32,
    pub music_volume: f32,
    pub ambience_volume: f32,
    pub sfx_volume: f32,
}

fn normalize_path(path: &str) -> String {
    path.replace("\\", "/").to_lowercase()
}

impl AudioManager {
    pub fn new() -> Result<Self, AudioError> {
        let sink = DeviceSinkBuilder::open_default_sink().map_err(|_| AudioError::PlayError)?;

        Ok(AudioManager {
            _sink_handle: sink,
            music_tracks: HashMap::new(),
            ambience_tracks: HashMap::new(),
            sfx_tracks: HashMap::new(),
            master_volume: 1.0,
            music_volume: 1.0,
            ambience_volume: 1.0,
            sfx_volume: 1.0,
        })
    }

    pub fn play_audio(&mut self, path: &str, channel: AudioChannel) -> Result<(), AudioError> {
        let path = normalize_path(path);
        let track_exists = match channel {
            AudioChannel::Music => self.music_tracks.contains_key(&path),
            AudioChannel::Ambience => self.ambience_tracks.contains_key(&path),
            AudioChannel::Sfx => self.sfx_tracks.contains_key(&path),
        };

        if track_exists {
            let tracks = self.get_mut_channel(&channel);
            if let Some(track) = tracks.get_mut(&path) {
                if track.player.empty() {
                    let file = File::open(&path).map_err(|_| AudioError::DecoderError)?;
                    let source = Decoder::try_from(BufReader::new(file))
                        .map_err(|_| AudioError::DecoderError)?;

                    let source = source.track_position();
                    track.player.append(source);
                    track.seek_offset_ms = 0;
                }
                track.player.play();
                return Ok(());
            }
        }

        let file = File::open(&path).map_err(|_| AudioError::DecoderError)?;
        let reader = BufReader::new(file);
        let source = Decoder::try_from(reader).map_err(|_| AudioError::DecoderError)?;

        let duration = source.total_duration().unwrap_or(Duration::from_secs(0));

        // Wrap with track_position() for get_pos() to work reliably on the track
        let source = source.track_position();

        let player = Player::connect_new(&self._sink_handle.mixer());
        player.append(source);

        let track = Track {
            player,
            volume: 1.0,
            loop_enabled: false,
            duration,
            seek_offset_ms: 0,
        };

        // Apply current volume
        let channel_vol = match channel {
            AudioChannel::Music => self.music_volume,
            AudioChannel::Ambience => self.ambience_volume,
            AudioChannel::Sfx => self.sfx_volume,
        };
        track
            .player
            .set_volume(track.volume * channel_vol * self.master_volume);

        match channel {
            AudioChannel::Music => {
                self.music_tracks.insert(path, track);
            }
            AudioChannel::Ambience => {
                self.ambience_tracks.insert(path, track);
            }
            AudioChannel::Sfx => {
                self.sfx_tracks.insert(path, track);
            }
        }

        Ok(())
    }

    pub fn pause_audio(&mut self, path: &str, channel: AudioChannel) {
        let path = normalize_path(path);
        if let Some(track) = self.get_mut_channel(&channel).get_mut(&path) {
            track.player.pause();
        }
    }

    pub fn stop_audio(&mut self, path: &str, channel: AudioChannel) {
        let path = normalize_path(path);
        let tracks = self.get_mut_channel(&channel);
        if let Some(track) = tracks.remove(&path) {
            track.player.stop();
        }
    }

    pub fn set_volume(&mut self, path: &str, channel: AudioChannel, volume: f32) {
        let path = normalize_path(path);
        let master_vol = self.master_volume;
        let channel_vol = match &channel {
            AudioChannel::Music => self.music_volume,
            AudioChannel::Ambience => self.ambience_volume,
            AudioChannel::Sfx => self.sfx_volume,
        };

        if let Some(track) = self.get_mut_channel(&channel).get_mut(&path) {
            track.volume = volume;
            track
                .player
                .set_volume(track.volume * channel_vol * master_vol);
        }
    }

    pub fn set_loop(&mut self, path: &str, channel: AudioChannel, enabled: bool) {
        let path = normalize_path(path);
        if let Some(track) = self.get_mut_channel(&channel).get_mut(&path) {
            track.loop_enabled = enabled;
        }
    }

    pub fn get_track_status(&self, path: &str, channel: AudioChannel) -> Option<TrackStatus> {
        let path = normalize_path(path);
        self.get_channel(&channel).get(&path).map(|track| {
            let current_pos = track.player.get_pos().as_millis() as u64;
            TrackStatus {
                position_ms: track.seek_offset_ms + current_pos,
                duration_ms: track.duration.as_millis() as u64,
                is_playing: !track.player.is_paused() && !track.player.empty(),
                is_looping: track.loop_enabled,
            }
        })
    }

    pub fn seek_audio(
        &mut self,
        path: &str,
        channel: AudioChannel,
        position_ms: u64,
    ) -> Result<(), String> {
        let path = normalize_path(path);
        let master_vol = self.master_volume;
        let channel_vol = match &channel {
            AudioChannel::Music => self.music_volume,
            AudioChannel::Ambience => self.ambience_volume,
            AudioChannel::Sfx => self.sfx_volume,
        };

        eprintln!(
            "[DEBUG] seek_audio request: path={} pos={}ms",
            path, position_ms
        );

        // 1. Get track volume and stop old player first, then release the borrow
        let track_vol = {
            let track = self
                .get_mut_channel(&channel)
                .get_mut(&path)
                .ok_or_else(|| {
                    let err = format!("Track NOT FOUND in {:?}: {}", channel, path);
                    eprintln!("[ERROR] {}", err);
                    err
                })?;
            track.player.stop();
            track.volume
        };

        eprintln!(
            "[DEBUG] Found track, volume={}. Rebuilding player...",
            track_vol
        );

        // 2. Create fresh player (no self borrow active here!)
        let new_player = Player::connect_new(&self._sink_handle.mixer());

        // 3. Open and seek source
        let file = File::open(&path).map_err(|e| {
            let err = format!("IO error opening {}: {}", path, e);
            eprintln!("[ERROR] {}", err);
            err
        })?;

        let mut source = Decoder::try_from(BufReader::new(file)).map_err(|_| {
            let err = format!("Decoder error for {}", path);
            eprintln!("[ERROR] {}", err);
            err
        })?;

        // Use try_seek for instantaneous jumping.
        // It's much faster than skip_duration for supported formats.
        if let Err(e) = source.try_seek(Duration::from_millis(position_ms)) {
            eprintln!(
                "[WARNING] try_seek failed ({:?}), the jump might be slow...",
                e
            );
        }

        // Wrap for position tracking
        let source = source.track_position();

        // 4. Setup new player
        new_player.append(source);
        new_player.set_volume(track_vol * channel_vol * master_vol);
        new_player.play();

        // 5. Update track state - re-borrowing self here is fine
        if let Some(track) = self.get_mut_channel(&channel).get_mut(&path) {
            track.player = new_player;
            track.seek_offset_ms = position_ms;
            eprintln!("[DEBUG] Seek SUCCESSFUL: {}", path);
        }

        Ok(())
    }

    pub fn set_master_volume(&mut self, volume: f32) {
        self.master_volume = volume;
        self.update_all_volumes();
    }

    pub fn set_channel_volume(&mut self, channel: AudioChannel, volume: f32) {
        match channel {
            AudioChannel::Music => self.music_volume = volume,
            AudioChannel::Ambience => self.ambience_volume = volume,
            AudioChannel::Sfx => self.sfx_volume = volume,
        }
        self.update_all_volumes();
    }

    fn update_all_volumes(&mut self) {
        let mv = self.master_volume;

        let music_vol = self.music_volume;
        for track in self.music_tracks.values_mut() {
            track.player.set_volume(track.volume * music_vol * mv);
        }

        let ambient_vol = self.ambience_volume;
        for track in self.ambience_tracks.values_mut() {
            track.player.set_volume(track.volume * ambient_vol * mv);
        }

        let sfx_vol = self.sfx_volume;
        for track in self.sfx_tracks.values_mut() {
            track.player.set_volume(track.volume * sfx_vol * mv);
        }
    }

    fn get_channel(&self, channel: &AudioChannel) -> &HashMap<String, Track> {
        match channel {
            AudioChannel::Music => &self.music_tracks,
            AudioChannel::Ambience => &self.ambience_tracks,
            AudioChannel::Sfx => &self.sfx_tracks,
        }
    }

    fn get_mut_channel(&mut self, channel: &AudioChannel) -> &mut HashMap<String, Track> {
        match channel {
            AudioChannel::Music => &mut self.music_tracks,
            AudioChannel::Ambience => &mut self.ambience_tracks,
            AudioChannel::Sfx => &mut self.sfx_tracks,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_manager_initialization() {
        let result = AudioManager::new();
        if let Ok(manager) = result {
            assert_eq!(manager.master_volume, 1.0);
            assert_eq!(manager.music_volume, 1.0);
            assert_eq!(manager.ambience_volume, 1.0);
            assert_eq!(manager.sfx_volume, 1.0);
        }
    }

    #[test]
    fn test_volume_calculation() {
        let music_vol = 0.8;
        let master_vol = 0.5;
        let track_vol = 1.0;
        let combined = track_vol * music_vol * master_vol;
        assert_eq!(combined, 0.4);
    }

    #[test]
    fn test_track_status_derives() {
        let status = TrackStatus {
            position_ms: 1000,
            duration_ms: 5000,
            is_playing: true,
            is_looping: false,
        };
        assert_eq!(status.position_ms, 1000);
        assert_eq!(status.duration_ms, 5000);
        assert!(status.is_playing);
        assert!(!status.is_looping);
    }

    #[test]
    fn test_internal_channel_mapping() {
        let mut manager = match AudioManager::new() {
            Ok(m) => m,
            Err(_) => return, // Skip if no audio device available in CI/env
        };

        assert_eq!(manager.master_volume, 1.0);
        manager.set_master_volume(0.5);
        assert_eq!(manager.master_volume, 0.5);
    }

    #[test]
    fn test_audio_seeking() {
        // Absolute path to the test file provided by the user
        let path = "c:\\Users\\Leonardo\\Github Projects\\Ambient-Forge\\src-tauri\\test.mp3";
        if !std::path::Path::new(path).exists() {
            println!("Test file not found at {}, skipping seek test", path);
            return;
        }

        let mut manager = match AudioManager::new() {
            Ok(m) => m,
            Err(e) => {
                println!("No audio device available ({:?}), skipping test", e);
                return;
            }
        };

        manager
            .play_audio(path, AudioChannel::Music)
            .expect("Failed to play initial");

        // Seek to 2 seconds (2000ms)
        let seek_time = 2000;
        manager
            .seek_audio(path, AudioChannel::Music, seek_time)
            .expect("Failed to seek");

        // Verify status
        let status = manager
            .get_track_status(path, AudioChannel::Music)
            .expect("Status failed");

        println!("Seek result: position_ms={}", status.position_ms);

        // It should be at least at 2000ms.
        assert!(
            status.position_ms >= seek_time,
            "Position {} should be >= {}",
            status.position_ms,
            seek_time
        );
        assert!(
            status.position_ms < seek_time + 1000,
            "Position {} drifted too far from {}",
            status.position_ms,
            seek_time
        );
        assert!(status.is_playing, "Should be playing after seek");
    }

    #[test]
    fn test_path_normalization() {
        let p1 = "C:\\Music\\Track.mp3";
        let p2 = "c:/music/track.mp3";
        assert_eq!(normalize_path(p1), normalize_path(p2));
        assert_eq!(normalize_path(p1), "c:/music/track.mp3");
    }
}
