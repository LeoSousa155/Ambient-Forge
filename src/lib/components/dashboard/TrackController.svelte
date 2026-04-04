<script lang="ts">
    import { invoke } from "@tauri-apps/api/core";

    interface Track {
        id: string;
        name: string;
        path: string;
        playing: boolean;
        volume: number;
        channel?: "music" | "ambience" | "sfx";
        loop?: boolean;
        fade?: number;
        delay?: number;
    }

    interface Props {
        track: Track;
        onUpdate: (track: Track) => void;
    }

    let { track, onUpdate }: Props = $props();

    let position = $state(0);
    let duration = $state(0);
    let isDragging = $state(false);
    let lastSeekTime = $state(0);
    let fileMissing = $state(false);

    $effect(() => {
        const check = async () => {
            if (track.path) {
                fileMissing = !(await invoke("check_path_exists", {
                    path: track.path,
                }));
            }
        };
        check();
    });

    async function syncStatus() {
        if (!track.path) return;
        try {
            const status: any = await invoke("get_track_status", {
                path: track.path,
                channel: track.channel,
            });

            if (status) {
                position = status.position_ms;
                duration = status.duration_ms;
                if (!status.is_playing && track.playing) {
                    track.playing = false;
                    onUpdate(track);
                }
            }
        } catch (e) {
            // ...
        }
    }

    $effect(() => {
        const interval = setInterval(
            async () => {
                if (!track.path || isDragging || Date.now() - lastSeekTime < 1000) return;
                await syncStatus();
            },
            track.playing ? 100 : 800,
        );
        return () => clearInterval(interval);
    });

    async function togglePlay() {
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
        onUpdate(track);
    }

    function handleInput(e: any) {
        const newPos = parseInt(e.target.value);
        position = newPos;
        isDragging = true;
        lastSeekTime = Date.now();
    }

    async function handleSeek(e: any) {
        if (!duration) return;
        const newPos = parseInt(e.currentTarget.value);
        console.log("[TrackController] JS INPUT CHANGE to:", newPos);
        performSeek(newPos);
    }

    async function handleBarClick(e: MouseEvent) {
        const bar = e.currentTarget as HTMLDivElement;
        const rect = bar.getBoundingClientRect();
        const offsetX = e.clientX - rect.left;
        const percent = Math.max(0, Math.min(1, offsetX / rect.width));
        
        // Use a default duration of 1 min if we don't know it, just to allow SOME seeking 
        // effectively treating it as a percentage of a mysterious length.
        const effectiveDuration = duration || 60000; 
        const newPos = Math.floor(percent * effectiveDuration);
        
        console.log("[TrackController] JS BAR CLICK to:", newPos, `(${Math.round(percent*100)}%)`);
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
            console.error("[Dashboard] SEEK FAILED:", err);
        } finally {
            lastSeekTime = Date.now();
            isDragging = false;
        }
    }

    function formatTime(ms: number) {
        const totalSeconds = Math.floor(ms / 1000);
        const minutes = Math.floor(totalSeconds / 60);
        const seconds = totalSeconds % 60;
        return `${minutes}:${seconds.toString().padStart(2, "0")}`;
    }

    const channelColorVar = $derived(
        track.channel === "music"
            ? "var(--music-color)"
            : track.channel === "ambience"
              ? "var(--ambient-color)"
              : "var(--sfx-color)",
    );

    const progressPercent = $derived(
        duration > 0 ? (position / duration) * 100 : 0,
    );

</script>

<div
    class="flex flex-col gap-5 p-5 bg-[var(--ui-mid)] border border-[var(--ui-light)] hover:border-[var(--text-dim)]/20 rounded-3xl group transition-all duration-300 {fileMissing ? 'opacity-40 grayscale-sm' : ''}"
>
    <!-- Top Row: Play button, Info, Visualizer -->
    <div class="flex items-center gap-4 sm:gap-6 flex-wrap">
        <!-- Play/Pause Button -->
        <button
            onclick={togglePlay}
            class="w-12 h-12 shrink-0 flex items-center justify-center rounded-2xl active:scale-95 shadow-xl transition-colors !scale-100"
            disabled={fileMissing}
            style="background-color: {fileMissing ? 'var(--ui-light)' : (track.playing ? 'var(--text-main)' : channelColorVar)}; color: var(--ui-dark); cursor: {fileMissing ? 'not-allowed' : 'pointer'};"
        >
            {#if track.playing}
                <svg fill="currentColor" class="!w-6 !h-6 !transition-none" viewBox="0 0 24 24"
                    ><path d="M6 19h4V5H6v14zm8-14v14h4V5h-4z"></path></svg
                >
            {:else}
                <svg
                    fill="currentColor"
                    class="!w-6 !h-6 !transition-none translate-x-0.5"
                    viewBox="0 0 24 24"><path d="M8 5v14l11-7z"></path></svg
                >
            {/if}
        </button>

        <!-- Track Info -->
        <div class="flex-1 min-w-[140px]">
            <h3
                class="font-bold text-base text-[var(--text-main)] truncate group-hover:opacity-80 transition-all"
                title={track.name}
            >
                {track.name}
            </h3>
            {#if fileMissing}
                <div class="flex items-center gap-1.5 mt-0.5">
                    <svg class="w-3.5 h-3.5 text-red-500" fill="currentColor" viewBox="0 0 24 24">
                        <path d="M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm1 15h-2v-2h2v2zm0-4h-2V7h2v6z"></path>
                    </svg>
                    <span class="text-[9px] text-red-400 font-bold uppercase tracking-wider">
                        Arquivo ausente
                    </span>
                </div>
            {:else}
                <p
                    class="text-[12px] font-black uppercase tracking-[0.2em] mt-1"
                    style="color: {channelColorVar}"
                >
                    {track.channel}
                </p>
            {/if}
        </div>

        <!-- Reverted Amplitude Visualizer -->
        <div class="hidden xs:flex w-6 h-10 items-end gap-1 shrink-0 opacity-40">
            {#each Array(4) as _, i}
                <div
                    class="w-full bg-[var(--text-main)] rounded-t-full {track.playing
                        ? 'animate-bounce-fast'
                        : 'h-[1px]'}"
                    style="animation-delay: {i * 0.1}s; height: {track.playing
                        ? 20 + Math.random() * 80 + '%'
                        : '1px'};"
                ></div>
            {/each}
        </div>

        <!-- Control Group (Volume + Loop) - Wraps on small containers -->
        <div class="flex items-center gap-2 sm:gap-4 flex-wrap sm:flex-nowrap w-full lg:w-auto">
            <!-- Volume Control -->
            <div
                class="flex flex-1 items-center gap-4 bg-[var(--ui-dark)]/50 px-4 py-2 rounded-2xl border border-[var(--ui-light)]/10 min-w-[160px]"
            >
                <div
                    class="relative h-3 w-full sm:w-28 bg-[var(--ui-dark)] rounded-lg overflow-hidden group/vol"
                    title="Volume: {Math.round(track.volume * 100)}%"
                >
                    <!-- Volume Fill -->
                    <div
                        class="absolute left-0 h-full transition-all duration-300 z-10"
                        style="width: {track.volume * 100}%; background-color: {channelColorVar}; opacity: 0.8;"
                    ></div>
                    
                    <input
                        type="range"
                        min="0"
                        max="1"
                        step="0.01"
                        bind:value={track.volume}
                        oninput={() => {
                            onUpdate(track);
                            invoke("set_volume", {
                                path: track.path,
                                channel: track.channel,
                                volume: track.volume,
                            });
                        }}
                        class="absolute inset-0 w-full h-full opacity-0 cursor-pointer z-30"
                    />
                    
                    <!-- The Slider Cap -->
                    <div
                        class="absolute h-full w-1.5 z-20 transition-all pointer-events-none"
                        style="left: calc({track.volume * 100}% - 3px); background-color: var(--text-main); box-shadow: 0 0 10px var(--text-main);"
                    ></div>
                </div>
                <span
                    class="text-[12px] font-mono font-black text-[var(--text-dim)] w-10 text-right shrink-0"
                >
                    {Math.round(track.volume * 100)}%
                </span>
            </div>

            <!-- Loop Control -->
            <button
                onclick={() => {
                    track.loop = !track.loop;
                    onUpdate(track);
                    invoke("set_loop", {
                        path: track.path,
                        channel: track.channel,
                        enabled: track.loop,
                    });
                }}
                class="w-12 h-12 shrink-0 flex items-center justify-center rounded-2xl border-2 border-[var(--ui-light)] transition-colors !scale-100 {track.loop
                    ? 'bg-[var(--text-main)] text-[var(--ui-dark)] border-[var(--text-main)] shadow-[0_0_15px_var(--text-main)]/30'
                    : 'bg-[var(--ui-dark)] text-[var(--text-dim)] hover:text-[var(--text-main)] hover:border-[var(--text-dim)]'}"
                title="Repetição Automática"
            >
                <svg
                    class="!w-6 !h-6 !transition-none"
                    fill="none"
                    stroke="currentColor"
                    viewBox="0 0 24 24"
                >
                    <path
                        stroke-linecap="round"
                        stroke-linejoin="round"
                        stroke-width="2.5"
                        d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15"
                    ></path>
                </svg>
            </button>
        </div>
    </div>

    <!-- Progress Slider -->
    <div class="flex items-center gap-4 px-2">
        <span class="text-[12px] font-mono font-bold text-[var(--text-dim)] min-w-[40px]"
            >{formatTime(position)}</span
        >
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div
            class="flex-1 relative h-3 bg-[var(--ui-dark)] rounded-full group/seek cursor-pointer flex items-center {fileMissing ? 'opacity-30' : ''}"
            onclick={handleBarClick}
        >
            <div class="absolute inset-x-0 h-1 bg-[var(--ui-light)]/10 rounded-full"></div>
            <div
                class="absolute left-0 h-1 rounded-full"
                style="width: {progressPercent}%; background-color: {fileMissing ? 'var(--text-dim)' : (track.playing
                    ? 'var(--text-main)'
                    : 'var(--text-dim)')}; opacity: 0.8;"
            ></div>
            <input
                type="range"
                min="0"
                max={duration || 100}
                value={position}
                class="absolute inset-0 w-full h-full opacity-0 {fileMissing ? 'cursor-not-allowed' : 'cursor-pointer'} z-10"
                oninput={handleInput}
                onchange={handleSeek}
                disabled={fileMissing}
            />
        </div>
        <span class="text-[12px] font-mono font-bold text-[var(--text-dim)] min-w-[40px] text-right"
            >{formatTime(duration)}</span
        >
    </div>
</div>

<style>
    @keyframes bounce-fast {
        0%,
        100% {
            height: 20%;
        }
        50% {
            height: 100%;
        }
    }
    .animate-bounce-fast {
        animation: bounce-fast 0.6s ease-in-out infinite;
    }
</style>
