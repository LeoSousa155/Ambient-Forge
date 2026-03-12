<script lang="ts">
    import { invoke } from "@tauri-apps/api/core";
    import { open } from "@tauri-apps/plugin-dialog";
    import { Store } from "@tauri-apps/plugin-store";
    import { onMount, onDestroy } from "svelte";

    import ConfirmationModal from "$lib/components/ConfirmationModal.svelte";
    import MusicEditor from "$lib/components/MusicEditor.svelte";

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

    let tracks = $state<Track[]>([]);
    let currentChannel = $state<"music" | "ambience" | "sfx">("music");
    let store = $state<Store | null>(null);
    let searchQuery = $state("");

    // View States
    let currentView = $state<"list" | "edit">("list");
    let editingTrackId = $state<string | null>(null);

    const editingTrack = $derived(tracks.find((t) => t.id === editingTrackId));

    let deleteModalShow = $state(false);
    let deleteTrackId = $state<string | null>(null);
    let selectedTrackIds = $state<string[]>([]);
    let isBulkDelete = $state(false);

    const filteredTracks = $derived(
        tracks.filter((t) =>
            t.name.toLowerCase().includes(searchQuery.toLowerCase()),
        ),
    );

    async function verifyTracks() {
        if (tracks.length === 0) return;
        const potentialUpdates = await Promise.all(
            tracks.map(async (t) => {
                const exists = await invoke<boolean>("check_path_exists", {
                    path: t.path,
                });
                return { ...t, exists };
            }),
        );
        tracks = potentialUpdates;
    }

    onMount(async () => {
        try {
            const BASE_PATH = "c:\\Users\\Leonardo\\Github Projects\\Ambient-Forge\\static\\";

            store = await Store.load("tracks.json", {
                autoSave: true,
                defaults: { tracks: [] },
            });
            let savedTracks = await store.get<Track[]>("tracks");

            // Initialize Default Tracks if empty
            if (!savedTracks || savedTracks.length === 0) {
                const defaultTracks: Track[] = [
                    {
                        id: "default-music-1",
                        name: "I Really Want to Stay At Your House",
                        path: BASE_PATH + "I Really Want to Stay At Your House.mp3",
                        playing: false,
                        volume: 0.8,
                        channel: "music",
                        tags: ["music"]
                    },
                    {
                        id: "default-ambient-1",
                        name: "Chuva Relaxante",
                        path: BASE_PATH + "rain.mp3",
                        playing: false,
                        volume: 0.6,
                        channel: "ambience",
                        tags: ["ambience"]
                    },
                    {
                        id: "default-sfx-1",
                        name: "Efeito FAA",
                        path: BASE_PATH + "faa.mp3",
                        playing: false,
                        volume: 1.0,
                        channel: "sfx",
                        tags: ["sfx"]
                    }
                ];
                await store.set("tracks", defaultTracks);
                savedTracks = defaultTracks;
            }

            if (savedTracks) {
                tracks = savedTracks.map((t) => ({
                    ...t,
                    playing: false,
                    tags: t.tags || [],
                }));
                await verifyTracks();
            }
        } catch (e) {
            console.error("Failed to load store:", e);
        }
    });

    onDestroy(async () => {
        // Stop only playing tracks from library during transitions
        const activeTracks = tracks.filter((t) => t.playing);
        for (const track of activeTracks) {
            await invoke("stop_audio", {
                path: track.path,
                channel: track.channel,
            });
        }
    });

    // Periodic sync of library play states and file existence
    $effect(() => {
        const interval = setInterval(
            async () => {
                // Verify track existence periodically
                await verifyTracks();

                const updated = [...tracks];
                let changed = false;

                for (let i = 0; i < updated.length; i++) {
                    const track = updated[i];
                    try {
                        const status = await invoke<any>("get_track_status", {
                            path: track.path,
                            channel: track.channel,
                        });
                        if (status && status.is_playing !== track.playing) {
                            updated[i] = {
                                ...track,
                                playing: status.is_playing,
                            };
                            changed = true;
                        }
                    } catch (e) {
                        if (track.playing) {
                            updated[i] = { ...track, playing: false };
                            changed = true;
                        }
                    }
                }

                if (changed) {
                    tracks = updated;
                }
            },
            tracks.some((t) => t.playing) ? 800 : 3000,
        );
        return () => clearInterval(interval);
    });

    async function addMusic() {
        const selected = await open({
            multiple: true,
            filters: [{ name: "Audio", extensions: ["mp3", "wav", "ogg"] }],
        });

        if (Array.isArray(selected)) {
            for (const path of selected) {
                const name = path.split(/[\\/]/).pop() || "Unknown";
                if (!tracks.find((t) => t.path === path)) {
                    tracks.push({
                        id: Math.random().toString(36).substr(2, 9),
                        name,
                        path,
                        playing: false,
                        volume: 1.0,
                        channel: currentChannel,
                        exists: true,
                        tags: [],
                    });
                }
            }
            if (store) store.set("tracks", tracks);
        }
    }

    async function togglePlay(track: Track) {
        if (track.playing) {
            await invoke("pause_audio", {
                path: track.path,
                channel: track.channel,
            });
            track.playing = false;
        } else {
            await invoke("play_audio", {
                path: track.path,
                channel: track.channel,
            });
            track.playing = true;
        }
        tracks = [...tracks];
    }

    async function updateVolume(track: Track, volume: number) {
        track.volume = volume;
        await invoke("set_volume", {
            path: track.path,
            channel: track.channel,
            volume,
        });
        tracks = [...tracks];
        if (store) store.set("tracks", tracks);
    }

    function requestRemoveTrack(id: string) {
        deleteTrackId = id;
        isBulkDelete = false;
        deleteModalShow = true;
    }

    function requestBulkDelete() {
        if (selectedTrackIds.length === 0) return;
        isBulkDelete = true;
        deleteModalShow = true;
    }

    async function confirmRemove() {
        if (isBulkDelete) {
            tracks = tracks.filter((t) => !selectedTrackIds.includes(t.id));
            selectedTrackIds = [];
        } else if (deleteTrackId) {
            tracks = tracks.filter((t) => t.id !== deleteTrackId);
            if (editingTrackId === deleteTrackId) {
                currentView = "list";
                editingTrackId = null;
            }
        }
        if (store) store.set("tracks", tracks);
        deleteModalShow = false;
        deleteTrackId = null;
        isBulkDelete = false;
    }

    async function openEditor(id: string) {
        // Stop any library playback before switching to detail view
        for (const t of tracks) {
            if (t.playing) {
                await invoke("stop_audio", {
                    path: t.path,
                    channel: t.channel,
                });
                t.playing = false;
            }
        }
        tracks = [...tracks];
        editingTrackId = id;
        currentView = "edit";
    }

    function closeEditor() {
        // Ensure the track we were editing is marked as not playing when returning
        if (editingTrackId) {
            const track = tracks.find((t) => t.id === editingTrackId);
            if (track) {
                track.playing = false;
                tracks = [...tracks];
            }
        }
        currentView = "list";
        editingTrackId = null;
    }

    function saveTrack() {
        if (store) store.set("tracks", tracks);
    }
</script>

<div class="px-6 md:p-10 space-y-8 md:space-y-12 bg-transparent pb-20 max-w-6xl mx-auto text-[var(--text-main)]">
    {#if currentView === "list"}
        <header
            class="flex flex-col md:flex-row md:items-end justify-between border-b border-[var(--ui-light)] pb-8 md:pb-10 gap-8"
        >
            <div class="space-y-6 flex-1">
                <div>
                    <h1 class="text-3xl md:text-4xl font-black text-[var(--text-main)] tracking-tight">
                        Biblioteca de <span class="text-[var(--music-color)]"
                            >Músicas</span
                        >
                    </h1>
                    <p
                        class="text-[10px] md:text-[11px] font-black uppercase tracking-[0.4em] text-[var(--text-dim)] mt-2"
                    >
                        Importe e gerencie seus arquivos de áudio
                    </p>
                </div>

                <!-- Search Bar -->
                <div class="relative w-full md:max-w-md group">
                    <input
                        type="text"
                        bind:value={searchQuery}
                        placeholder="Procurar músicas..."
                        class="w-full bg-[var(--ui-mid)] border border-[var(--ui-light)] rounded-2xl px-12 py-4 text-sm text-[var(--text-main)] placeholder-[var(--text-dim)] outline-none focus:border-[var(--music-color)]/50 focus:ring-4 focus:ring-[var(--music-color)]/5 transition-all"
                    />
                    <svg
                        class="absolute left-4 top-1/2 -translate-y-1/2 w-5 h-5 text-[var(--text-dim)] group-focus-within:text-[var(--music-color)] transition-colors"
                        fill="none"
                        stroke="currentColor"
                        viewBox="0 0 24 24"
                        ><path
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            stroke-width="2"
                            d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z"
                        ></path></svg
                    >
                    {#if searchQuery}
                        <button
                            onclick={() => (searchQuery = "")}
                            class="absolute right-4 top-1/2 -translate-y-1/2 text-[var(--text-dim)] hover:text-[var(--text-main)] transition-colors"
                            aria-label="Limpar busca"
                            title="Limpar busca"
                        >
                            <svg
                                class="w-4 h-4"
                                fill="currentColor"
                                viewBox="0 0 24 24"
                            >
                                <path
                                    d="M19 6.41L17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z"
                                ></path>
                            </svg>
                        </button>
                    {/if}
                </div>

                <!-- Bulk Actions -->
                {#if filteredTracks.length > 0}
                    <div class="flex items-center gap-4 bg-[var(--ui-mid)]/50 border border-[var(--ui-light)]/50 px-6 py-3 rounded-2xl">
                        <label class="flex items-center gap-3 cursor-pointer group">
                            <div class="relative w-5 h-5">
                                <input
                                    type="checkbox"
                                    checked={selectedTrackIds.length === filteredTracks.length && filteredTracks.length > 0}
                                    onchange={(e) => {
                                        if (e.currentTarget.checked) {
                                            selectedTrackIds = filteredTracks.map(t => t.id);
                                        } else {
                                            selectedTrackIds = [];
                                        }
                                    }}
                                    class="peer absolute inset-0 opacity-0 cursor-pointer z-10"
                                />
                                <div class="absolute inset-0 border-2 border-[var(--ui-light)] rounded-md transition-all peer-checked:bg-[var(--music-color)] peer-checked:border-[var(--music-color)] group-hover:border-[var(--music-color)]/50"></div>
                                <svg class="absolute inset-1 w-3 h-3 text-[var(--ui-dark)] opacity-0 peer-checked:opacity-100 transition-opacity" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="4" d="M5 13l4 4L19 7"></path>
                                </svg>
                            </div>
                            <span class="text-[10px] font-black uppercase tracking-widest text-[var(--text-dim)] group-hover:text-[var(--text-main)] transition-colors">
                                {selectedTrackIds.length === filteredTracks.length ? 'Desmarcar Todos' : 'Selecionar Todos'}
                            </span>
                        </label>

                        <div class="h-4 w-px bg-[var(--ui-light)]"></div>

                        {#if selectedTrackIds.length > 0}
                            <button
                                onclick={requestBulkDelete}
                                class="flex items-center gap-2 text-red-500 hover:text-red-400 transition-colors"
                            >
                                <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16"></path>
                                </svg>
                                <span class="text-[10px] font-black uppercase tracking-widest">Apagar Selecionados ({selectedTrackIds.length})</span>
                            </button>
                        {:else}
                            <span class="text-[10px] font-black uppercase tracking-widest text-[var(--text-dim)] opacity-40 italic">
                                Selecione itens para ações em massa
                            </span>
                        {/if}
                    </div>
                {/if}
            </div>

            <button
                onclick={addMusic}
                class="w-full md:w-auto bg-[var(--music-color)] hover:bg-[#ffe066] active:scale-95 text-[var(--ui-dark)] font-black uppercase text-[11px] tracking-widest px-8 py-4 rounded-xl transition-all shadow-lg shadow-[var(--music-color)]/10 flex items-center justify-center gap-2 whitespace-nowrap"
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
                        d="M12 4v16m8-8H4"
                    ></path>
                </svg>
                Adicionar Arquivos
            </button>
        </header>

        <section class="grid gap-3">
            {#each filteredTracks as track (track.id)}
                <!-- svelte-ignore a11y_click_events_have_key_events -->
                <!-- svelte-ignore a11y_no_static_element_interactions -->
                <div
                    onclick={() => openEditor(track.id)}
                    class="flex flex-col sm:flex-row sm:items-center gap-4 sm:gap-6 bg-[var(--ui-mid)] border border-[var(--ui-light)] p-4 sm:p-5 rounded-3xl group transition-all duration-300 hover:border-[var(--music-color)]/30 cursor-pointer {track.exists === false ? 'opacity-50 grayscale' : ''} {selectedTrackIds.includes(track.id) ? 'ring-2 ring-[var(--music-color)] border-[var(--music-color)]/50 bg-[var(--music-color)]/5' : ''}"
                >
                    <div class="flex items-start sm:items-center gap-4 flex-grow min-w-0">
                        <!-- Checkbox -->
                        <!-- svelte-ignore a11y_click_events_have_key_events -->
                        <!-- svelte-ignore a11y_no_static_element_interactions -->
                        <div 
                            onclick={(e) => {
                                e.stopPropagation();
                                if (selectedTrackIds.includes(track.id)) {
                                    selectedTrackIds = selectedTrackIds.filter(id => id !== track.id);
                                } else {
                                    selectedTrackIds = [...selectedTrackIds, track.id];
                                }
                            }}
                            class="relative w-6 h-6 flex-shrink-0"
                        >
                            <div class="absolute inset-0 border-2 border-[var(--ui-light)] rounded-lg transition-all {selectedTrackIds.includes(track.id) ? 'bg-[var(--music-color)] border-[var(--music-color)]' : 'group-hover:border-[var(--music-color)]/40'}"></div>
                            <svg class="absolute inset-1 w-4 h-4 text-[var(--ui-dark)] opacity-0 {selectedTrackIds.includes(track.id) ? 'opacity-100' : ''} transition-opacity" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="4" d="M5 13l4 4L19 7"></path>
                            </svg>
                        </div>

                        <button
                            onclick={(e) => {
                                e.stopPropagation();
                                togglePlay(track);
                            }}
                            class="w-12 h-12 flex items-center justify-center rounded-2xl transition-all active:scale-90 flex-shrink-0 shadow-lg"
                            aria-label={track.playing ? "Pausar" : "Reproduzir"}
                            title={track.playing ? "Pausar" : "Reproduzir"}
                            disabled={track.exists === false}
                            style="background-color: {track.exists === false ? 'var(--ui-light)' : (track.playing ? 'var(--text-main)' : 'var(--ui-light)')}; color: {track.playing ? 'var(--ui-dark)' : 'var(--text-dim)'}; cursor: {track.exists === false ? 'not-allowed' : 'pointer'};"
                        >
                            {#if track.playing}
                                <svg
                                    fill="currentColor"
                                    class="w-5 h-5"
                                    viewBox="0 0 24 24"
                                    ><path d="M6 19h4V5H6v14zm8-14v14h4V5h-4z"
                                    ></path></svg
                                >
                            {:else}
                                <svg
                                    fill="currentColor"
                                    class="w-5 h-5 translate-x-0.5"
                                    viewBox="0 0 24 24"
                                    ><path d="M8 5v14l11-7z"></path></svg
                                >
                            {/if}
                        </button>

                        <div class="flex-grow min-w-0 space-y-1">
                            <div class="flex flex-wrap items-center gap-x-3 gap-y-1">
                                <h3
                                    class="text-[var(--text-main)] font-bold text-lg group-hover:text-[var(--music-color)] transition-colors break-words overflow-hidden"
                                >
                                    {track.name}
                                </h3>

                                <div class="flex items-center gap-2">
                                    {#if track.exists === false}
                                        <div class="flex items-center gap-1.5 bg-red-500/10 border border-red-500/20 px-2 py-0.5 rounded-lg flex-shrink-0">
                                            <svg class="w-3 h-3 text-red-400" fill="currentColor" viewBox="0 0 24 24">
                                                <path d="M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm1 15h-2v-2h2v2zm0-4h-2V7h2v6z"></path>
                                            </svg>
                                            <span class="text-[9px] text-red-400 font-bold uppercase tracking-widest">Erro de Arquivo</span>
                                        </div>
                                    {/if}

                                    <div class="flex gap-1 flex-shrink-0">
                                        {#if track.tags.includes("music") || track.tags.length === 0}
                                            <div
                                                class="w-1.5 h-1.5 rounded-full bg-[var(--music-color)] shadow-[0_0_8px_var(--music-color)]"
                                                title="Pode ser usado em Música"
                                            ></div>
                                        {/if}
                                        {#if track.tags.includes("ambience") || track.tags.length === 0}
                                            <div
                                                class="w-1.5 h-1.5 rounded-full bg-[var(--ambient-color)] shadow-[0_0_8px_var(--ambient-color)]"
                                                title="Pode ser usado em Ambiência"
                                            ></div>
                                        {/if}
                                        {#if track.tags.includes("sfx") || track.tags.length === 0}
                                            <div
                                                class="w-1.5 h-1.5 rounded-full bg-[var(--sfx-color)] shadow-[0_0_8px_var(--sfx-color)]"
                                                title="Pode ser usado em SFX"
                                            ></div>
                                        {/if}
                                    </div>
                                </div>
                            </div>
                            <p
                                class="text-[10px] text-[var(--text-dim)] break-all opacity-60 leading-relaxed max-w-2xl"
                            >
                                {track.path}
                            </p>
                        </div>
                    </div>

                    <div class="flex items-center justify-end gap-2 border-t border-white/5 sm:border-0 pt-3 sm:pt-0 shrink-0">
                        <button
                            onclick={(e) => {
                                e.stopPropagation();
                                requestRemoveTrack(track.id);
                            }}
                            class="p-3 text-[var(--text-dim)] hover:text-red-400 transition-colors opacity-100 sm:opacity-0 group-hover:opacity-100"
                            title="Remover música"
                        >
                            <svg
                                class="w-5 h-5"
                                fill="none"
                                stroke="currentColor"
                                viewBox="0 0 24 24"
                                ><path
                                    stroke-linecap="round"
                                    stroke-linejoin="round"
                                    stroke-width="2"
                                    d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16"
                                ></path></svg
                            >
                        </button>
                    </div>
                </div>
            {/each}

            {#if filteredTracks.length === 0}
                <div
                    class="py-40 flex flex-col items-center justify-center border-2 border-dashed border-[var(--ui-light)] rounded-3xl opacity-20"
                >
                    <svg
                        class="w-20 h-20 mb-6 text-[var(--text-dim)]"
                        fill="none"
                        stroke="currentColor"
                        viewBox="0 0 24 24"
                        ><path
                            d="M9 19V6l12-3v13M9 19c0 1.1-.9 2-2 2s-2-.9-2-2 .9-2 2-2 2 .9 2 2zM21 16c0 1.1-.9 2-2 2s-2-.9-2-2 .9-2 2-2 2 .9 2 2z"
                        ></path></svg
                    >
                    <p
                        class="text-xs font-black uppercase tracking-[0.3em] text-[var(--text-dim)]"
                    >
                        {searchQuery
                            ? "Nenhuma música encontrada"
                            : "Nenhuma música adicionada"}
                    </p>
                </div>
            {/if}
        </section>
    {:else if editingTrack}
        <MusicEditor
            track={editingTrack}
            onClose={closeEditor}
            onSave={saveTrack}
            onRemove={requestRemoveTrack}
        />
    {/if}
</div>

<ConfirmationModal
    show={deleteModalShow}
    title={isBulkDelete ? `Remover ${selectedTrackIds.length} Músicas?` : "Remover Música?"}
    message={isBulkDelete 
        ? `Esta ação removerá permanentemente ${selectedTrackIds.length} itens da sua biblioteca. Os ficheiros originais não serão apagados.`
        : "Esta ação não pode ser desfeita. A música será removida da sua biblioteca, mas o ficheiro original permanecerá no seu computador."}
    onConfirm={confirmRemove}
    onCancel={() => {
        deleteModalShow = false;
        isBulkDelete = false;
    }}
/>
