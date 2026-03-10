<script lang="ts">
    import { invoke } from "@tauri-apps/api/core";

    interface Track {
        id: string;
        name: string;
        path: string;
        playing: boolean;
        volume: number;
        channel: "music" | "ambience" | "sfx";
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

    $effect(() => {
        const interval = setInterval(
            async () => {
                if (
                    !track.path ||
                    isDragging ||
                    Date.now() - lastSeekTime < 2000
                )
                    return;
                try {
                    const status: any = await invoke("get_track_status", {
                        path: track.path,
                        channel: track.channel,
                    });

                    if (status) {
                        position = status.position_ms;
                        duration = status.duration_ms;
                        if (!status.is_playing && track.playing) {
                            // Track potentially ended
                            if (track.loop) {
                                // Manual restart for loop
                                await invoke("seek_audio", {
                                    path: track.path,
                                    channel: track.channel,
                                    position_ms: 0,
                                });
                                await invoke("play_audio", {
                                    path: track.path,
                                    channel: track.channel,
                                });
                            } else {
                                // If it's truly stopped and not looping
                                track.playing = false;
                                onUpdate(track);
                            }
                        }
                    }
                } catch (e) {
                    // ...
                }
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
        isDragging = true; // Block backend updates while dragging
        lastSeekTime = Date.now();
    }

    async function handleSeek(e: any) {
        const newPos = parseInt(e.currentTarget.value);
        console.warn(
            `[Dashboard] SEEK START: path=${track.path} pos=${newPos}ms`,
        );
        position = newPos;
        isDragging = false;
        lastSeekTime = Date.now();

        try {
            const result = await invoke("seek_audio", {
                path: track.path,
                channel: track.channel,
                position_ms: newPos,
            });
            console.warn(`[Dashboard] SEEK SUCCESS: result=${result}`);

            if (!track.playing) {
                console.log("[Dashboard] Auto-playing after seek");
                await togglePlay();
            }
        } catch (err) {
            console.error("[Dashboard] SEEK FAILED:", err);
        } finally {
            lastSeekTime = Date.now();
            isDragging = false;
        }
    }

    function onDragEnd() {
        // Drag end is handled by the timeout in handleSeek (onchange)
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
    class="flex flex-col gap-4 p-5 bg-[var(--ui-mid)] border border-[var(--ui-light)] hover:border-[var(--text-dim)]/20 rounded-3xl group transition-all duration-300"
>
    <div class="flex items-center gap-6">
        <!-- Play/Pause Button -->
        <button
            onclick={togglePlay}
            class="w-12 h-12 shrink-0 flex items-center justify-center rounded-2xl transition-all transform active:scale-95 shadow-xl"
            style="background-color: {track.playing
                ? '#ffffff'
                : channelColorVar}; color: #14140f;"
        >
            {#if track.playing}
                <svg fill="currentColor" class="w-6 h-6" viewBox="0 0 24 24"
                    ><path d="M6 19h4V5H6v14zm8-14v14h4V5h-4z"></path></svg
                >
            {:else}
                <svg
                    fill="currentColor"
                    class="w-6 h-6 translate-x-0.5"
                    viewBox="0 0 24 24"><path d="M8 5v14l11-7z"></path></svg
                >
            {/if}
        </button>

        <!-- Track Info -->
        <div class="w-56 shrink-0 min-w-0">
            <h3
                class="font-bold text-base text-zinc-100 truncate group-hover:text-white transition-colors"
            >
                {track.name}
            </h3>
            <p
                class="text-[10px] font-black uppercase tracking-widest mt-0.5"
                style="color: {channelColorVar}"
            >
                {track.channel}
            </p>
        </div>

        <!-- Feedback Amplitude Visualizer -->
        <div class="w-6 h-10 flex items-end gap-1 shrink-0 opacity-40">
            {#each Array(4) as _, i}
                <div
                    class="w-full bg-white rounded-t-full {track.playing
                        ? 'animate-bounce-fast'
                        : 'h-[1px]'}"
                    style="animation-delay: {i * 0.1}s; height: {track.playing
                        ? 20 + Math.random() * 80 + '%'
                        : '1px'};"
                ></div>
            {/each}
        </div>

        <!-- Volume Control -->
        <div
            class="flex items-center gap-4 bg-[var(--ui-dark)]/50 px-5 py-2 rounded-2xl border border-[var(--ui-light)]/10"
        >
            <div
                class="relative h-4 w-32 bg-[var(--ui-dark)] rounded-lg overflow-hidden group/vol"
            >
                <div
                    class="absolute left-0 h-full transition-all duration-75"
                    style="width: {track.volume *
                        100}%; background-color: {channelColorVar}44;"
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
                    class="absolute inset-0 w-full h-full opacity-0 cursor-pointer z-20"
                />
                <div
                    class="absolute h-full w-1.5 z-10 transition-all pointer-events-none"
                    style="left: calc({track.volume *
                        100}% - 3px); background-color: {channelColorVar}; box-shadow: 0 0 10px {channelColorVar};"
                ></div>
            </div>
            <span
                class="text-[10px] font-mono font-black text-[var(--text-dim)] w-8 text-right"
            >
                {Math.round(track.volume * 100)}%
            </span>
        </div>

        <!-- Vertical Divider -->
        <div class="w-px h-10 bg-[var(--ui-light)] opacity-30"></div>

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
            class="w-12 h-12 shrink-0 flex items-center justify-center rounded-2xl border-2 border-[var(--ui-light)] transition-all {track.loop
                ? 'bg-white text-[#14140f] border-white'
                : 'bg-[var(--ui-dark)] text-[var(--text-dim)] hover:text-white hover:border-[var(--text-dim)]'}"
            title="Repetição Automática"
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
                    stroke-width="2.5"
                    d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15"
                ></path>
            </svg>
        </button>
    </div>

    <!-- Progress Slider -->
    <div class="flex items-center gap-4 px-2">
        <span class="text-[9px] font-mono text-[var(--text-dim)] min-w-[30px]"
            >{formatTime(position)}</span
        >
        <div
            class="flex-1 relative h-1 bg-[var(--ui-dark)] rounded-full group/seek"
        >
            <div
                class="absolute left-0 h-full rounded-full {isDragging
                    ? ''
                    : 'transition-all duration-[400ms] linear'}"
                style="width: {progressPercent}%; background-color: {track.playing
                    ? '#ffffff'
                    : 'var(--text-dim)'}; opacity: 0.8;"
            ></div>
            <input
                type="range"
                min="0"
                max={duration}
                value={position}
                oninput={handleInput}
                onchange={handleSeek}
                class="absolute inset-0 w-full h-full opacity-0 cursor-pointer z-10"
            />
            <!-- Seek Handle on Hover -->
            <div
                class="absolute h-3 w-3 bg-white rounded-full -top-1 opacity-0 group-hover/seek:opacity-100 transition-opacity shadow-lg pointer-events-none"
                style="left: calc({progressPercent}% - 6px)"
            ></div>
        </div>
        <span class="text-[9px] font-mono text-[var(--text-dim)] min-w-[30px]"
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
