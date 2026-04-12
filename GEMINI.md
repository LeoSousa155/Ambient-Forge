# 🌌 Ambient Forge | AI Agent Guidelines & Context

## 📖 Contexto do Projeto
O **Ambient Forge** é uma aplicação de mesa (Tauri + Rust + Svelte) projetada para mestres de RPG que desejam uma experiência sonora imersiva e síncrona. 
- **Núcleo:** O backend em Rust utiliza `rodio` para processamento de áudio de baixa latência e `axum` para servir uma interface de "Player" via WebSocket.
- **Diferencial:** Utiliza o conceito de **"Music Soup"**, onde todo o áudio processado pelo Mestre (Música, Ambiência, Efeitos) é misturado e transmitido em tempo real via PCM binário para os dispositivos dos jogadores, garantindo que todos ouçam exatamente a mesma coisa no mesmo instante.
- **Estética:** Design premium, escuro e minimalista ("Neon-Coal"), focado em facilidade de uso durante sessões de jogo ao vivo.

---

## 🤖 Comportamento do Agente & Melhores Práticas

### 1. 🦀 Domínio do Backend (Rust)
Ao lidar com o backend, SEMPRE utilize o skill `rust-developer`.
- **Performance:** Priorize operações não bloqueantes e buffers eficientes. O áudio é sensível a jitter.
- **Simplicidade:** Mantenha os comandos Tauri limpos. A lógica complexa deve estar no `AudioManager`.
- **Segurança:** Valide caminhos de arquivos e use `Mutex` de forma curta e eficiente.

### 2. 🎨 UI/UX (Svelte + CSS)
A estética deste projeto deve ser **premium**.
- **Aesthetics First:** Use degradês suaves, micro-interações e suporte total ao modo dark.
- **Tailwind:** Use Tailwind para prototipagem rápida, mas garanta que o design final pareça artesanal.
- **Responsividade:** A interface do Player DEVE funcionar perfeitamente em dispositivos móveis.

### 3. 🎵 Sincronização de Áudio
- O sistema de broadcast binário (PCM no `server.rs`) é a fonte da verdade para os jogadores.
- SEMPRE verifique o estado do `broadcast_mode` antes de enviar frames binários para evitar consumo desnecessário de rede.

### 4. 🌐 Conectividade
- O servidor Axum deve ser acessível via IP local.
- No Windows, ignore interfaces virtuais (vEthernet, WSL) na detecção de IP para garantir que o QR Code seja útil.

### 5. 🧪 Qualidade
- Adicione logs significativos (`eprintln!` ou `tracing` se implementado) para facilitar o debug em builds de release.
- Novos módulos devem acompanhar testes unitários básicos.

---

## 🛠️ Regras de Ouro
1. **Never stall the audio thread.**
2. **Keep the Master in control.**
3. **Wow the user with the visual atmosphere.**
