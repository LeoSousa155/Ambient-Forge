# Informações sobre o projeto

O **Ambient Forge** é uma aplicação de alta performance para a gestão sonora de sessões de Tabletop Role-Playing Games. O foco central do projeto é a eliminação da fricção tecnológica no momento da mestragem, permitindo que a sonorização seja um elemento de imersão e não uma interrupção. A solução diferencia-se pela arquitetura leve, colaboração em tempo real e independência de serviços externos.

## Stack do projeto
O projeto é desenvolvido utilizando o Framwork Tauri que usa:
- Rust para interagir com aspectos de baixo nivel do sistema
- Javascript com o framework Sveltekit para fazer a interface de utilizador

## Dependências do Projeto
Consultar os ficheiros `Cargo.toml` e `package.json` para ver as dependências do projeto e suas versões específicas.

## Principais Funcionalidades

- Motor de Áudio Nativo: Processamento de som de baixa latência utilizando Rust e a biblioteca `rodio`.
- Sistema de Cenas (Presets): Configuração de atmosferas completas (música + camadas de ambiente) acionáveis com um único clique.
- Mixer de Camadas: Controle granular e independente de volumes para Música, Ambiente e Efeitos (SFX).
- Soundboard Interativa para Jogadores: Interface mobile (via browser) para que os jogadores disparem os seus próprios efeitos sonoros.
- Conexão LAN Sem Configuração: Sistema de auto-descoberta via rede local com geração de **QR Code** para acesso instantâneo.
- Gestão de Biblioteca Local: Organização de ficheiros `.mp3`, `.wav` e `.ogg` diretamente do computador do mestre.
- Ultra-Leve: Baseado em Tauri, o app consome o mínimo de RAM e CPU, ideal para correr em paralelo com outras ferramentas de RPG.

## Metodologia de Desenvolvimento

TDD: Vamos seguir sempre uma metodologia de Test Driven Development, ou seja, vamos sempre escrever testes unitários antes de escrever o código das nossas funcionalidades para garantir que o código se comporta da forma que queremos que se comporte.

Error Tracking: Cada vez que houver um erro, eu vou tentar identificar o que correu de mal e devemos registar as informações relevantes para recordar esse erro em sessões futuras para assim não ser repetido novamente.

# Personas - Ambient Forge

As personas ajudam-nos a focar nos utilizadores reais e nas suas necessidades durante o desenvolvimento.

## 1. O Mestre Imersivo (Afonso)
*   **Idade:** 28-45 anos.
*   **Perfil:** É o utilizador principal. Valoriza a narrativa e a imersão acima de tudo.
*   **Necessidades:**
    *   Mudar de ambiente rapidamente quando os jogadores mudam de cena.
    *   Controlar o volume da música de fundo sem interromper a fala.
    *   Ter todos os sons organizados localmente sem depender de internet (que muitas vezes falha em convenções ou caves).
*   **Frustrações:** Aplicações pesadas que fazem o computador travar, interfaces complexas que exigem muitos cliques para encontrar um som.

## 2. O Jogador Participativo (Beatriz)
*   **Idade:** 18-35 anos.
*   **Perfil:** Utilizador secundário. Gosta de interagir e dar "cor" aos seus momentos épicos.
*   **Necessidades:**
    *   Tocar sons específicos do seu personagem (um feitiço, um grito de guerra) de forma instantânea.
    *   Não ter de instalar nada no telemóvel para participar.
    *   Interface simples com botões grandes e visíveis.
*   **Frustrações:** Som com delay (latência), dificuldade em conectar-se à rede do mestre.


# Requisitos do Projeto - Ambient Forge

## Requisitos Funcionais (RF)

| ID | Requisito | Descrição |
| :--- | :--- | :--- |
| **RF01** | **Motor de Áudio Nativo** | O sistema deve reproduzir áudio com baixa latência |
| **RF02** | **Sistema de Cenas** | Permitir criar presets de som (música + ambiente + volume) acionáveis com um clique. |
| **RF03** | **Mixer de Camadas** | Controlo de volume independente para as categorias: Música, Ambiente e SFX. |
| **RF04** | **Soundboard Mobile** | Disponibilizar uma interface web para jogadores dispararem sons via rede local. |
| **RF05** | **Conexão Zero-Config** | Geração de QR Code para facilitar o acesso dos jogadores via LAN. |
| **RF06** | **Gestão de Biblioteca** | Suporte para ficheiros locais (.mp3, .wav, .ogg). |
| **RF07** | **Sincronização Real-time** | Atualização instantânea de estados entre o app do mestre e os clientes mobile. |

## Requisitos Não Funcionais (RNF)

| ID | Requisito | Descrição |
| :--- | :--- | :--- |
| **RNF01** | **Performance** | O consumo de RAM e CPU deve ser minimizado para não interferir com outras ferramentas (ex: Foundry VTT, Roll20). |
| **RNF02** | **Arquitetura Off-grid** | A aplicação deve funcionar totalmente offline via rede local (LAN). |
| **RNF03** | **Estabilidade de Áudio** | O áudio não deve sofrer interrupções (stuttering) mesmo sob carga. |
| **RNF04** | **Qualidade de Código** | 100% de cobertura de lógica crítica via unit tests (Metodologia TDD). |


# Casos de Uso - Ambient Forge

## UC01: Preparar Sessão (Mestre)
*   **Ator:** Mestre.
*   **Fluxo:**
    1. O Mestre adiciona ficheiros de áudio à biblioteca.
    2. O Mestre cria uma "Cena" (ex: "Taberna do Dragão").
    3. O Mestre associa uma música de bardo (Loop) e sons de conversa de fundo.
    4. O Mestre ajusta o volume ideal para cada camada na cena.
    5. O Mestre guarda a cena.

## UC02: Mudar Atmosfera em Jogo (Mestre)
*   **Ator:** Mestre.
*   **Fluxo:**
    1. Durante a sessão, os jogadores entram numa luta.
    2. O Mestre clica na cena "Combate Épico".
    3. O sistema faz um cross-fade suave entre a música atual e a música de combate.
    4. Os efeitos de ambiente (taberna) param e começam os sons de armas.

## UC03: Conectar Jogadores (Mestre/Jogador)
*   **Ator:** Mestre e Jogadores.
*   **Fluxo:**
    1. O Mestre abre o painel de conexão.
    2. O sistema gera um QR Code e um endereço IP local.
    3. Os jogadores digitalizam o QR Code com os seus telemóveis.
    4. A interface da Soundboard abre instantaneamente no browser mobile.

## UC04: Disparar Efeito Sonoro (Jogador)
*   **Ator:** Jogador.
*   **Fluxo:**
    1. O Jogador clica no botão "Ataque Crítico" na soundboard mobile.
    2. O comando é enviado via WebSocket para o computador do Mestre.
    3. O motor de áudio disparar o som imediatamente (baixa latência).


# Casos de Uso - Ambient Forge

## UC01: Preparar Sessão (Mestre)
*   **Ator:** Mestre.
*   **Fluxo:**
    1. O Mestre adiciona ficheiros de áudio à biblioteca.
    2. O Mestre cria uma "Cena" (ex: "Taberna do Dragão").
    3. O Mestre associa uma música de bardo (Loop) e sons de conversa de fundo.
    4. O Mestre ajusta o volume ideal para cada camada na cena.
    5. O Mestre guarda a cena.

## UC02: Mudar Atmosfera em Jogo (Mestre)
*   **Ator:** Mestre.
*   **Fluxo:**
    1. Durante a sessão, os jogadores entram numa luta.
    2. O Mestre clica na cena "Combate Épico".
    3. O sistema faz um cross-fade suave entre a música atual e a música de combate.
    4. Os efeitos de ambiente (taberna) param e começam os sons de armas.

## UC03: Conectar Jogadores (Mestre/Jogador)
*   **Ator:** Mestre e Jogadores.
*   **Fluxo:**
    1. O Mestre abre o painel de conexão.
    2. O sistema gera um QR Code e um endereço IP local.
    3. Os jogadores digitalizam o QR Code com os seus telemóveis.
    4. A interface da Soundboard abre instantaneamente no browser mobile.

## UC04: Disparar Efeito Sonoro (Jogador)
*   **Ator:** Jogador.
*   **Fluxo:**
    1. O Jogador clica no botão "Ataque Crítico" na soundboard mobile.
    2. O comando é enviado via WebSocket para o computador do Mestre.
    3. O motor de áudio disparar o som imediatamente (baixa latência).
