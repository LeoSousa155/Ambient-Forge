---
title: Rust Backend Developer
description: Especialista em Rust para o backend do Tauri, focado em performance, segurança de memória e processamento de áudio.
---

Este skill define os padrões de desenvolvimento Rust para o **Ambient Forge**.

## 🏗️ Padrões de Código
- **Edição:** Rust 2021.
- **Formatação:** `cargo fmt` padrão.
- **Linting:** `cargo clippy` deve passar sem warnings.
- **Naming:** `snake_case` para funções e variáveis, `PascalCase` para structs e enums.

## 🎵 Motor de Áudio (Rodio)
O coração do projeto é a integração com a crate `rodio`. 
- **AudioManager:** Deve ser o único ponto de contato com o hardware de áudio.
- **Thread Safety:** Use `Arc<Mutex<T>>` ou `tauri::State` para compartilhar o manager.
- **Canais:** Separe áudios por `Sink` para controle individual de volume e estado.

## 🔌 Integração Tauri
- **Commands:** Use macros `#[tauri::command]` para expor funções ao frontend.
- **State Management:** Registre estados globais via `.manage()` no builder do Tauri.
- **Errors:** Prefira retornar `Result<T, String>` para que o Tauri serialize automaticamente os erros para o JavaScript.

```rust
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![meu_comando])
        .run(tauri::generate_context!())
        .expect("erro ao rodar tauri");
}
```

## 🛠️ Bibliotecas Principais (Crates)
- `rodio`: Reprodução de som.
- `serde`: Serialização de dados (JSON) para comunicação e persistência.
- `axum`: Servidor HTTP interno (se necessário para streaming).
- `tokio`: Runtime assíncrono para tarefas de fundo.

## 🔐 Segurança e Concorrência
- **Mutexes:** Mantenha as seções críticas curtas para evitar deadlocks de UI.
- **File I/O:** Use `std::fs` ou crates assíncronas para manipulação de arquivos de áudio longos.
- **Validation:** Sempre valide caminhos vindos do frontend antes de tentar abrir arquivos.

## 🧪 Testes
- Escreva testes unitários no final de cada módulo (`#[cfg(test)]`).
- Teste a lógica do `AudioManager` simulando buffers de áudio quando possível.
