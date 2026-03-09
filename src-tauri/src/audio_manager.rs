use std::fs::File;
use std::io::BufReader;
use std::collections::HashMap;
use rodio::stream::{DeviceSinkBuilder, MixerDeviceSink, DeviceSinkError};
use rodio::Player;

#[derive(Debug)]
pub enum AudioError {
    IoError(std::io::Error),
    SinkError(DeviceSinkError),
    PlayError,
}

impl From<std::io::Error> for AudioError {
    fn from(err: std::io::Error) -> Self {
        AudioError::IoError(err)
    }
}

impl From<DeviceSinkError> for AudioError {
    fn from(err: DeviceSinkError) -> Self {
        AudioError::SinkError(err)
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
}

pub struct AudioManager {
    pub sink: MixerDeviceSink,
    pub music_tracks: HashMap<String, Track>,
    pub ambience_tracks: HashMap<String, Track>,
    pub sfx_tracks: HashMap<String, Track>,
}

impl AudioManager {
    pub fn new() -> Result<Self, AudioError> {
        let sink = DeviceSinkBuilder::open_default_sink()?;
        Ok(AudioManager {
            sink,
            music_tracks: HashMap::new(),
            ambience_tracks: HashMap::new(),
            sfx_tracks: HashMap::new(),
        })
    }

    pub fn play_audio(&mut self, path: &str, channel: AudioChannel) -> Result<(), AudioError> {
        let file = BufReader::new(File::open(path)?);
        // In rodio 0.22.2, rodio::stream::play returns a Result<Player, PlayError>
        let player = rodio::stream::play(self.sink.mixer(), file).map_err(|_| AudioError::PlayError)?;

        let track = Track {
            path: path.to_string(),
            player,
        };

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
        let tracks = self.get_channel(&channel);
        if let Some(track) = tracks.get(path) {
            track.player.pause();
        }
    }

    pub fn stop_audio(&mut self, path: &str, mut channel: AudioChannel) {
        let tracks = self.get_mut_channel(&mut channel);
        if let Some(track) = tracks.remove(path) {
            track.player.clear();
        }
    }

    pub fn set_volume(&self, path: &str, channel: AudioChannel, volume: f32) {
        let tracks = self.get_channel(&channel);
        if let Some(track) = tracks.get(path) {
            track.player.set_volume(volume);
        }
    }

    fn get_channel(&self, channel: &AudioChannel) -> &HashMap<String, Track> {
        match channel {
            AudioChannel::Music => &self.music_tracks,
            AudioChannel::Ambience => &self.ambience_tracks,
            AudioChannel::Sfx => &self.sfx_tracks,
        }
    }

    fn get_mut_channel(&mut self, channel: &mut AudioChannel) -> &mut HashMap<String, Track> {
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
        let manager = AudioManager::new().unwrap();
        assert!(manager.music_tracks.is_empty());
        assert!(manager.ambience_tracks.is_empty());
        assert!(manager.sfx_tracks.is_empty());
    }

    #[test]
    fn test_add_track_to_channel() {
        let mut manager = AudioManager::new().unwrap();
        // Nota: Assumimos que test.mp3 existe na raiz do src-tauri para este teste
        let result = manager.play_audio("test.mp3", AudioChannel::Sfx);
        assert!(result.is_ok());
        
        assert_eq!(manager.sfx_tracks.len(), 1);
        assert!(manager.sfx_tracks.contains_key("test.mp3"));
        assert!(manager.music_tracks.is_empty());
    }

    #[test]
    fn test_stop_audio_removes_track() {
        let mut manager = AudioManager::new().unwrap();
        manager.play_audio("test.mp3", AudioChannel::Music).unwrap();
        assert_eq!(manager.music_tracks.len(), 1);
        
        manager.stop_audio("test.mp3", AudioChannel::Music);
        assert!(manager.music_tracks.is_empty());
    }

    #[test]
    fn test_play_audio_non_existent_file() {
        let mut manager = AudioManager::new().unwrap();
        let result = manager.play_audio("missing.mp3", AudioChannel::Sfx);
        assert!(result.is_err());
        
        if let Err(AudioError::IoError(e)) = result {
            assert_eq!(e.kind(), std::io::ErrorKind::NotFound);
        } else {
            panic!("Expected IoError(NotFound), got {:?}", result);
        }
    }
}
