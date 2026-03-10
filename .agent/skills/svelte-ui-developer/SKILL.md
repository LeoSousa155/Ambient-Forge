---
title: Svelte UI Developer
description: Especialista em UI/UX para aplicações Tauri usando Svelte 5 e Tailwind CSS v4.
---

Este skill define os padrões de design e desenvolvimento do frontend para o **Ambient Forge**.

## 🚀 Svelte 5 (Runes)
A aplicação utiliza as Runes para controle de estado.
- **$state:** Para variáveis reativas fundamentais.
- **$derived:** Para cálculos baseados em estados existentes.
- **$effect:** Para efeitos colaterais (chamadas Tauri API, timers).
- **$props:** Para transferência de dados entre componentes.

```svelte
<script lang="ts">
  let { title } = $props();
  let volume = $state(0.5);
  let isMuted = $derived(volume === 0);
</script>
```

## 🎨 Design e Estética (Tailwind v4)
O **Ambient Forge** deve ter um visual **premium**, similar a softwares de áudio profissionais e interfaces de RPG modernas.

### Diretrizes de UI:
- **Cores:** Zinc para superfícies, Indigo para realces e erros em Red.
- **Backgrounds:** Use `bg-zinc-950` com gradientes sutis e texturas.
- **Glassmorphism:** Aplique `backdrop-blur-md` e bordas semitransparentes em modais e painéis.
- **Micro-animações:** Use `transition-all` com durações curtas (300ms) para hover, focus e mudanças de estado.
- **Typography:** Fonte Inter ou similar, com pesos `font-black` para headers e `font-medium` para o corpo.

## 🛠️ Componentes e Práticas
- **Componentização:** Quebre a interface em componentes reutilizáveis (TrackItem, SideBar, VolumeSlider).
- **Iconografia:** Use Lucide ou Heroicons (via SVG).
- **Acessibilidade:** Garanta labels ARIA e navegação por teclado (tab-index, focus-ring).

## 🔌 Conexão com Tauri
A integração com o backend ocorre via `@tauri-apps/api/core`.
- **Invoke:** Sempre use blocos `try/catch` para capturar erros de comandos Rust.
- **Stores:** Utilize o `tauri-plugin-store` para persistir o estado do frontend (lista de músicas, volume master).
- **Dialogs:** Use `@tauri-apps/plugin-dialog` para seleção nativa de arquivos.

## 📱 Responsividade
Utilize as classes utilitárias do Tailwind (`md:`, `lg:`) para garantir que o layout adapte-se bem a diferentes tamanhos de janelas desktop.

## 🧪 Qualidade de Código
- **Svelte Check:** Rode periodicamente para validar tipos TypeScript e integridade das tags Svelte.
- **Prettier:** Siga as regras de formatação integradas ao projeto.
