<script lang="ts">
    import { invoke } from "@tauri-apps/api/core";
    import { open } from "@tauri-apps/plugin-dialog";
    import { Store } from "@tauri-apps/plugin-store";
    import { onMount } from "svelte";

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
    }

    let tracks = $state<Track[]>([]);
    let currentChannel = $state<"music" | "ambience" | "sfx">("music");
    let store = $state<Store | null>(null);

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
            store = await Store.load("tracks.json", {
                autoSave: true,
                defaults: { tracks: [] },
            });
            const savedTracks = await store.get<Track[]>("tracks");
            if (savedTracks) {
                tracks = savedTracks.map((t) => ({ ...t, playing: false }));
                await verifyTracks();
            }
        } catch (e) {
            console.error("Failed to load store:", e);
        }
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

    async function removeTrack(id: string) {
        tracks = tracks.filter((t) => t.id !== id);
        if (store) store.set("tracks", tracks);
    }
</script>

<div class="p-10 space-y-12 bg-transparent pb-20 max-w-6xl mx-auto">
    <header
        class="flex items-end justify-between border-b border-[var(--ui-light)] pb-10"
    >
        <div>
            <h1 class="text-4xl font-black text-white tracking-tight">
                Biblioteca de <span class="text-[var(--music-color)]"
                    >Músicas</span
                >
            </h1>
            <p
                class="text-[11px] font-black uppercase tracking-[0.4em] text-[var(--text-dim)] mt-2"
            >
                Importe e gerencie seus arquivos de áudio
            </p>
        </div>

        <button
            onclick={addMusic}
            class="bg-[var(--music-color)] hover:bg-[#ffe066] active:scale-95 text-[var(--ui-dark)] font-black uppercase text-[11px] tracking-widest px-8 py-4 rounded-xl transition-all shadow-lg shadow-[var(--music-color)]/10 flex items-center gap-2"
        >
            Adicionar Arquivos
        </button>
    </header>

    <section class="grid gap-3">
        {#each tracks as track (track.id)}
            <div
                class="flex items-center gap-6 bg-[var(--ui-mid)] border border-[var(--ui-light)] p-4 rounded-2xl group transition-all duration-300 hover:border-[var(--ui-light)]/80"
            >
                <button
                    onclick={() => togglePlay(track)}
                    class="w-12 h-12 flex items-center justify-center rounded-xl transition-all active:scale-90 flex-shrink-0"
                    style="background-color: {track.playing
                        ? '#ffffff'
                        : 'var(--ui-light)'}; color: {track.playing
                        ? 'var(--ui-dark)'
                        : 'var(--text-dim)'};"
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

                <div class="flex-grow min-w-0">
                    <input
                        type="text"
                        bind:value={track.name}
                        onchange={() => store?.set("tracks", tracks)}
                        class="bg-transparent border-none text-zinc-100 font-bold text-lg focus:ring-1 focus:ring-[var(--music-color)]/30 rounded px-1 -ml-1 transition-all outline-none w-full"
                    />
                    <p
                        class="text-[10px] text-[var(--text-dim)] truncate mt-1 opacity-70"
                    >
                        {track.path}
                    </p>
                </div>

                <button
                    onclick={() => removeTrack(track.id)}
                    class="p-3 text-[var(--text-dim)] hover:text-red-400 transition-colors opacity-0 group-hover:opacity-100"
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
        {/each}

        {#if tracks.length === 0}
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
                    Nenhuma música adicionada
                </p>
            </div>
        {/if}
    </section>
</div>
