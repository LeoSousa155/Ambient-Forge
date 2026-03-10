---
title: Tauri Developer
description: Especialista em desenvolvimento de aplicações desktop modernas usando Tauri v2, Rust e Svelte 5.
---

Este skill fornece diretrizes e padrões para desenvolver no projeto **Ambient Forge**, um motor de áudio nativo para RPGs.

## 🛠️ Tech Stack
- **Backend:** Rust 2021 + Tauri v2 + Rodio (Áudio) + Axum (Server interno)
- **Frontend:** Svelte 5 (Runes) + Vite + Tailwind CSS v4
- **Persistência:** `tauri-plugin-store` (JSON)
- **Comunicação:** `invoke` para chamadas Rust e eventos Tauri.

## 🦀 Backend (Rust)

### Comandos Tauri
Os comandos devem ser definidos no `src-tauri/src/lib.rs` (ou módulos vinculados) e registrados no `run()`.
- Use `tauri::State` para acessar o estado global da aplicação.
- Retorne `Result<(), String>` para lidar com erros que o frontend possa capturar.

```rust
#[tauri::command]
fn meu_comando(state: State<AppState>, payload: String) -> Result<String, String> {
    // Lógica aqui
    Ok("Sucesso".into())
}
```

### Gerenciamento de Estado
O estado principal reside no `AppState`, geralmente protegido por um `Mutex` ou `RwLock` para acesso thread-safe.
- O `AudioManager` centraliza a lógica do Rodio.

### Plugins
- **Dialog:** Usado para abrir arquivos.
- **Store:** Usado para salvar configurações e listas de faixas (`tracks.json`).
- **Opener:** Usado para abrir links ou pastas no sistema.

## ⚡ Frontend (Svelte 5)

### Runes ($state, $effect)
A aplicação utiliza o Svelte 5. Evite `let` reativo de versões anteriores. Use:
- `$state(init)` para variáveis reativas.
- `$effect(() => { ... })` para efeitos colaterais.
- `$derived(logic)` para valores derivados.

```svelte
<script lang="ts">
  let tracks = $state<Track[]>([]);
  let count = $derived(tracks.length);
</script>
```

### Comunicação com Rust
Importe `invoke` do pacote `@tauri-apps/api/core` (padrão v2).

```typescript
import { invoke } from "@tauri-apps/api/core";

async function play(path: string) {
  await invoke("play_audio", { path, channel: "music" });
}
```

### Estilização
Tailwind CSS v4 é usado para estilização. Priorize classes utilitárias e design "premium" com cores zinc/indigo, glassmorphism e micro-animações.

## 🎵 Gerenciamento de Áudio
O sistema é dividido em canais: `music`, `ambience` e `sfx`.
- O Rust gerencia as instâncias do Rodio e o mix de áudio.
- O frontend mantém o estado da UI e envia comandos de volume/play/pause.

## 🔄 Fluxo de Trabalho
- **Executar Dev:** `npm run tauri dev`
- **Lint/Check:** `npm run check`
- **Build:** `npm run build` e depois `npx tauri build`

## ⚠️ Considerações Importantes
- **Caminhos de Arquivo:** Verifique sempre se os caminhos existem usando o comando `check_path_exists`.
- **Performance:** Evite disparar efeitos reativos excessivos ao atualizar listas grandes.
- **Segurança:** Siga o princípio de privilégio mínimo nas configurações de permissões do Tauri (`src-tauri/capabilities/`).