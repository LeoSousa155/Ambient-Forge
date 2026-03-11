<script lang="ts">
    import TrackController from "./TrackController.svelte";
    import { invoke } from "@tauri-apps/api/core";
    import { onMount, onDestroy } from "svelte";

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
        scenarioName: string;
        tracks: Track[];
        onUpdate: (track: Track) => void;
        musicMaster?: number;
        ambienceMaster?: number;
        sfxMaster?: number;
        globalMaster?: number;
    }

    let { 
        scenarioName, 
        tracks = [], 
        onUpdate,
    }: Props = $props();

    const displayTracks = $derived.by(() => {
        let list = [...tracks];

        const channelRanking = { music: 0, ambience: 1, sfx: 2 };
        list.sort((a, b) => {
            const rankA = channelRanking[a.channel!] ?? 99;
            const rankB = channelRanking[b.channel!] ?? 99;
            if (rankA !== rankB) return rankA - rankB;
            return a.name.localeCompare(b.name);
        });

        return list;
    });

    let globalSpectrum = $state<{music: number[], ambience: number[], sfx: number[]}>({
        music: Array(24).fill(0),
        ambience: Array(24).fill(0),
        sfx: Array(24).fill(0)
    });

    let isSpectrumActive = $derived.by(() => {
        const hasMusic = globalSpectrum.music.some(v => v > 0.005);
        const hasAmbience = globalSpectrum.ambience.some(v => v > 0.005);
        const hasSfx = globalSpectrum.sfx.some(v => v > 0.005);
        return hasMusic || hasAmbience || hasSfx;
    });

    let intervalId: any;
    onMount(() => {
        intervalId = setInterval(async () => {
            try {
                const data: any = await invoke("get_global_spectrum");
                if (data) {
                    globalSpectrum = {
                        music: data.music || Array(24).fill(0),
                        ambience: data.ambience || Array(24).fill(0),
                        sfx: data.sfx || Array(24).fill(0)
                    };
                }
            } catch (err) {
                // Ignore errors
            }
        }, 50);
    });

    onDestroy(() => {
        if (intervalId) clearInterval(intervalId);
    });
</script>

<div class="flex-1 overflow-y-auto custom-scrollbar px-6 sm:px-12 pt-28 sm:pt-32 lg:pt-40 h-full flex flex-col">
    <!-- Centered Header -->
    <div class="text-center mb-16">
        <h2
            class="text-4xl sm:text-5xl font-black text-[var(--text-main)] tracking-widest uppercase mb-6 drop-shadow-2xl"
        >
            {scenarioName}
        </h2>

        <!-- Real-time Multi-channel Visualizer -->
        <div class="flex items-center justify-center gap-1.5 h-16 px-4">
            {#if isSpectrumActive}
                {#each Array(24) as _, i}
                    <div class="w-1.5 h-full bg-[var(--ui-dark)]/30 rounded-full overflow-hidden flex flex-col justify-end relative">
                        <!-- SFX Layer (Top) -->
                        <div 
                            class="w-full transition-all duration-75" 
                            style="height: {Math.min(100, globalSpectrum.sfx[i] * 300)}%; background-color: var(--sfx-color);"
                        ></div>
                        <!-- Ambience Layer (Middle) -->
                        <div 
                            class="w-full transition-all duration-75" 
                            style="height: {Math.min(100, globalSpectrum.ambience[i] * 300)}%; background-color: var(--ambient-color);"
                        ></div>
                        <!-- Music Layer (Bottom) -->
                        <div 
                            class="w-full transition-all duration-75" 
                            style="height: {Math.min(100, globalSpectrum.music[i] * 300)}%; background-color: var(--music-color);"
                        ></div>
                    </div>
                {/each}
            {:else}
                <!-- Generic Fallback Visualizer -->
                {#each Array(24) as _, i}
                    <div
                        class="w-1.5 bg-[var(--text-main)] rounded-full animate-visualizer opacity-20"
                        style="animation-delay: {i * 0.1}s; height: {20 + Math.random() * 40}%"
                    ></div>
                {/each}
            {/if}
        </div>
    </div>

    <div class="flex-1 max-w-5xl mx-auto w-full space-y-4 pb-20">
        {#each displayTracks as track (track.id)}
            <div 
                class="transition-all duration-300"
            >
                <TrackController 
                    {track} 
                    {onUpdate} 
                />
            </div>
        {:else}
            <div
                class="py-40 flex flex-col items-center justify-center border-2 border-dashed border-[var(--ui-light)] rounded-3xl opacity-30"
            >
                <svg
                    class="w-16 h-16 mb-6 text-[var(--text-dim)]"
                    fill="none"
                    stroke="currentColor"
                    viewBox="0 0 24 24"
                    ><path
                        stroke-linecap="round"
                        stroke-linejoin="round"
                        stroke-width="2"
                        d="M9 19V6l12-3v13M9 19c0 1.1-.9 2-2 2s-2-.9-2-2 .9-2 2-2 2 .9 2 2zM21 16c0 1.1-.9 2-2 2s-2-.9-2-2 .9-2 2-2 2 .9 2 2z"
                    ></path></svg
                >
                <p
                    class="text-xs font-black uppercase tracking-[0.3em] text-[var(--text-dim)]"
                >
                    Selecione um cenário para começar
                </p>
            </div>
        {/each}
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
