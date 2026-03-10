<script lang="ts">
    import TrackController from "./TrackController.svelte";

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
        scenarioName: string;
        tracks: Track[];
        onUpdate: (track: Track) => void;
    }

    let { scenarioName, tracks = [], onUpdate }: Props = $props();
</script>

<div class="flex-1 overflow-y-auto custom-scrollbar p-12 h-full flex flex-col">
    <!-- Centered Header -->
    <div class="text-center mb-16">
        <h2
            class="text-5xl font-black text-white tracking-widest uppercase mb-6 drop-shadow-2xl"
        >
            {scenarioName}
        </h2>

        <!-- Audio Visualizer Placeholder -->
        <div class="flex items-center justify-center gap-1.5 h-16 opacity-40">
            {#each Array(24) as _, i}
                <div
                    class="w-1.5 bg-white rounded-full animate-visualizer"
                    style="animation-delay: {i * 0.1}s; height: {20 +
                        Math.random() * 60}%"
                ></div>
            {/each}
        </div>
    </div>

    <div class="flex-1 max-w-5xl mx-auto w-full space-y-4 pb-20">
        {#each tracks as track (track.id)}
            <TrackController {track} {onUpdate} />
        {:else}
            <div
                class="py-40 flex flex-col items-center justify-center border-2 border-dashed border-[#282319] rounded-3xl opacity-30"
            >
                <svg
                    class="w-16 h-16 mb-6 text-[#727985]"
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
                    class="text-xs font-black uppercase tracking-[0.3em] text-[#727985]"
                >
                    Selecione um cenário para começar
                </p>
            </div>
        {/each}
    </div>
</div>

<style>
    @keyframes visualizer {
        0%,
        100% {
            transform: scaleY(0.5);
        }
        50% {
            transform: scaleY(1.5);
        }
    }
    .animate-visualizer {
        animation: visualizer 1.5s ease-in-out infinite;
    }
    .custom-scrollbar::-webkit-scrollbar {
        width: 6px;
    }
    .custom-scrollbar::-webkit-scrollbar-track {
        background: transparent;
    }
    .custom-scrollbar::-webkit-scrollbar-thumb {
        background: #282319;
        border-radius: 10px;
    }
</style>
