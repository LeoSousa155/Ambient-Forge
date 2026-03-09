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
  }

  let tracks = $state<Track[]>([]);
  let currentChannel = $state<"music" | "ambience" | "sfx">("music");
  let store = $state<Store | null>(null);

  async function verifyTracks() {
    if (tracks.length === 0) return;
    
    // Use a fresh copy to avoid multiple reactivity triggers during the map
    const potentialUpdates = await Promise.all(
      tracks.map(async (t) => {
        const exists = await invoke<boolean>("check_path_exists", { path: t.path });
        if (exists !== t.exists) {
          return { ...t, exists };
        }
        return t;
      })
    );
    
    // Direct comparison is safe here as weights/ids don't change in this check
    let changed = false;
    for (let i = 0; i < potentialUpdates.length; i++) {
      if (potentialUpdates[i].exists !== tracks[i].exists) {
        changed = true;
        break;
      }
    }

    if (changed) {
      tracks = potentialUpdates;
    }
  }

  onMount(async () => {
    try {
      store = await Store.load("tracks.json", { autoSave: true, defaults: { tracks: [] } });
      const savedTracks = await store.get<Track[]>("tracks");
      console.log("Loaded tracks from store:", savedTracks);
      if (savedTracks) {
        tracks = savedTracks.map(t => ({ ...t, playing: false }));
        await verifyTracks();
      }
    } catch (e) {
      console.error("Failed to load store:", e);
    }

    const interval = setInterval(verifyTracks, 3000); // Check every 3 seconds
    return () => clearInterval(interval);
  });

  $effect(() => {
    if (store && tracks.length >= 0) {
      console.log("Saving tracks to store:", tracks);
      const tracksToSave = tracks.map(t => ({
        id: t.id,
        name: t.name,
        path: t.path,
        playing: false,
        volume: t.volume,
        channel: t.channel
      }));
      store!.set("tracks", tracksToSave).then(() => {
        store!.save(); // Force save to disk
      });
    }
  });

  async function addMusic() {
    const selected = await open({
      multiple: true,
      filters: [
        {
          name: "Audio",
          extensions: ["mp3", "wav", "ogg"],
        },
      ],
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
    }
  }

  async function togglePlay(track: Track) {
    if (track.playing) {
      await invoke("pause_audio", { path: track.path, channel: track.channel });
      track.playing = false;
    } else {
      try {
        await invoke("play_audio", { path: track.path, channel: track.channel });
        track.playing = true;
      } catch (e) {
        console.error("Failed to play audio:", e);
      }
    }
  }

  async function stopTrack(track: Track) {
    await invoke("stop_audio", { path: track.path, channel: track.channel });
    track.playing = false;
  }

  async function updateVolume(track: Track, volume: number) {
    track.volume = volume;
    await invoke("set_volume", {
      path: track.path,
      channel: track.channel,
      volume: track.volume,
    });
  }

  async function removeTrack(id: string) {
    const track = tracks.find(t => t.id === id);
    if (track) {
      await stopTrack(track);
      tracks = tracks.filter((t) => t.id !== id);
    }
  }
</script>

<main class="min-h-screen bg-zinc-950 text-zinc-100 p-8 font-sans selection:bg-indigo-500/30">
  <div class="max-w-4xl mx-auto space-y-12">
    <!-- Header -->
    <header class="flex flex-col md:flex-row md:items-end justify-between gap-6 border-b border-zinc-800 pb-8">
      <div>
        <h1 class="text-5xl font-black tracking-tight bg-gradient-to-br from-white to-zinc-500 bg-clip-text text-transparent">
          Ambient Forge
        </h1>
        <p class="text-zinc-500 mt-2 font-medium">Native RPG Audio Engine</p>
      </div>
      
      <div class="flex items-center gap-3">
        <select 
          bind:value={currentChannel}
          class="bg-zinc-900 border border-zinc-800 rounded-lg px-4 py-2 text-sm font-semibold outline-none focus:ring-2 focus:ring-indigo-500 transition-all cursor-pointer"
        >
          <option value="music">Music</option>
          <option value="ambience">Ambience</option>
          <option value="sfx">SFX</option>
        </select>
        
        <button 
          onclick={addMusic}
          class="bg-indigo-600 hover:bg-indigo-500 active:scale-95 text-white font-bold py-2 px-6 rounded-lg transition-all shadow-lg shadow-indigo-500/20 flex items-center gap-2"
        >
          <svg xmlns="http://www.w3.org/2000/svg" class="w-5 h-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"></path><path d="M12 5v14"></path></svg>
          Add Tracks
        </button>
      </div>
    </header>

    <!-- Track List -->
    <section class="grid gap-4">
      {#if tracks.length === 0}
        <div class="flex flex-col items-center justify-center py-20 border-2 border-dashed border-zinc-900 rounded-2xl bg-zinc-900/20">
          <svg xmlns="http://www.w3.org/2000/svg" class="w-12 h-12 text-zinc-700 mb-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M9 18V5l12-2v13"></path><circle cx="6" cy="18" r="3"></circle><circle cx="18" cy="16" r="3"></circle></svg>
          <p class="text-zinc-600 font-medium">No tracks added yet. Start by adding some music.</p>
        </div>
      {:else}
        {#each tracks as track (track.id)}
          <div 
            class="group relative flex items-center gap-6 bg-zinc-900/40 hover:bg-zinc-900/60 border border-zinc-800/50 p-4 rounded-xl transition-all duration-300 {track.exists === false ? 'opacity-50 grayscale' : ''}"
          >
            <!-- Play/Pause Button -->
            <button 
              onclick={() => togglePlay(track)}
              disabled={track.exists === false}
              class="flex-shrink-0 w-12 h-12 flex items-center justify-center rounded-full bg-indigo-600/10 text-indigo-400 group-hover:bg-indigo-600 group-hover:text-white transition-all transform active:scale-90 disabled:cursor-not-allowed disabled:bg-zinc-800 disabled:text-zinc-600"
            >
              {#if track.playing}
                <svg xmlns="http://www.w3.org/2000/svg" class="w-6 h-6" viewBox="0 0 24 24" fill="currentColor"><rect x="6" y="4" width="4" height="16" rx="1"></rect><rect x="14" y="4" width="4" height="16" rx="1"></rect></svg>
              {:else}
                <svg xmlns="http://www.w3.org/2000/svg" class="w-6 h-6" viewBox="0 0 24 24" fill="currentColor"><path d="M8 5v14l11-7z"></path></svg>
              {/if}
            </button>
 
            <!-- Metadata -->
            <div class="flex-grow min-w-0">
              <div class="flex items-center gap-2">
                <h3 class="font-bold text-zinc-100 truncate group-hover:text-white transition-colors">{track.name}</h3>
                {#if track.exists === false}
                  <span class="flex items-center gap-1 text-[10px] font-bold text-red-400 bg-red-400/10 px-2 py-0.5 rounded-full border border-red-400/20">
                    <svg xmlns="http://www.w3.org/2000/svg" class="w-3 h-3" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"><path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z"></path><path d="M12 9v4"></path><path d="M12 17h.01"></path></svg>
                    FILE NOT FOUND
                  </span>
                {/if}
              </div>
              <div class="flex items-center gap-2 mt-1">
                <span class="text-[10px] uppercase tracking-widest font-black px-1.5 py-0.5 rounded bg-zinc-800 text-zinc-400">
                  {track.channel}
                </span>
                <span class="text-xs text-zinc-600 truncate">{track.path}</span>
              </div>
            </div>
 
            <!-- Volume Control -->
            <div class="flex items-center gap-3 w-32 {track.exists === false ? 'pointer-events-none' : ''}">
              <svg xmlns="http://www.w3.org/2000/svg" class="w-4 h-4 text-zinc-600" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M11 5L6 9H2v6h4l5 4V5z"></path></svg>
              <input 
                type="range" 
                min="0" 
                max="1" 
                step="0.01" 
                bind:value={track.volume}
                oninput={(e) => updateVolume(track, parseFloat(e.currentTarget.value))}
                class="w-full h-1 bg-zinc-800 rounded-lg appearance-none cursor-pointer accent-indigo-500 focus:outline-none transition-all"
              />
            </div>

            <!-- Actions -->
            <div class="flex items-center gap-2">
              <button 
                onclick={() => stopTrack(track)}
                class="p-2 text-zinc-600 hover:text-red-400 transition-colors"
                title="Stop"
              >
                <svg xmlns="http://www.w3.org/2000/svg" class="w-5 h-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="4" width="16" height="16" rx="2"></rect></svg>
              </button>
              <button 
                onclick={() => removeTrack(track.id)}
                class="p-2 text-zinc-600 hover:text-zinc-400 transition-colors"
                title="Remove"
              >
                <svg xmlns="http://www.w3.org/2000/svg" class="w-5 h-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 6h18"></path><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"></path><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"></path></svg>
              </button>
            </div>
          </div>
        {/each}
      {/if}
    </section>

    <!-- Footer Stats -->
    <footer class="pt-12 border-t border-zinc-900 flex justify-between text-[11px] font-bold uppercase tracking-[0.2em] text-zinc-700">
      <div>Current Session: {tracks.length} Tracks Loaded</div>
      <div class="flex gap-4">
        <span>Rust Core: Static</span>
        <span>Svelte 5: Active</span>
        <span>Tailwind v4: Rendered</span>
      </div>
    </footer>
  </div>
</main>

<style>
  /* Base styles for the range input to look consistent */
  input[type="range"]::-webkit-slider-thumb {
    -webkit-appearance: none;
    appearance: none;
    width: 12px;
    height: 12px;
    background: #6366f1;
    border-radius: 50%;
    cursor: pointer;
    box-shadow: 0 0 10px rgba(99, 102, 241, 0.3);
  }

  input[type="range"]::-moz-range-thumb {
    width: 12px;
    height: 12px;
    background: #6366f1;
    border-radius: 50%;
    cursor: pointer;
    border: none;
    box-shadow: 0 0 10px rgba(99, 102, 241, 0.3);
  }
</style>

