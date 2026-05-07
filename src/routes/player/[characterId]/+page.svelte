<script lang="ts">
    import { onMount, onDestroy } from "svelte";
    import { page } from "$app/state";
    import { t, type Language } from "$lib/i18n.svelte";
    import { settingsStore } from "$lib/stores/settingsStore.svelte";

    interface Track {
        id: string;
        name: string;
    }

    interface Character {
        id: string;
        name: string;
        sfx: Track[];
    }

    const characterId = page.params.characterId;
    let character = $state<Character | null>(null);
    let isConnected = $state(false);
    let connectionError = $state<string | null>(null);
    let socket: WebSocket | null = null;
    let localEmitters = new Set<string>();
    
    // SFX Engine (Low Latency)
    let sfxContext: AudioContext | null = null;
    let masterGain: GainNode | null = null;
    let sfxBuffers = new Map<string, AudioBuffer>();

    // Broadcast Engine (Multi-track Streaming)
    let activeBroadcasts = new Map<string, HTMLAudioElement>();
    let acceptBroadcast = $state(true);
    let audioUnlocked = $state(false);
    let framesReceived = $state(0);
    let masterBroadcastActive = $state(false); // true when Master is sending PCM, regardless of local mute
    let masterBroadcastTimer: ReturnType<typeof setTimeout> | null = null;

    async function loadCharacterData() {
        try {
            const res = await fetch(`/api/player/${characterId}`);
            if (res.ok) {
                const data = await res.json();
                character = data.character;
                // Update language in settingsStore (local only, since Tauri Store won't exist in browser)
                if (data.language) {
                    settingsStore.setLanguage(data.language as Language);
                }
            }
        } catch (e) {
            console.error("Failed to fetch character data:", e);
        }
    }

    async function getSfxBuffer(sfxId: string) {
        if (sfxBuffers.has(sfxId)) return sfxBuffers.get(sfxId);
        
        try {
            const res = await fetch(`/api/audio/${sfxId}`);
            const arrayBuffer = await res.arrayBuffer();
            if (sfxContext) {
                const buffer = await sfxContext.decodeAudioData(arrayBuffer);
                sfxBuffers.set(sfxId, buffer);
                return buffer;
            }
        } catch (e) {
            console.error("Error loading sfx:", e);
        }
        return null;
    }

    async function playSfx(sfxId: string) {
        if (!sfxContext) sfxContext = new AudioContext();
        if (sfxContext.state === "suspended") await sfxContext.resume();

        const buffer = await getSfxBuffer(sfxId);
        if (buffer && sfxContext && masterGain) {
            const source = sfxContext.createBufferSource();
            source.buffer = buffer;
            source.connect(masterGain);
            source.start();
        }
    }

    let nextStartTimes = new Map<number, number>();

    function ensureAudioContext() {
        if (!sfxContext) {
            sfxContext = new AudioContext({ sampleRate: 44100 });
            masterGain = sfxContext.createGain();
            masterGain.connect(sfxContext.destination);
        }
        if (sfxContext.state === 'suspended') {
            sfxContext.resume().catch(console.warn);
        }
        audioUnlocked = sfxContext.state === 'running';
    }
    
    function playStreamBuffer(trackId: number, samples: Float32Array) {
        ensureAudioContext();
        if (!sfxContext || sfxContext.state === 'suspended') return;

        if (samples.length === 0) return;

        // Assumimos Stereo Interleaved (L, R, L, R...)
        const frameCount = samples.length / 2;
        const buffer = sfxContext.createBuffer(2, frameCount, 44100);
        const left = buffer.getChannelData(0);
        const right = buffer.getChannelData(1);

        for (let i = 0; i < frameCount; i++) {
            left[i] = samples[i * 2];
            right[i] = samples[i * 2 + 1];
        }

        const source = sfxContext.createBufferSource();
        source.buffer = buffer;
        source.connect(masterGain!);

        const now = sfxContext.currentTime;
        let nextStart = nextStartTimes.get(trackId) || 0;
        if (nextStart < now) {
            nextStart = now + 0.02; // 20ms lowest latency buffer for syncing
        }
        
        source.start(nextStart);
        nextStartTimes.set(trackId, nextStart + buffer.duration);
    }

    async function handleBinaryAudio(data: ArrayBuffer) {
        if (data.byteLength < 4) return;

        // Always track Master broadcast state, even if player has muted reception
        masterBroadcastActive = true;
        if (masterBroadcastTimer) clearTimeout(masterBroadcastTimer);
        masterBroadcastTimer = setTimeout(() => {
            masterBroadcastActive = false;
        }, 2500); // If no frame in 2.5s, assume broadcast stopped

        if (!acceptBroadcast) return;
        framesReceived++;

        const metadataView = new DataView(data);
        const trackId = metadataView.getUint32(0, true); // Little endian
        
        const int16Samples = new Int16Array(data, 4);
        const float32Samples = new Float32Array(int16Samples.length);
        for (let i = 0; i < int16Samples.length; i++) {
            float32Samples[i] = int16Samples[i] / 32768;
        }
        playStreamBuffer(trackId, float32Samples);
    }

    function handleBroadcast(msg: any) {
        // Agora o som de Música e Ambiência vem via Binary Stream
        // Mantemos este handler apenas para retrocompatibilidade ou ações específicas se necessário
        const { action } = msg;
        if (action === "play") {
            console.log("[PLAYER] Master started playing something. Stream should pick it up.");
        }
    }

    const sessionId = Math.random().toString(36).substring(7);

    function triggerSfx(sfxId: string) {
        playSfx(sfxId);
        localEmitters.add(sfxId);

        if (socket && socket.readyState === WebSocket.OPEN) {
            socket.send(JSON.stringify({
                character_id: characterId,
                sfx_id: sfxId,
                action: "play",
                emitter_id: sessionId
            }));
        }
    }

    onMount(async () => {
        await loadCharacterData();

        const protocol = window.location.protocol === "https:" ? "wss:" : "ws:";
        const wsUrl = `${protocol}//${window.location.host}/ws`;

        socket = new WebSocket(wsUrl);

        socket.onopen = () => {
            isConnected = true;
            connectionError = null;
            if (socket?.readyState === WebSocket.OPEN) {
                socket.send(JSON.stringify({
                    character_id: characterId,
                    sfx_id: "",
                    action: "join",
                    emitter_id: sessionId
                }));
            }
        };

        socket.onclose = () => {
            isConnected = false;
            if (!connectionError) connectionError = t.error_disconnected || "Ligação encerrada pelo Mestre.";
        };

        socket.onerror = (err) => {
            isConnected = false;
            connectionError = t.error_unreachable || "Erro de conexão: O Mestre está inacessível.";
            console.error("WS Error:", err);
        };

        socket.onmessage = async (event) => {
            try {
                if (event.data instanceof Blob) {
                    const buffer = await event.data.arrayBuffer();
                    handleBinaryAudio(buffer);
                    return;
                }

                const msg = JSON.parse(event.data);
                
                if (msg.action === "error") {
                    connectionError = msg.message;
                    isConnected = false;
                    socket?.close();
                    return;
                }

                console.log("[PLAYER_WS] Message Received:", msg.action, "| Master?", msg.emitter_id === "master");
                
                if (msg.emitter_id !== sessionId) {
                    if (msg.emitter_id === "master") {
                        console.log("[PLAYER_WS] Processing MASTER command:", msg.action);
                        handleBroadcast(msg);
                    } else if (msg.action === "play") {
                        playSfx(msg.sfx_id);
                    }
                }
            } catch (e) {
                console.error("WS Message Error:", e);
            }
        };

        // Unlock audio on ANY first interaction (works for both desktop and mobile)
        const unlockAudio = () => {
            ensureAudioContext();
        };
        window.addEventListener('touchstart', unlockAudio, { once: true });
        window.addEventListener('click', unlockAudio, { once: true });
        window.addEventListener('keydown', unlockAudio, { once: true });
    });

    onDestroy(() => {
        if (socket) socket.close();
        if (sfxContext) sfxContext.close();
        if (masterBroadcastTimer) clearTimeout(masterBroadcastTimer);
    });
</script>

<div class="fixed inset-0 bg-[#0a0a0c] text-white p-6 flex flex-col font-sans overflow-hidden">
    <!-- Header -->
    <header class="flex items-center justify-between mb-8">
        <div>
            <h1 class="text-2xl font-black tracking-tighter uppercase">{character?.name || t.loading}</h1>
            <div class="flex items-center gap-2 mt-1">
                <div class="w-2 h-2 rounded-full {isConnected ? 'bg-[#22c55e] shadow-[0_0_8px_#22c55e]' : (connectionError ? 'bg-orange-500' : 'bg-red-500 animate-pulse')}"></div>
                <span class="text-[9px] font-black uppercase tracking-widest opacity-50">
                    {connectionError || (isConnected ? t.online_master : t.connecting)}
                </span>
            </div>
        </div>
        
        <!-- Broadcast Control -->
        <div class="flex items-center gap-2">
            <!-- Master broadcast status pill -->
            <div class="flex items-center gap-1.5 px-3 py-1.5 rounded-xl border {masterBroadcastActive ? 'bg-green-500/10 border-green-500/20 text-green-400' : 'bg-white/[0.02] border-white/5 text-white/20'}  transition-all">
                <div class="w-1.5 h-1.5 rounded-full {masterBroadcastActive ? 'bg-green-400 animate-pulse' : 'bg-white/10'}"></div>
                <span class="text-[9px] font-black uppercase tracking-widest">{masterBroadcastActive ? 'Mestre ON' : 'Mestre OFF'}</span>
            </div>

            <!-- Player reception toggle -->
            <button 
                onclick={() => {
                    acceptBroadcast = !acceptBroadcast;
                    if (acceptBroadcast) {
                        ensureAudioContext();
                    }
                    if (!acceptBroadcast) {
                        activeBroadcasts.forEach(a => a.pause());
                        nextStartTimes.clear(); // Reset latency buildup
                    }
                }}
                class="flex items-center gap-2 px-4 py-2 rounded-2xl border {acceptBroadcast ? 'bg-[#ffcc00]/10 border-[#ffcc00]/20 text-[#ffcc00]' : 'bg-white/5 border-white/10 text-white/40'} transition-all"
            >
                <div class="w-1.5 h-1.5 rounded-full {acceptBroadcast ? 'bg-[#ffcc00] animate-pulse' : 'bg-white/20'}"></div>
                <span class="text-[10px] font-black uppercase tracking-widest">{t.broadcast}</span>
            </button>
        </div>
    </header>

    <!-- Broadcast Waiting Banner -->
    {#if isConnected && acceptBroadcast && framesReceived === 0}
        <div class="mb-4 px-4 py-3 rounded-2xl bg-white/[0.03] border border-white/10 flex items-center gap-3">
            <div class="w-5 h-5 shrink-0 flex items-center justify-center">
                <svg class="w-4 h-4 text-white/30 animate-pulse" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 19V6l12-7v13M9 19c0 1.105-1.343 2-3 2s-3-.895-3-2 1.343-2 3-2 3 .895 3 2zm12-7c0 1.105-1.343 2-3 2s-3-.895-3-2 1.343-2 3-2 3 .895 3 2zM9 10l12-7"></path></svg>
            </div>
            <div>
                <p class="text-[9px] font-black uppercase tracking-widest text-white/30">A aguardar Mestre</p>
                <p class="text-[8px] text-white/20 mt-0.5">O Mestre ainda não iniciou o Broadcast</p>
            </div>
        </div>
    {/if}

    <!-- SFX Grid -->
    <div class="flex-1 overflow-y-auto space-y-4 pb-10 custom-scrollbar pr-1">
        <p class="text-[10px] font-black uppercase tracking-[0.3em] opacity-30 sticky top-0 bg-[#0a0a0c]/80 backdrop-blur pb-2 z-10">{t.sfx}</p>
        
        <div class="grid grid-cols-1 gap-4">
            {#if character}
                {#each character.sfx as sfx}
                    <button 
                       onclick={() => triggerSfx(sfx.id)}
                       class="relative group aspect-[16/6] bg-white/[0.03] border border-white/5 rounded-3xl overflow-hidden active:scale-95 transition-all text-left p-6 flex items-center justify-between"
                    >
                        <div class="relative z-10 flex items-center gap-4">
                            <div class="w-10 h-10 rounded-2xl bg-white/5 border border-white/10 flex items-center justify-center text-white/40 group-active:text-[#ffcc00] transition-colors">
                                <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15.536 8.464a5 5 0 010 7.072m2.828-9.9a9 9 0 010 12.728M5.586 15H4a1 1 0 01-1-1v-4a1 1 0 011-1h1.586l4.707-4.707C10.923 3.663 12 4.109 12 5v14c0 .891-1.077 1.337-1.707.707L5.586 15z"></path></svg>
                            </div>
                            <span class="text-lg font-black uppercase tracking-tighter">{sfx.name}</span>
                        </div>
                        <div class="w-8 h-8 rounded-full border-2 border-white/10 flex items-center justify-center text-white/20 group-active:border-[#ffcc00] group-active:text-[#ffcc00] transition-all">
                            <svg class="w-4 h-4" fill="currentColor" viewBox="0 0 24 24"><path d="M8 5v14l11-7z"/></svg>
                        </div>
                        <div class="absolute inset-0 bg-gradient-to-br from-[#ffcc00]/5 to-transparent opacity-0 group-active:opacity-100 transition-opacity pointer-events-none"></div>
                    </button>
                {/each}
            {/if}

            {#if !character || character.sfx.length === 0}
                <div class="py-20 flex flex-col items-center justify-center text-center opacity-20 border-2 border-dashed border-white/10 rounded-[2.5rem]">
                    <svg class="w-12 h-12 mb-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="1.5" d="M13 16h-1v-4h-1m1-4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z"></path></svg>
                    <span class="text-[10px] font-black uppercase tracking-widest leading-relaxed">
                        {character ? t.no_sfx : t.connecting}
                    </span>
                </div>
            {/if}
        </div>
    </div>

    <!-- Live Session Status -->
    <footer class="pt-6 border-t border-white/5 flex items-center justify-between">
        <div class="flex flex-col">
            <span class="text-[8px] font-black uppercase tracking-[0.3em] opacity-30 mb-1">{t.active_session}</span>
            <div class="flex items-center gap-2">
                <div class="w-1.5 h-1.5 rounded-full {framesReceived > 0 ? 'bg-[#22c55e] shadow-[0_0_5px_#22c55e] animate-pulse' : 'bg-[#ffcc00] shadow-[0_0_5px_#ffcc00]'}"></div>
                <span class="text-[9px] font-black uppercase tracking-widest {framesReceived > 0 ? 'text-[#22c55e]' : 'text-[#ffcc00]'}">
                    {framesReceived > 0 ? 'A receber áudio' : t.realtime_roleplay}
                </span>
            </div>
        </div>
        <img src="/icon.svg" alt="" class="w-6 h-6 opacity-20 grayscale" />
    </footer>
</div>

<style>
    :global(body) {
        background: #0a0a0c;
        overflow: hidden;
        margin: 0;
        touch-action: manipulation;
        user-select: none;
        -webkit-tap-highlight-color: transparent;
    }
    .custom-scrollbar::-webkit-scrollbar {
        width: 0;
    }
</style>
