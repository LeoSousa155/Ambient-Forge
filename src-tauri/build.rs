use std::fs;
use std::path::Path;

fn main() {
    // Garantir que o diretório build existe para que o tauri-build não falhe com o glob de recursos
    let build_dir = Path::new("../build");
    if !build_dir.exists() {
        let _ = fs::create_dir_all(build_dir);
    }

    // Criar um ficheiro placeholder se o diretório estiver vazio para que o glob ../build/**/* funcione
    let placeholder = build_dir.join("placeholder.txt");
    if !placeholder.exists() {
        let _ = fs::write(placeholder, "Placeholder para evitar erros de glob no CI.");
    }


    tauri_build::build()
}

