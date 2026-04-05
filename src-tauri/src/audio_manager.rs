use rodio::decoder::Decoder;
use rodio::source::{Source, UniformSourceIterator};
use rodio::{DeviceSinkBuilder, MixerDeviceSink, Player};
use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::num::NonZero;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::broadcast;
use std::num::{NonZeroU16, NonZeroU32};

use std::hash::{Hash, Hasher};
use std::collections::hash_map::DefaultHasher;

fn hash_path(path: &str) -> u32 {
    let mut hasher = DefaultHasher::new();
    path.hash(&mut hasher);
    hasher.finish() as u32
}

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
    pub spectrum_data: Arc<Mutex<Vec<f32>>>,
    pub loop_queued: bool,
    pub last_pos_ms: u64,
    pub final_vol_ref: Arc<Mutex<f32>>,
}

#[derive(serde::Serialize, Debug, Clone)]
pub struct TrackStatus {
    pub position_ms: u64,
    pub duration_ms: u64,
    pub is_playing: bool,
    pub is_looping: bool,
    pub spectrum: Vec<f32>,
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
    pub pcm_tx: Option<broadcast::Sender<(u32, Vec<f32>)>>,
}

fn normalize_path(path: &str) -> String {
    path.replace("\\", "/").to_lowercase()
}

impl AudioManager {
    pub fn new(pcm_tx: Option<broadcast::Sender<(u32, Vec<f32>)>>) -> Result<Self, AudioError> {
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
            pcm_tx,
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
            let pcm_tx_clone = self.pcm_tx.clone();
            let tracks = self.get_mut_channel(&channel);
            if let Some(track) = tracks.get_mut(&path) {
                if track.player.empty() {
                    let file = File::open(&path).map_err(|_| AudioError::DecoderError)?;
                    let source = Decoder::try_from(BufReader::new(file))
                        .map_err(|_| AudioError::DecoderError)?;

                    let source = source.track_position();
                    let source = SpectrumSamples::new(source, track.spectrum_data.clone());
                    if let (Some(tx), AudioChannel::Music | AudioChannel::Ambience) = (&pcm_tx_clone, &channel) {
                        let tx_typed: broadcast::Sender<(u32, Vec<f32>)> = tx.clone();
                        let t_id = hash_path(&path);
                        track.player.append(TeeSource::new(source, tx_typed, track.final_vol_ref.clone(), t_id));
                    } else {
                        track.player.append(source);
                    }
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
        if duration.as_millis() == 0 {
            eprintln!("[WARNING] Could not detect duration for {}, looping/seeking might be unstable", path);
        }

        // Wrap with track_position() for get_pos() to work reliably on the track
        let source = source.track_position();

        let spectrum_data = Arc::new(Mutex::new(Vec::new()));
        let source = SpectrumSamples::new(source, spectrum_data.clone());
        let source = UniformSourceIterator::new(source, NonZeroU16::new(2).unwrap(), NonZeroU32::new(44100).unwrap());
        let source = FixedSampleRate::new(source, 44100);

        let player = Player::connect_new(&self._sink_handle.mixer());

        let channel_vol = match channel {
            AudioChannel::Music => self.music_volume,
            AudioChannel::Ambience => self.ambience_volume,
            AudioChannel::Sfx => self.sfx_volume,
        };
        let final_vol = 1.0_f32 * f32::min(channel_vol, self.master_volume);
        let final_vol_ref = Arc::new(Mutex::new(final_vol));

        if let (Some(tx), AudioChannel::Music | AudioChannel::Ambience) = (&self.pcm_tx, &channel) {
            let tx_typed: broadcast::Sender<(u32, Vec<f32>)> = tx.clone();
            let t_id = hash_path(&path);
            player.append(TeeSource::new(source, tx_typed, final_vol_ref.clone(), t_id));
        } else {
            player.append(source);
        }

        let track = Track {
            player,
            volume: 1.0,
            loop_enabled: false,
            duration,
            seek_offset_ms: 0,
            spectrum_data,
            loop_queued: false,
            last_pos_ms: 0,
            final_vol_ref,
        };

        // Apply current volume
        track.player.set_volume(final_vol);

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
            eprintln!("[AudioManager] Stopped and removed: {} from {:?}", path, channel);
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
            let final_vol = track.volume * f32::min(channel_vol, master_vol);
            track.player.set_volume(final_vol);
            *track.final_vol_ref.lock().unwrap() = final_vol;
            eprintln!("[AudioManager] Volume set for {}: {} (final={})", path, volume, final_vol);
        }
    }

    pub fn set_loop(&mut self, path: &str, channel: AudioChannel, enabled: bool) {
        let path = normalize_path(path);
        if let Some(track) = self.get_mut_channel(&channel).get_mut(&path) {
            track.loop_enabled = enabled;
            eprintln!("[AudioManager] Loop set to {} for: {}", enabled, path);
        }
    }

    pub fn get_track_status(&mut self, path: &str, channel: AudioChannel) -> Option<TrackStatus> {
        let path = normalize_path(path);

        let master_vol = self.master_volume;
        let channel_vol = match &channel {
            AudioChannel::Music => self.music_volume,
            AudioChannel::Ambience => self.ambience_volume,
            AudioChannel::Sfx => self.sfx_volume,
        };

        let pcm_tx_clone = self.pcm_tx.clone();
        let tracks = self.get_mut_channel(&channel);
        let track = tracks.get_mut(&path)?;
        eprint!(""); // Dummy for borrow

        let current_pos = track.player.get_pos().as_millis() as u64;
        let duration_ms = track.duration.as_millis() as u64;
        
        // Final fallback: if duration is 0, we can't reliably loop or seek by percentage
        if duration_ms == 0 {
             // LOG ONLY ONCE if we are in a weird state
             if track.last_pos_ms == 0 {
                eprintln!("[AudioManager] WARNING: Unknown duration for '{}'. UI might be limited.", path);
             }
        }
        
        let total_pos = track.seek_offset_ms + current_pos;

        if track.seek_offset_ms > 0 {
            // FORCED LOG to detect if someone (like broadcast or sync) is resetting our carefully placed offset
            eprintln!("[MANAGER_STATUS] {}: offset={}ms local_pos={}ms total={}ms", path, track.seek_offset_ms, current_pos, total_pos);
        }

        // PROACTIVE LOOP: Only if duration is known and > 0
        if track.loop_enabled && !track.loop_queued && duration_ms > 0 && total_pos + 500 > duration_ms {
            if let Ok(file) = File::open(&path) {
                if let Ok(source) = Decoder::try_from(BufReader::new(file)) {
                    // Buffer small ambient files to RAM for zero-latency looping
                    let source = source.buffered();
                    let source = source.track_position();
                    let source = SpectrumSamples::new(source, track.spectrum_data.clone());
                    let source = UniformSourceIterator::new(source, NonZeroU16::new(2).unwrap(), NonZeroU32::new(44100).unwrap());
                    let source = FixedSampleRate::new(source, 44100);
                    if let (Some(tx), AudioChannel::Music | AudioChannel::Ambience) = (&pcm_tx_clone, &channel) {
                        let tx_typed: broadcast::Sender<(u32, Vec<f32>)> = tx.clone();
                        let t_id = hash_path(&path);
                        track.player.append(TeeSource::new(source, tx_typed, track.final_vol_ref.clone(), t_id));
                    } else {
                        track.player.append(source);
                    }
                    track.loop_queued = true;
                    eprintln!("[DEBUG] Proactive loop enqueued for: {}", path);
                }
            }
        }

        // DETECT TRANSITION: Only reset offset if we truly jumped back AND were expecting a loop
        // If last_pos_ms is 0, it means we just started or seeked, so we don't reset.
        if track.loop_queued && track.last_pos_ms > 0 && current_pos < track.last_pos_ms && current_pos < 1000 {
            track.loop_queued = false;
            track.seek_offset_ms = 0;
            eprintln!("[DEBUG] Transition to next loop detected for: {}", path);
        }

        // FALLBACK: If somehow it still ends (e.g. proactive failed or loop just enabled)
        if track.player.empty() && track.loop_enabled {
            if let Ok(file) = File::open(&path) {
                if let Ok(source) = Decoder::try_from(BufReader::new(file)) {
                    let source = source.buffered();
                    let source = source.track_position();
                    let source = SpectrumSamples::new(source, track.spectrum_data.clone());
                    let source = UniformSourceIterator::new(source, NonZeroU16::new(2).unwrap(), NonZeroU32::new(44100).unwrap());
                    let source = FixedSampleRate::new(source, 44100);
                    if let (Some(tx), AudioChannel::Music | AudioChannel::Ambience) = (&pcm_tx_clone, &channel) {
                        let tx_typed: broadcast::Sender<(u32, Vec<f32>)> = tx.clone();
                        let t_id = hash_path(&path);
                        track.player.append(TeeSource::new(source, tx_typed, track.final_vol_ref.clone(), t_id));
                    } else {
                        track.player.append(source);
                    }
                    track.player.set_volume(track.volume * f32::min(channel_vol, master_vol));
                    track.player.play();
                    track.seek_offset_ms = 0;
                    track.loop_queued = false;
                    eprintln!("[DEBUG] Fallback reactive loop triggered for: {}", path);
                }
            }
        }

        track.last_pos_ms = current_pos;
        let spectrum = analyze_spectrum(&track.spectrum_data.lock().unwrap());

        Some(TrackStatus {
            position_ms: track.seek_offset_ms + current_pos,
            duration_ms: duration_ms,
            is_playing: !track.player.is_paused() && !track.player.empty(),
            is_looping: track.loop_enabled,
            spectrum,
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
            "\n[SEEK_CMD] >>> ATTEMPTING SEEK for '{}' to {}ms (channel={:?})",
            path, position_ms, channel
        );

        // 1. Get track state and stop old player first, then release the borrow
        let (track_vol, was_paused, final_vol_ref) = {
            let track = self
                .get_mut_channel(&channel)
                .get_mut(&path)
                .ok_or_else(|| {
                    let err = format!("Track NOT FOUND in {:?}: {}", channel, path);
                    eprintln!("[ERROR] {}", err);
                    err
                })?;
            let was_paused = track.player.is_paused();
            track.player.stop();
            (track.volume, was_paused, track.final_vol_ref.clone())
        };

        eprintln!(
            "[DEBUG] Found track, volume={}, was_paused={}. Rebuilding player...",
            track_vol, was_paused
        );

        // 2. Fresh spectrum data
        let spectrum_data = Arc::new(Mutex::new(Vec::new()));

        // 3. Create fresh player (no self borrow active here!)
        let new_player = Player::connect_new(&self._sink_handle.mixer());

        // 4. Open and seek source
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

        // Wrap for position tracking
        let source = if let Err(e) = source.try_seek(Duration::from_millis(position_ms)) {
            // FALLBACK: Se o salto rápido falhar no seu motor, fazemos um salto manual de amostras para garantir o posicionamento.
            eprintln!("[WARNING] try_seek falhou ({:?}). A usar skip_duration forçado...", e);
            
            // Recarregamos o ficheiro para garantir que o skip_duration começa do início
            let f = File::open(&path).map_err(|e| e.to_string())?;
            let s = Decoder::try_from(BufReader::new(f)).map_err(|_| "Decoder retry error")?;
            s.skip_duration(Duration::from_millis(position_ms)).track_position()
        } else {
            // Para manter o mesmo tipo de retorno, usamos um skip_duration de 0ms
            source.skip_duration(Duration::from_millis(0)).track_position()
        };
        
        let source = SpectrumSamples::new(source, spectrum_data.clone());
        let source = UniformSourceIterator::new(source, NonZeroU16::new(2).unwrap(), NonZeroU32::new(44100).unwrap());
        let source = FixedSampleRate::new(source, 44100);

        // 4. Setup new player
        if let (Some(tx), AudioChannel::Music | AudioChannel::Ambience) = (&self.pcm_tx, &channel) {
            let tx_typed: broadcast::Sender<(u32, Vec<f32>)> = tx.clone();
            let t_id = hash_path(&path);
            new_player.append(TeeSource::new(source, tx_typed, final_vol_ref.clone(), t_id));
        } else {
            new_player.append(source);
        }
        let final_vol = track_vol * f32::min(channel_vol, master_vol);
        new_player.set_volume(final_vol);

        // RESPECT ORIGINAL STATE: If it was paused, keep it paused.
        if !was_paused {
            new_player.play();
        } else {
            new_player.pause();
        }

        // 5. Update track state - re-borrowing self here is fine
        if let Some(track) = self.get_mut_channel(&channel).get_mut(&path) {
            track.player = new_player;
            track.spectrum_data = spectrum_data;
            track.seek_offset_ms = position_ms;
            track.loop_queued = false;
            track.last_pos_ms = 0;
            eprintln!("[DEBUG] Seek SUCCESSFUL (stayed {}): {} at {}ms", if was_paused { "paused" } else { "playing" }, path, position_ms);
        } else {
            eprintln!("[ERROR] Seek FAILED: Track '{}' not found in channel {:?}", path, channel);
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
        for track in self.music_tracks.values_mut() {
            let fv = track.volume * f32::min(self.music_volume, mv);
            track.player.set_volume(fv);
            *track.final_vol_ref.lock().unwrap() = fv;
        }
        for track in self.ambience_tracks.values_mut() {
            let fv = track.volume * f32::min(self.ambience_volume, mv);
            track.player.set_volume(fv);
            *track.final_vol_ref.lock().unwrap() = fv;
        }
        for track in self.sfx_tracks.values_mut() {
            let fv = track.volume * f32::min(self.sfx_volume, mv);
            track.player.set_volume(fv);
            *track.final_vol_ref.lock().unwrap() = fv;
        }
    }

    pub fn get_global_spectrum(&mut self) -> HashMap<AudioChannel, Vec<f32>> {
        let mut result = HashMap::new();
        let channels = [
            AudioChannel::Music,
            AudioChannel::Ambience,
            AudioChannel::Sfx,
        ];

        for chan in channels {
            let mut aggregated = vec![0.0; BINS];
            let tracks = self.get_mut_channel(&chan);
            for track in tracks.values_mut() {
                if !track.player.is_paused() && !track.player.empty() {
                    let s = analyze_spectrum(&track.spectrum_data.lock().unwrap());
                    for (i, val) in s.iter().enumerate() {
                        if i < BINS {
                            aggregated[i] += val;
                        }
                    }
                }
            }
            result.insert(chan, aggregated);
        }
        result
    }

    #[allow(dead_code)]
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
        let result = AudioManager::new(None);
        if let Ok(manager) = result {
            assert_eq!(manager.master_volume, 1.0);
            assert_eq!(manager.music_volume, 1.0);
            assert_eq!(manager.ambience_volume, 1.0);
            assert_eq!(manager.sfx_volume, 1.0);
        }
    }

    #[test]
    fn test_volume_calculation() {
        let music_vol: f32 = 0.8;
        let master_vol: f32 = 0.5;
        let track_vol: f32 = 0.5;
        // Calculation using raw comparison to avoid any method ambiguity
        let eff_channel: f32 = if music_vol < master_vol { music_vol } else { master_vol };
        let combined: f32 = track_vol * eff_channel;
        assert_eq!(combined, 0.25);
    }


    #[test]
    fn test_track_status_derives() {
        let status = TrackStatus {
            position_ms: 1000,
            duration_ms: 5000,
            is_playing: true,
            is_looping: false,
            spectrum: vec![],
        };
        assert_eq!(status.position_ms, 1000);
        assert_eq!(status.duration_ms, 5000);
        assert!(status.is_playing);
        assert!(!status.is_looping);
    }

    #[test]
    fn test_internal_channel_mapping() {
        let mut manager = match AudioManager::new(None) {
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
        let path = "c:\\Users\\Leonardo\\Github Projects\\Ambient-Forge\\static\\faa.mp3";
        if !std::path::Path::new(path).exists() {
            println!("Test file not found at {}, skipping seek test", path);
            return;
        }

        let mut manager = match AudioManager::new(None) {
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

    #[test]
    fn test_audio_duration_detection() {
        let path = "c:\\Users\\Leonardo\\Github Projects\\Ambient-Forge\\static\\faa.mp3";
        if !std::path::Path::new(path).exists() { return; }

        let file = File::open(&path).expect("Could not open test file");
        let decoder = Decoder::try_from(BufReader::new(file)).expect("Could not decode test file");
        let duration = decoder.total_duration();
        
        // MP3 duration can sometimes be None if headers are weird, but let's check what we get
        println!("Detected duration: {:?}", duration);
    }

    #[test]
    fn test_seek_residency() {
        let path = "c:\\Users\\Leonardo\\Github Projects\\Ambient-Forge\\static\\faa.mp3";
        if !std::path::Path::new(path).exists() { return; }

        let mut manager = match AudioManager::new(None) {
            Ok(m) => m,
            Err(_) => return,
        };

        manager.play_audio(path, AudioChannel::Music).expect("Play failed");
        
        // Simular que estamos lendo para ter um last_pos_ms > 0
        if let Some(track) = manager.get_mut_channel(&AudioChannel::Music).get_mut(&normalize_path(path)) {
            track.last_pos_ms = 1000; 
        }

        manager.seek_audio(path, AudioChannel::Music, 3000).expect("Seek failed");
        
        // Imediatamente após seek, last_pos_ms deve ser 0
        let track = manager.get_mut_channel(&AudioChannel::Music).get_mut(&normalize_path(path)).unwrap();
        assert_eq!(track.last_pos_ms, 0, "Last pos should be reset to 0 after seek");
        assert_eq!(track.seek_offset_ms, 3000, "Offset should be 3000");

        // Status check should not reset it
        manager.get_track_status(path, AudioChannel::Music);
        let track_after = manager.get_mut_channel(&AudioChannel::Music).get_mut(&normalize_path(path)).unwrap();
        assert_eq!(track_after.seek_offset_ms, 3000, "Offset should stay 3000 after first status sync");
    }
}

// --- BROADCAST WRAPPER ---
pub struct TeeSource<S> {
    inner: S,
    sender: broadcast::Sender<(u32, Vec<f32>)>,
    sample_buf: Vec<f32>,
    vol_ref: Arc<Mutex<f32>>,
    track_id: u32,
}

impl<S: Source<Item = f32>> TeeSource<S> {
    pub fn new(source: S, sender: broadcast::Sender<(u32, Vec<f32>)>, vol_ref: Arc<Mutex<f32>>, track_id: u32) -> Self {
        Self {
            inner: source,
            sender,
            sample_buf: Vec::with_capacity(1024),
            vol_ref,
            track_id,
        }
    }
}

impl<S: Source<Item = f32>> Iterator for TeeSource<S> {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        let s = self.inner.next()?;
        let vol = *self.vol_ref.lock().unwrap();
        // apply volume right before it's sent to the clients 
        let scaled_s = s * vol;
        self.sample_buf.push(scaled_s);
        
        if self.sample_buf.len() >= 1024 {
            let _ = self.sender.send((self.track_id, self.sample_buf.clone()));
            self.sample_buf.clear();
        }
        
        Some(scaled_s)
    }
}

impl<S: Source<Item = f32>> Source for TeeSource<S> {
    fn current_span_len(&self) -> Option<usize> { self.inner.current_span_len() }
    fn channels(&self) -> NonZero<u16> { self.inner.channels() }
    fn sample_rate(&self) -> NonZero<u32> { self.inner.sample_rate() }
    fn total_duration(&self) -> Option<Duration> { self.inner.total_duration() }
}

pub struct FixedSampleRate<S> {
    inner: S,
    rate: NonZero<u32>,
}

impl<S> FixedSampleRate<S> {
    pub fn new(inner: S, rate: u32) -> Self {
        Self {
            inner,
            rate: NonZero::new(rate).unwrap(),
        }
    }
}

impl<S: Iterator> Iterator for FixedSampleRate<S> {
    type Item = S::Item;
    fn next(&mut self) -> Option<Self::Item> {
        self.inner.next()
    }
}

impl<S: Source<Item = f32>> Source for FixedSampleRate<S> {
    fn current_span_len(&self) -> Option<usize> { self.inner.current_span_len() }
    fn channels(&self) -> NonZero<u16> { self.inner.channels() }
    fn sample_rate(&self) -> NonZero<u32> { self.rate }
    fn total_duration(&self) -> Option<Duration> { self.inner.total_duration() }
}

// --- FFT & Spectrum Analysis ---

use spectrum_analyzer::scaling::divide_by_N;
use spectrum_analyzer::windows::hann_window;
use spectrum_analyzer::{samples_fft_to_spectrum, FrequencyLimit};

const FFT_SIZE: usize = 1024;
const BINS: usize = 24;

pub struct SpectrumSamples<S> {
    inner: S,
    buffer: Arc<Mutex<Vec<f32>>>,
}

impl<S: Source<Item = f32>> SpectrumSamples<S> {
    pub fn new(source: S, buffer: Arc<Mutex<Vec<f32>>>) -> Self {
        Self {
            inner: source,
            buffer,
        }
    }
}

impl<S: Source<Item = f32>> Iterator for SpectrumSamples<S> {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        let sample = self.inner.next()?;
        let mut buf = self.buffer.lock().unwrap();
        buf.push(sample);
        if buf.len() > FFT_SIZE {
            buf.remove(0);
        }
        Some(sample)
    }
}

impl<S: Source<Item = f32>> Source for SpectrumSamples<S> {
    fn current_span_len(&self) -> Option<usize> {
        self.inner.current_span_len()
    }
    fn channels(&self) -> NonZero<u16> {
        self.inner.channels()
    }
    fn sample_rate(&self) -> NonZero<u32> {
        self.inner.sample_rate()
    }
    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }
}

fn analyze_spectrum(samples: &[f32]) -> Vec<f32> {
    if samples.len() < FFT_SIZE {
        return vec![0.0; BINS];
    }

    let hann_window = hann_window(samples);
    let spectrum_result = samples_fft_to_spectrum(
        &hann_window,
        44100, // Assumption
        FrequencyLimit::Range(20.0, 20000.0),
        Some(&divide_by_N),
    );

    let mut bins = vec![0.0; BINS];
    if let Ok(spectrum) = spectrum_result {
        let data = spectrum.data();
        let len = data.len();

        for i in 0..BINS {
            // Logarithmic mapping: more bins for lower frequencies, but also ensuring we cover the whole range
            let start_pct = (i as f32 / BINS as f32).powf(2.0_f32);
            let end_pct = ((i + 1) as f32 / BINS as f32).powf(2.0_f32);

            let start = (start_pct * len as f32) as usize;
            let end = (end_pct * len as f32) as usize;

            if end > start && end <= len {
                let chunk = &data[start..end];
                let sum: f32 = chunk.iter().map(|(_f, v)| v.val()).sum();
                // Normalized average * gain
                bins[i] = (sum / (end - start) as f32).sqrt() * 1.5_f32;
            }
        }
    }
    bins
}
