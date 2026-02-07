# ⚒️ Ambient Forge

O **Ambient Forge** é uma aplicação de alta performance para a gestão sonora de sessões de TTRPG (*Tabletop Role-Playing Games*). O foco central do projeto é a eliminação da fricção tecnológica no momento da mestragem, permitindo que a sonorização seja um elemento de imersão e não uma interrupção. A solução diferencia-se pela arquitetura leve, colaboração em tempo real e independência de serviços externos.

---

## ✨ Principais Funcionalidades

* **🎧 Motor de Áudio Nativo:** Processamento de som de baixa latência utilizando Rust e a biblioteca `rodio`.
* **🎭 Sistema de Cenas (Presets):** Configuração de atmosferas completas (música + camadas de ambiente) acionáveis com um único clique.
* **🔊 Mixer de Camadas:** Controle granular e independente de volumes para Música, Ambiente e Efeitos (SFX).
* **📱 Soundboard Interativa para Jogadores:** Interface mobile (via browser) para que os jogadores disparem os seus próprios efeitos sonoros.
* **🔗 Conexão LAN Sem Configuração:** Sistema de auto-descoberta via rede local com geração de **QR Code** para acesso instantâneo.
* **📁 Gestão de Biblioteca Local:** Organização de ficheiros `.mp3`, `.wav` e `.ogg` diretamente do computador do mestre.
* **📉 Ultra-Leve:** Baseado em Tauri, o app consome o mínimo de RAM e CPU, ideal para correr em paralelo com outras ferramentas de RPG.

---

## 🚀 Tecnologias Utilizadas (Stack)

* **Core:** [Tauri](https://tauri.app/) (Rust) - Interface nativa com performance de sistema.
* **Frontend:** [SvelteKit](https://kit.svelte.dev/) - UI reativa e extremamente leve.
* **Estilização:** [TailwindCSS](https://tailwindcss.com/) - Design moderno e responsivo.
* **Áudio:** [Rodio](https://github.com/RustAudio/rodio) - Motor de áudio robusto em Rust.
* **Networking:** [Axum](https://github.com/tokio-rs/axum) & WebSockets - Comunicação em tempo real via LAN.

---

## 📦 Como Instalar e Compilar

### Pré-requisitos
Antes de começar, garante que tens instalado no teu sistema:
1.  **Rust & Cargo:** [Instruções de Instalação](https://www.rust-lang.org/tools/install)
2.  **Node.js (LTS):** [Instruções de Instalação](https://nodejs.org/)
3.  **Dependências do Tauri:** Segue o [guia oficial do Tauri](https://tauri.app/v1/guides/getting-started/prerequisites) para o teu Sistema Operativo.

### Passo a Passo

1.  **Clonar o Repositório:**
    ```bash
    git clone [https://github.com/teu-usuario/ambient-forge.git](https://github.com/teu-usuario/ambient-forge.git)
    cd ambient-forge
    ```

2.  **Instalar Dependências do Frontend:**
    ```bash
    npm install
    ```

3.  **Preparar Ficheiro de Teste:**
    Coloca um ficheiro chamado `test.mp3` na raiz do projeto (ao lado do `package.json`) para validar o motor de som inicial.

4.  **Executar em Modo de Desenvolvimento:**
    ```bash
    npm run tauri dev
    ```

5.  **Compilar (Build Final):**
    Para gerar o executável otimizado para o teu SO:
    ```bash
    npm run tauri build
    ```

---

## 🛠️ Estrutura do Projeto

* `/src`: Frontend em Svelte (Interface do Mestre e interface mobile dos Jogadores).
* `/src-tauri`: Backend em Rust (Lógica de áudio, gestão de ficheiros e servidor de rede).
* `/src-tauri/src/audio_manager.rs`: O "coração" do app - lida com buffers e reprodução.
* `/src-tauri/src/main.rs`: Ponto de entrada e registo de comandos Tauri.

---

**Ambient Forge — Elevando a imersão da tua mesa para o próximo nível.**