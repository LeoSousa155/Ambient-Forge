use rodio::{Decoder, OutputStream, OutputStreamBuilder, Sink};
use std::fs::File;
use std::io::BufReader;
use std::sync::{Arc, Mutex};


pub struct AudioState {
    pub _stream: Mutex<OutputStream>,
    pub sink: Arc<Mutex<Sink>>,
}


impl AudioState {
    pub fn new() -> Self {
        let stream_handle = OutputStreamBuilder::open_default_stream()
            .expect("open default audio stream");
        let sink = Sink::connect_new(&stream_handle.mixer());

        Self {
            _stream: Mutex::new(stream_handle),
            sink: Arc::new(Mutex::new(sink)),
        }
    }
}

#[tauri::command]
pub fn play_test_sound(state: tauri::State<'_, AudioState>) {
    let sink = state.sink.lock().unwrap();

    if let Ok(file) = File::open("test.mp3") {
        let reader = BufReader::new(file);
        if let Ok(source) = Decoder::new(reader) {
            sink.append(source);
            println!("A tocar som de teste...");
        }
    } else {
        let cwd = std::env::current_dir().unwrap_or_default();
        println!("Erro: Ficheiro test.mp3 não foi encontrado em: {:?}", cwd);
    }
}