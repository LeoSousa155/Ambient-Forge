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
    let interval: any;

    async function togglePreview() {
        if (isPlaying) {
            await invoke("pause_audio", { path: track.path, channel: "music" });
            isPlaying = false;
        } else {
            await invoke("play_audio", { path: track.path, channel: "music" });
            isPlaying = true;
        }
    }

    function handleInput(e: any) {
        const pos = parseInt(e.target.value);
        position = pos;
        isDragging = true;
        lastSeekTime = Date.now();
    }

    async function seek(e: any) {
        const pos = parseInt(e.currentTarget.value);
        console.warn(
            `[MusicEditor] SEEK START: pos=${pos}ms path=${track.path}`,
        );
        position = pos;
        isDragging = false;
        lastSeekTime = Date.now();

        try {
            const result = await invoke("seek_audio", {
                path: track.path,
                channel: "music",
                position_ms: pos,
            });
            console.warn(`[MusicEditor] SEEK SUCCESS: result=${result}`);

            if (!isPlaying) {
                console.log("[MusicEditor] Auto-playing preview after seek");
                await togglePreview();
            }
        } catch (err) {
            console.error("[MusicEditor] SEEK FAILED:", err);
        } finally {
            lastSeekTime = Date.now();
            isDragging = false;
        }
    }

    onMount(async () => {
        // Prepare audio in backend to allow immediate seeking and duration fetching
        try {
            await invoke("load_audio", { path: track.path, channel: "music" });
        } catch (e) {
            console.error("Failed to load audio:", e);
        }

        // Fetch real duration immediately to enable the seek bar before playback
        try {
            const durationMs = await invoke<number>("get_audio_duration", {
                path: track.path,
            });
            if (durationMs > 0) duration = durationMs;
        } catch (e) {}

        // Initial sync for position
        try {
            const status: any = await invoke("get_track_status", {
                path: track.path,
                channel: "music",
            });
            if (status) {
                position = status.position_ms;
                if (status.duration_ms > 0) duration = status.duration_ms;
            }
        } catch (e) {}
    });

    function onDragStart() {
        isDragging = true;
    }

    function onDragEnd() {
        // We let seek handle the isDragging reset to be safer
    }

    async function updateVolume() {
        await invoke("set_volume", {
            path: track.path,
            channel: "music",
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
                if (isDragging || Date.now() - lastSeekTime < 2000) return;
                try {
                    const status: any = await invoke("get_track_status", {
                        path: track.path,
                        channel: "music",
                    });
                    if (status) {
                        position = status.position_ms;
                        duration = status.duration_ms;
                        if (!status.is_playing && isPlaying) isPlaying = false;
                    }
                } catch (e) {}
            },
            isPlaying ? 100 : 500,
        );
        return () => clearInterval(interval);
    });

    onDestroy(async () => {
        // ALWAYS try to stop preview on "music" channel if it was active
        await invoke("stop_audio", { path: track.path, channel: "music" });
    });

    const tags = ["music", "ambience", "sfx"];
</script>

<div class="space-y-12 animate-in fade-in slide-in-from-bottom-4 duration-500">
    <header class="flex items-center justify-between gap-8">
        <div class="flex items-center gap-6 flex-grow">
            <button
                onclick={onClose}
                aria-label="Voltar para a biblioteca"
                title="Voltar para a biblioteca"
                class="w-12 h-12 flex items-center justify-center bg-[var(--ui-mid)] border border-[var(--ui-light)] rounded-xl hover:bg-[var(--ui-light)] transition-all active:scale-95"
            >
                <svg
                    class="w-6 h-6"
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
            <div class="flex-grow">
                <input
                    type="text"
                    bind:value={track.name}
                    onchange={() => onSave(track)}
                    class="bg-transparent border-none text-4xl font-black text-white focus:ring-4 focus:ring-[var(--music-color)]/10 rounded-xl px-4 -ml-4 transition-all outline-none w-full"
                />
                <p
                    class="text-[11px] font-black uppercase tracking-[0.4em] text-[var(--text-dim)] mt-2"
                >
                    Editando propriedades da faixa
                </p>
            </div>
        </div>

        <button
            onclick={() => onRemove(track.id)}
            class="w-12 h-12 flex items-center justify-center bg-red-500/10 border border-red-500/20 text-red-400 rounded-xl hover:bg-red-500 hover:text-white transition-all active:scale-95 group"
            aria-label="Remover música da biblioteca"
            title="Remover música da biblioteca"
        >
            <svg
                class="w-6 h-6"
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
        </button>
    </header>

    <div class="grid grid-cols-1 lg:grid-cols-2 gap-12">
        <!-- Player Section -->
        <div
            class="space-y-8 bg-[var(--ui-mid)] p-10 rounded-[2.5rem] border border-[var(--ui-light)]"
        >
            <div class="flex items-center justify-between">
                <h3
                    class="text-xs font-black uppercase tracking-widest text-[var(--text-dim)]"
                >
                    Player de Preview
                </h3>
                <div class="flex items-center gap-2">
                    <div
                        class="w-2 h-2 rounded-full {isPlaying
                            ? 'bg-green-500 shadow-[0_0_10px_rgba(34,197,94,0.5)] animate-pulse'
                            : 'bg-zinc-600'}"
                    ></div>
                    <span
                        class="text-[10px] font-black uppercase tracking-widest text-[var(--text-dim)]"
                        >{isPlaying ? "Reproduzindo" : "Parado"}</span
                    >
                </div>
            </div>

            <div class="flex flex-col items-center gap-10 py-6">
                <!-- Visualizer Placeholder (Simplified) -->
                <div
                    class="flex items-end gap-1.5 h-32 w-full px-10 opacity-60"
                >
                    {#each Array(20) as _, i}
                        <div
                            class="flex-1 bg-white rounded-t-full transition-all duration-300"
                            style="height: {isPlaying
                                ? 20 + Math.random() * 80 + '%'
                                : '4px'}; opacity: {0.3 + (i / 20) * 0.7}"
                        ></div>
                    {/each}
                </div>

                <div class="w-full space-y-4">
                    <div class="flex items-center gap-4">
                        <span
                            class="text-[10px] font-mono text-[var(--text-dim)] w-10"
                            >{formatTime(position)}</span
                        >
                        <div
                            class="flex-1 relative h-1.5 bg-[var(--ui-dark)] rounded-full overflow-hidden group"
                        >
                            <div
                                class="absolute left-0 h-full bg-white opacity-80 {isDragging
                                    ? ''
                                    : 'transition-all duration-[400ms] linear'}"
                                style="width: {duration > 0
                                    ? (position / duration) * 100
                                    : 0}%"
                            ></div>
                            <input
                                type="range"
                                min="0"
                                max={duration}
                                bind:value={position}
                                oninput={handleInput}
                                onmousedown={onDragStart}
                                onmouseup={onDragEnd}
                                onchange={seek}
                                class="absolute inset-0 w-full h-full opacity-0 cursor-pointer z-10"
                            />
                        </div>
                        <span
                            class="text-[10px] font-mono text-[var(--text-dim)] w-10 text-right"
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
                            class="w-20 h-20 flex items-center justify-center bg-white text-[var(--ui-dark)] rounded-3xl shadow-2xl hover:scale-105 active:scale-95 transition-all"
                        >
                            {#if isPlaying}
                                <svg
                                    class="w-8 h-8"
                                    fill="currentColor"
                                    viewBox="0 0 24 24"
                                    ><path d="M6 19h4V5H6v14zm8-14v14h4V5h-4z"
                                    ></path></svg
                                >
                            {:else}
                                <svg
                                    class="w-8 h-8 translate-x-1"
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
                                class="w-24 accent-white cursor-pointer"
                            />
                        </div>
                    </div>
                </div>
            </div>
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
                                ? 'bg-white/5 border-white/20'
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
                                        ? 'text-white'
                                        : 'text-[var(--text-dim)]'}"
                                    >{label}</span
                                >
                            </div>
                            <div
                                class="w-6 h-6 rounded-lg border-2 flex items-center justify-center transition-all {track.tags.includes(
                                    tag,
                                )
                                    ? 'bg-white border-white text-[var(--ui-dark)]'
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
