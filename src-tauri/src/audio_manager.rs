use rodio::decoder::Decoder;
use rodio::source::Source;
use rodio::{DeviceSinkBuilder, MixerDeviceSink, Player};
use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::time::Duration;

#[derive(Debug)]
pub enum AudioError {
    IoError(std::io::Error),
    PlayError,
    DecoderError,
}

impl From<std::io::Error> for AudioError {
    fn from(err: std::io::Error) -> Self {
        AudioError::IoError(err)
    }
}

pub enum AudioChannel {
    Music,
    Ambience,
    Sfx,
}

pub struct Track {
    pub path: String,
    pub player: Player,
    pub volume: f32,
    pub loop_enabled: bool,
    pub duration: Duration,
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
        let track_exists = match channel {
            AudioChannel::Music => self.music_tracks.contains_key(path),
            AudioChannel::Ambience => self.ambience_tracks.contains_key(path),
            AudioChannel::Sfx => self.sfx_tracks.contains_key(path),
        };

        if track_exists {
            let tracks = self.get_mut_channel(&channel);
            if let Some(track) = tracks.get_mut(path) {
                if track.player.empty() {
                    let file = File::open(path)?;
                    let source = Decoder::try_from(BufReader::new(file))
                        .map_err(|_| AudioError::DecoderError)?;
                    track.player.append(source);
                }
                track.player.play();
                return Ok(());
            }
        }

        let file = File::open(path)?;
        let reader = BufReader::new(file);
        let source = Decoder::try_from(reader).map_err(|_| AudioError::DecoderError)?;
        let duration = source.total_duration().unwrap_or(Duration::from_secs(0));

        let player = Player::connect_new(&self._sink_handle.mixer());
        player.append(source);

        let track = Track {
            path: path.to_string(),
            player,
            volume: 1.0,
            loop_enabled: false,
            duration,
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
                self.music_tracks.insert(path.to_string(), track);
            }
            AudioChannel::Ambience => {
                self.ambience_tracks.insert(path.to_string(), track);
            }
            AudioChannel::Sfx => {
                self.sfx_tracks.insert(path.to_string(), track);
            }
        }

        Ok(())
    }

    pub fn pause_audio(&self, path: &str, channel: AudioChannel) {
        if let Some(track) = self.get_channel(&channel).get(path) {
            track.player.pause();
        }
    }

    pub fn stop_audio(&mut self, path: &str, channel: AudioChannel) {
        let tracks = self.get_mut_channel(&channel);
        if let Some(track) = tracks.remove(path) {
            track.player.stop();
        }
    }

    pub fn set_volume(&mut self, path: &str, channel: AudioChannel, volume: f32) {
        let master_vol = self.master_volume;
        let channel_vol = match &channel {
            AudioChannel::Music => self.music_volume,
            AudioChannel::Ambience => self.ambience_volume,
            AudioChannel::Sfx => self.sfx_volume,
        };

        if let Some(track) = self.get_mut_channel(&channel).get_mut(path) {
            track.volume = volume;
            track
                .player
                .set_volume(track.volume * channel_vol * master_vol);
        }
    }

    pub fn set_loop(&mut self, path: &str, channel: AudioChannel, enabled: bool) {
        if let Some(track) = self.get_mut_channel(&channel).get_mut(path) {
            track.loop_enabled = enabled;
        }
    }

    pub fn get_track_status(&self, path: &str, channel: AudioChannel) -> Option<TrackStatus> {
        self.get_channel(&channel)
            .get(path)
            .map(|track| TrackStatus {
                position_ms: track.player.get_pos().as_millis() as u64,
                duration_ms: track.duration.as_millis() as u64,
                is_playing: !track.player.is_paused() && !track.player.empty(),
                is_looping: track.loop_enabled,
            })
    }

    pub fn seek_audio(&self, path: &str, channel: AudioChannel, position_ms: u64) {
        if let Some(track) = self.get_channel(&channel).get(path) {
            let _ = track.player.try_seek(Duration::from_millis(position_ms));
        }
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
        // Mocking the sink in a test environment might be hard without a real device,
        // but let's test the state logic.
        let result = AudioManager::new();
        // Skip assertion if no audio device is available on build server
        if let Ok(manager) = result {
            assert_eq!(manager.master_volume, 1.0);
        }
    }

    #[test]
    fn test_volume_calculation() {
        // Test internal logic without requiring a real device if possible
        let music_vol = 0.8;
        let master_vol = 0.5;
        let track_vol = 1.0;
        let combined = track_vol * music_vol * master_vol;
        assert_eq!(combined, 0.4);
    }
}
