<script lang="ts">
    import { invoke } from "@tauri-apps/api/core";
    import { onMount, onDestroy } from "svelte";

    interface Track {
        id: string;
        name: string;
        path: string;
        playing: boolean;
        volume: number;
        channel: "music" | "ambience" | "sfx";
        exists?: boolean;
        loop?: boolean;
        fade?: number;
        delay?: number;
        tags: string[];
    }

    interface Props {
        track: Track;
        onClose: () => void;
        onSave: (track: Track) => void;
        onRemove: (id: string) => void;
    }

    let { track, onClose, onSave, onRemove }: Props = $props();

    let position = $state(0);
    let duration = $state(0);
    let isPlaying = $state(false);
    let previewVolume = $state(0.7);
    let isDragging = $state(false);
    let lastSeekTime = $state(0);
    let spectrum = $state<number[]>(Array(24).fill(0));
    let interval: any;

    let isSpectrumActive = $derived.by(() => {
        return spectrum.some(v => v > 0.005);
    });

    async function togglePreview() {
        if (isPlaying) {
            await invoke("pause_audio", { path: track.path, channel: track.channel });
            isPlaying = false;
        } else {
            await invoke("play_audio", { path: track.path, channel: track.channel });
            isPlaying = true;
        }
    }

    function handleInput(e: any) {
        const pos = parseInt(e.target.value);
        position = pos;
        isDragging = true;
        lastSeekTime = Date.now();
    }

    async function syncStatus() {
        try {
            const status: any = await invoke("get_track_status", {
                path: track.path,
                channel: track.channel,
            });
            if (status) {
                position = status.position_ms;
                duration = status.duration_ms;
                if (!status.is_playing && isPlaying) isPlaying = false;
                
                if (status.spectrum) {
                    spectrum = status.spectrum;
                }
            }
        } catch (e) {}
    }

    async function seek(e: any) {
        if (!duration) return;
        const pos = parseInt(e.currentTarget.value);
        console.log("[MusicEditor] JS INPUT CHANGE to:", pos);
        performSeek(pos);
    }

    async function handleBarClick(e: MouseEvent) {
        const bar = e.currentTarget as HTMLDivElement;
        const rect = bar.getBoundingClientRect();
        const offsetX = e.clientX - rect.left;
        const percent = Math.max(0, Math.min(1, offsetX / rect.width));
        
        const effectiveDuration = duration || 60000;
        const newPos = Math.floor(percent * effectiveDuration);
        
        console.log("[MusicEditor] JS BAR CLICK to:", newPos, `(${Math.round(percent*100)}%)`);
        performSeek(newPos);
    }

    async function performSeek(newPos: number) {
        position = newPos;
        isDragging = true;
        lastSeekTime = Date.now();
        try {
            await invoke("seek_audio", {
                path: track.path,
                channel: track.channel,
                positionMs: newPos,
            });
            await syncStatus();
        } catch (err) {
            console.error("[MusicEditor] SEEK FAILED:", err);
        } finally {
            lastSeekTime = Date.now();
            isDragging = false;
        }
    }
    onMount(async () => {
        try {
            await invoke("play_audio", { path: track.path, channel: track.channel });
            await invoke("pause_audio", { path: track.path, channel: track.channel });
        } catch (e) {}

        try {
            const durationMs = await invoke<number>("get_audio_duration", {
                path: track.path,
            });
            if (durationMs > 0) duration = durationMs;
        } catch (e) {}
    });

    function onDragStart() {
        isDragging = true;
    }

    function onDragEnd() {
    }

    async function updateVolume() {
        await invoke("set_volume", {
            path: track.path,
            channel: track.channel,
            volume: previewVolume,
        });
    }

    function formatTime(ms: number) {
        const total = Math.floor(ms / 1000);
        const m = Math.floor(total / 60);
        const s = total % 60;
        return `${m}:${s.toString().padStart(2, "0")}`;
    }

    function toggleTag(tag: string) {
        if (track.tags.includes(tag)) {
            track.tags = track.tags.filter((t) => t !== tag);
        } else {
            track.tags = [...track.tags, tag];
        }
    }

    $effect(() => {
        interval = setInterval(
            async () => {
                if (isDragging || Date.now() - lastSeekTime < 1000) return;
                await syncStatus();
            },
            isPlaying ? 50 : 500,
        );
        return () => clearInterval(interval);
    });



    const tags = ["music", "ambience", "sfx"];
</script>

<div class="space-y-12 animate-in fade-in slide-in-from-bottom-4 duration-500">
    <header class="flex flex-col sm:flex-row sm:items-center justify-between gap-6 sm:gap-8">
        <div class="flex items-center gap-4 sm:gap-6 flex-grow min-w-0">
            <button
                onclick={onClose}
                aria-label="Voltar para a biblioteca"
                title="Voltar para a biblioteca"
                class="w-10 h-10 sm:w-12 sm:h-12 flex items-center justify-center bg-[var(--ui-mid)] border border-[var(--ui-light)] rounded-xl hover:bg-[var(--ui-light)] transition-all active:scale-95 shrink-0"
            >
                <svg
                    class="w-5 h-5 sm:w-6 sm:h-6"
                    fill="none"
                    stroke="currentColor"
                    viewBox="0 0 24 24"
                >
                    <path
                        stroke-linecap="round"
                        stroke-linejoin="round"
                        stroke-width="2"
                        d="M15 19l-7-7 7-7"
                    ></path>
                </svg>
            </button>
            <div class="flex-grow min-w-0 relative group">
                <div class="absolute inset-x-0 -bottom-1 h-0.5 bg-[var(--music-color)]/20 opacity-0 group-hover:opacity-100 transition-opacity"></div>
                <label class="sr-only" for="track-name">Nome da Música</label>
                <input
                    id="track-name"
                    type="text"
                    bind:value={track.name}
                    onchange={() => onSave(track)}
                    class="bg-transparent border-none text-2xl sm:text-4xl font-black text-[var(--text-main)] outline-none w-full truncate placeholder-[var(--text-dim)] focus:text-[var(--music-color)] transition-colors"
                    title="Clique para editar"
                    placeholder="Nome da Música"
                />
                <p class="text-[9px] sm:text-[11px] font-black uppercase tracking-[0.3em] sm:tracking-[0.4em] text-[var(--text-dim)] mt-1">Configuração de Faixa</p>
            </div>
        </div>

        <button
            onclick={() => onRemove(track.id)}
            class="w-full sm:w-12 h-14 sm:h-12 flex items-center justify-center gap-2 bg-red-500/10 border border-red-500/20 text-red-500 rounded-xl hover:bg-red-500 hover:text-white transition-all active:scale-95 group shrink-0"
            aria-label="Remover música da biblioteca"
            title="Remover música da biblioteca"
        >
            <svg
                class="w-5 h-5 sm:w-6 sm:h-6"
                fill="none"
                stroke="currentColor"
                viewBox="0 0 24 24"
            >
                <path
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    stroke-width="2"
                    d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16"
                ></path>
            </svg>
            <span class="sm:hidden text-[10px] font-black uppercase tracking-widest">Remover Áudio</span>
        </button>
    </header>

    <div class="grid grid-cols-1 lg:grid-cols-2 gap-12">
        <!-- Player Section -->
        <div
            class="space-y-8 bg-[var(--ui-mid)] p-10 rounded-[2.5rem] border border-[var(--ui-light)] min-h-[400px] flex flex-col"
        >
            <div class="flex items-center justify-between">
                <h3
                    class="text-xs font-black uppercase tracking-widest text-[var(--text-dim)]"
                >
                    Player de Preview
                </h3>
                <div class="flex items-center gap-2">
                    <div
                        class="w-2 h-2 rounded-full {track.exists === false ? 'bg-red-500 shadow-[0_0_10px_rgba(239,68,68,0.5)]' : (isPlaying
                            ? 'bg-green-500 shadow-[0_0_10px_rgba(34,197,94,0.5)] animate-pulse'
                            : 'bg-zinc-600')}"
                    ></div>
                    <span
                        class="text-[10px] font-black uppercase tracking-widest text-[var(--text-dim)]"
                        >{track.exists === false ? "Erro de Ficheiro" : (isPlaying ? "Reproduzindo" : "Parado")}</span
                    >
                </div>
            </div>

            {#if track.exists === false}
                <div class="flex-1 flex flex-col items-center justify-center text-center space-y-8 px-4 animate-in fade-in zoom-in duration-500">
                    <div class="w-24 h-24 bg-red-400/10 rounded-full flex items-center justify-center text-red-400 border-2 border-dashed border-red-400/30">
                        <svg class="w-10 h-10" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z"></path>
                        </svg>
                    </div>
                    
                    <div class="space-y-4">
                        <h4 class="text-xl font-bold text-[var(--text-main)]">Ficheiro não encontrado</h4>
                        <p class="text-sm text-[var(--text-dim)] max-w-sm mx-auto leading-relaxed">
                            Não conseguimos localizar o áudio. O ficheiro original pode ter sido movido ou renomeado.
                        </p>
                    </div>

                    <div class="w-full space-y-3 bg-[var(--ui-dark)]/50 p-6 rounded-3xl border border-red-500/10">
                        <p class="text-[10px] font-black uppercase tracking-widest text-[var(--text-dim)] mb-2">Sugestões de solução:</p>
                        <div class="flex flex-col gap-3 text-left">
                            <div class="flex items-start gap-3">
                                <div class="w-5 h-5 rounded-full bg-red-400/20 flex items-center justify-center text-[10px] font-bold text-red-400 shrink-0 mt-0.5">1</div>
                                <p class="text-xs text-[var(--text-dim)]">Coloque o ficheiro novamente na pasta original:</p>
                            </div>
                            <div class="ml-8 text-[10px] font-mono break-all text-red-400/70 bg-black/20 p-2 rounded-lg leading-tight">
                                {track.path}
                            </div>
                            <div class="flex items-start gap-3 pt-2">
                                <div class="w-5 h-5 rounded-full bg-red-400/20 flex items-center justify-center text-[10px] font-bold text-red-400 shrink-0 mt-0.5">2</div>
                                <p class="text-xs text-[var(--text-dim)]">Ou remova esta entrada da biblioteca e importe o áudio novamente do novo local.</p>
                            </div>
                        </div>
                    </div>
                </div>
            {:else}
                <div class="flex flex-col items-center gap-10 py-6">
                    <!-- Real-time Visualizer -->
                    <div class="flex items-end gap-1.5 h-32 w-full px-4 overflow-hidden">
                        {#if isSpectrumActive}
                            {#each spectrum as amplitude, i}
                                <div
                                    class="flex-1 bg-[var(--text-main)] rounded-t-full transition-all duration-75"
                                    style="height: {Math.min(100, amplitude * 350)}%; opacity: {0.4 + (i / 24) * 0.6}"
                                ></div>
                            {/each}
                        {:else}
                            <!-- Fallback visualizer -->
                            {#each Array(24) as _, i}
                                <div
                                    class="flex-1 bg-[var(--text-main)]/20 rounded-t-full animate-visualizer"
                                    style="animation-delay: {i * 0.05}s; height: {isPlaying ? '15%' : '4px'}"
                                ></div>
                            {/each}
                        {/if}
                    </div>

                    <div class="w-full space-y-4">
                        <div class="flex items-center gap-4">
                            <span
                                class="text-[12px] font-mono font-bold text-[var(--text-dim)] w-12"
                                >{formatTime(position)}</span
                            >
                            <!-- svelte-ignore a11y_click_events_have_key_events -->
                            <!-- svelte-ignore a11y_no_static_element_interactions -->
                            <div
                                class="flex-1 relative h-4 bg-[var(--ui-dark)] rounded-full group cursor-pointer flex items-center"
                                onclick={handleBarClick}
                            >
                                <div class="absolute inset-x-0 h-1.5 bg-[var(--ui-light)]/10 rounded-full"></div>
                                <div
                                    class="absolute left-0 h-1.5 bg-[var(--text-main)] opacity-80 {isDragging
                                        ? ''
                                        : 'transition-all duration-[400ms] linear'}"
                                    style="width: {duration > 0
                                        ? (position / duration) * 100
                                        : 0}%"
                                ></div>
                                <input
                                    type="range"
                                    min="0"
                                    max={duration || 100}
                                    bind:value={position}
                                    oninput={handleInput}
                                    onchange={seek}
                                    class="absolute inset-0 w-full h-full opacity-0 cursor-pointer z-10"
                                />
                            </div>
                            <span
                                class="text-[12px] font-mono font-bold text-[var(--text-dim)] w-12 text-right"
                                >{formatTime(duration)}</span
                            >
                        </div>

                        <div class="flex items-center justify-center gap-10 pt-4">
                            <button
                                onclick={togglePreview}
                                aria-label={isPlaying
                                    ? "Pausar preview"
                                    : "Reproduzir preview"}
                                title={isPlaying
                                    ? "Pausar preview"
                                    : "Reproduzir preview"}
                                class="w-20 h-20 flex items-center justify-center bg-[var(--text-main)] text-[var(--ui-dark)] rounded-3xl shadow-2xl active:scale-95 transition-all"
                            >
                                {#if isPlaying}
                                    <svg
                                        class="!w-8 !h-8 !transition-none"
                                        fill="currentColor"
                                        viewBox="0 0 24 24"
                                        ><path d="M6 19h4V5H6v14zm8-14v14h4V5h-4z"
                                        ></path></svg
                                    >
                                {:else}
                                    <svg
                                        class="!w-8 !h-8 !transition-none translate-x-1"
                                        fill="currentColor"
                                        viewBox="0 0 24 24"
                                        ><path d="M8 5v14l11-7z"></path></svg
                                    >
                                {/if}
                            </button>

                            <div
                                class="flex items-center gap-4 bg-[var(--ui-dark)] px-6 py-3 rounded-2xl border border-[var(--ui-light)]/20"
                            >
                                <svg
                                    class="w-4 h-4 text-[var(--text-dim)]"
                                    fill="none"
                                    stroke="currentColor"
                                    viewBox="0 0 24 24"
                                >
                                    <path
                                        stroke-linecap="round"
                                        stroke-linejoin="round"
                                        stroke-width="2"
                                        d="M15.536 8.464a5 5 0 010 7.072m2.828-9.9a9 9 0 010 12.728M5.586 15H4a1 1 0 01-1-1v-4a1 1 0 011-1h1.586l4.707-4.707C10.923 3.663 12 4.109 12 5v14c0 .891-1.077 1.337-1.707.707L5.586 15z"
                                    ></path>
                                </svg>
                                <input
                                    type="range"
                                    min="0"
                                    max="1"
                                    step="0.01"
                                    bind:value={previewVolume}
                                    oninput={updateVolume}
                                    class="w-24 accent-[var(--text-main)] cursor-pointer"
                                />
                            </div>
                        </div>
                    </div>
                </div>
            {/if}
        </div>

        <!-- Settings Section -->
        <div class="space-y-12">
            <div
                class="bg-[var(--ui-mid)] p-10 rounded-[2.5rem] border border-[var(--ui-light)] space-y-8"
            >
                <div>
                    <h3
                        class="text-xs font-black uppercase tracking-widest text-[var(--text-dim)]"
                    >
                        Tags de Canais
                    </h3>
                    <p
                        class="text-[10px] text-[var(--text-dim)] opacity-60 mt-2"
                    >
                        Defina em quais canais esta trilha deve aparecer no
                        editor de cenários
                    </p>
                </div>

                <div class="grid grid-cols-1 gap-3">
                    {#each tags as tag}
                        {@const color =
                            tag === "music"
                                ? "var(--music-color)"
                                : tag === "ambience"
                                  ? "var(--ambient-color)"
                                  : "var(--sfx-color)"}
                        {@const label =
                            tag === "music"
                                ? "Músicas"
                                : tag === "ambience"
                                  ? "Ambiência"
                                  : "Efeitos (SFX)"}

                        <button
                            onclick={() => {
                                toggleTag(tag);
                                onSave(track);
                            }}
                            class="flex items-center justify-between p-5 rounded-2xl border transition-all duration-300 group {track.tags.includes(
                                tag,
                            )
                                ? 'bg-[var(--text-main)]/5 border-[var(--text-main)]/20'
                                : 'bg-transparent border-[var(--ui-light)] opacity-50 hover:opacity-100'}"
                        >
                            <div class="flex items-center gap-4">
                                <div
                                    class="w-3 h-3 rounded-full"
                                    style="background-color: {color}"
                                ></div>
                                <span
                                    class="text-sm font-bold {track.tags.includes(
                                        tag,
                                    )
                                        ? 'text-[var(--text-main)]'
                                        : 'text-[var(--text-dim)]'}"
                                    >{label}</span
                                >
                            </div>
                            <div
                                class="w-6 h-6 rounded-lg border-2 flex items-center justify-center transition-all {track.tags.includes(
                                    tag,
                                )
                                    ? 'bg-[var(--text-main)] border-[var(--text-main)] text-[var(--ui-dark)]'
                                    : 'border-[var(--ui-light)] text-transparent'}"
                            >
                                <svg
                                    class="w-4 h-4"
                                    fill="none"
                                    stroke="currentColor"
                                    viewBox="0 0 24 24"
                                >
                                    <path
                                        stroke-linecap="round"
                                        stroke-linejoin="round"
                                        stroke-width="3"
                                        d="M5 13l4 4L19 7"
                                    ></path>
                                </svg>
                            </div>
                        </button>
                    {/each}
                </div>

                {#if track.tags.length === 0}
                    <div
                        class="p-4 bg-[var(--music-color)]/5 border border-[var(--music-color)]/20 rounded-xl"
                    >
                        <p
                            class="text-[10px] text-[var(--music-color)] font-bold uppercase tracking-widest leading-relaxed"
                        >
                            <span class="mr-2">💡</span> Nenhuma tag definida: Esta
                            trilha aparecerá em todos os canais por padrão.
                        </p>
                    </div>
                {/if}
            </div>

            <div
                class="bg-[var(--ui-mid)] p-10 rounded-[2.5rem] border border-[var(--ui-light)] space-y-6"
            >
                <h3
                    class="text-xs font-black uppercase tracking-widest text-[var(--text-dim)]"
                >
                    Informações do Ficheiro
                </h3>
                <div class="space-y-4">
                    <div class="flex flex-col gap-1">
                        <span
                            class="text-[9px] font-black uppercase tracking-widest text-[var(--text-dim)] opacity-50"
                            >Localização</span
                        >
                        <p
                            class="text-xs font-mono text-zinc-400 break-all bg-[var(--ui-dark)]/50 p-4 rounded-xl border border-[var(--ui-light)]/10"
                        >
                            {track.path}
                        </p>
                    </div>
                </div>
            </div>
        </div>
    </div>
</div>

<style>
    @keyframes visualizer {
        0%, 100% { transform: scaleY(0.8); }
        50% { transform: scaleY(1.2); }
    }
    .animate-visualizer {
        animation: visualizer 2s ease-in-out infinite;
    }
</style>
