<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { Store } from "@tauri-apps/plugin-store";
  import ScenarioSelector from "$lib/components/dashboard/ScenarioSelector.svelte";
  import LayerMixer from "$lib/components/dashboard/LayerMixer.svelte";
  import ChannelVolumeStrip from "$lib/components/ChannelVolumeStrip.svelte";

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

  interface Scenario {
    id: string;
    name: string;
    musicIds: string[];
    ambientIds: string[];
    sfxIds: string[];
  }

  let tracks = $state<Track[]>([]);
  let scenarios = $state<Scenario[]>([]);

  let musicMaster = $state(0.8);
  let ambienceMaster = $state(0.6);
  let sfxMaster = $state(0.5);
  let globalMaster = $state(1.0);
  let selectedScenarioId = $state<string | null>(null);

  let store = $state<Store | null>(null);
  let scenariosStore = $state<Store | null>(null);
  let sessionStore = $state<Store | null>(null);

  onMount(async () => {
    try {
      store = await Store.load("tracks.json", {
        autoSave: true,
        defaults: { tracks: [] },
      });
      const savedTracks = await store.get<Track[]>("tracks");
      if (savedTracks)
        tracks = savedTracks.map((t) => ({ ...t, playing: false }));

      scenariosStore = await Store.load("scenarios.json", {
        autoSave: true,
        defaults: { scenarios: [] },
      });
      const savedScenarios = await scenariosStore.get<Scenario[]>("scenarios");
      if (savedScenarios) scenarios = savedScenarios;

      sessionStore = await Store.load("session.json", {
        autoSave: true,
        defaults: { selectedScenarioId: null },
      });
      const lastScenarioId = await sessionStore.get<string | null>(
        "selectedScenarioId",
      );
      if (lastScenarioId) {
        selectedScenarioId = lastScenarioId;
        const scenario = scenarios.find((s) => s.id === lastScenarioId);
        if (scenario) {
          handleScenarioSelect(lastScenarioId);
        }
      }

      // Initial sync of track play states from backend (useful after page return)
      await syncTrackStatuses();

      // Sync initial Master volume to backend
      await invoke("set_master_volume", { volume: globalMaster });
    } catch (e) {
      console.error("Failed to load stores:", e);
    }
  });

  async function syncTrackStatuses() {
    if (tracks.length === 0) return;
    const updated = [...tracks];
    let changed = false;

    for (let i = 0; i < updated.length; i++) {
      const track = updated[i];
      // Only check tracks that have a channel (active in some scenario)
      if (!track.channel) continue;

      try {
        const status = await invoke<any>("get_track_status", {
          path: track.path,
          channel: track.channel,
        });
        if (status && status.is_playing !== track.playing) {
          updated[i] = { ...track, playing: status.is_playing };
          changed = true;
        }
      } catch (e) {
        // Ignored
      }
    }

    if (changed) {
      tracks = updated;
    }
  }

  // Periodic sync of global state
  $effect(() => {
    const interval = setInterval(syncTrackStatuses, 1500);
    return () => clearInterval(interval);
  });

  function updateTrack(updatedTrack: Track) {
    tracks = tracks.map((t) => (t.id === updatedTrack.id ? updatedTrack : t));
  }

  function handleScenarioSelect(id: string) {
    if (selectedScenarioId === id) return;

    selectedScenarioId = id;
    sessionStore?.set("selectedScenarioId", id);

    const scenario = scenarios.find((s) => s.id === id);
    if (!scenario) return;

    tracks = tracks.map((t) => {
      let channel = t.channel;
      if ((scenario.musicIds || []).includes(t.id)) channel = "music";
      else if ((scenario.ambientIds || []).includes(t.id)) channel = "ambience";
      else if ((scenario.sfxIds || []).includes(t.id)) channel = "sfx";

      return { ...t, channel };
    });

    // Warm up the audio engine with scenario tracks to enable immediate seeking
    const activeOnes = tracks.filter((t) => t.channel);
    for (const t of activeOnes) {
      if (t.path && t.channel) {
        invoke("load_audio", { path: t.path, channel: t.channel }).catch(
          () => {},
        );
      }
    }
  }

  // Active tracks based on selected scenario IDs
  const activeTracks = $derived.by(() => {
    const scenario = scenarios.find((s) => s.id === selectedScenarioId);
    if (!scenario) return [];

    const allIds = [
      ...(scenario.musicIds || []),
      ...(scenario.ambientIds || []),
      ...(scenario.sfxIds || []),
    ];
    return tracks.filter((t) => allIds.includes(t.id));
  });

  const selectedScenarioName = $derived(
    scenarios.find((s) => s.id === selectedScenarioId)?.name || "",
  );

  // Sync volumes to backend
  $effect(() => {
    invoke("set_master_volume", { volume: globalMaster });
  });

  $effect(() => {
    // Clamp channel master by global master as requested by user
    const effectiveMusic = Math.min(musicMaster, globalMaster);
    invoke("set_channel_volume", { channel: "music", volume: effectiveMusic });
  });

  $effect(() => {
    const effectiveAmbience = Math.min(ambienceMaster, globalMaster);
    invoke("set_channel_volume", {
      channel: "ambience",
      volume: effectiveAmbience,
    });
  });

  $effect(() => {
    const effectiveSfx = Math.min(sfxMaster, globalMaster);
    invoke("set_channel_volume", { channel: "sfx", volume: effectiveSfx });
  });
</script>

<svelte:head>
  <title>Dashboard | Ambient Forge</title>
</svelte:head>

<div class="flex h-full bg-[var(--ui-dark)] overflow-hidden">
  <!-- Scenario Selector (Left) -->
  <ScenarioSelector
    {scenarios}
    activeId={selectedScenarioId}
    onSelect={handleScenarioSelect}
  />

  <!-- Layer Mixer (Center) -->
  <div class="flex-1 flex flex-col overflow-hidden">
    {#if selectedScenarioId}
      <LayerMixer
        scenarioName={selectedScenarioName}
        tracks={activeTracks}
        onUpdate={updateTrack}
      />
    {:else}
      <div
        class="flex-1 flex flex-col items-center justify-center text-center p-20 opacity-30"
      >
        <div
          class="w-24 h-24 mb-6 border-4 border-dashed border-[var(--text-dim)] rounded-full flex items-center justify-center"
        >
          <svg
            class="w-12 h-12 text-[var(--text-dim)]"
            fill="none"
            stroke="currentColor"
            viewBox="0 0 24 24"
            ><path
              stroke-linecap="round"
              stroke-linejoin="round"
              stroke-width="2"
              d="M14.752 11.168l-3.197-2.132A1 1 0 0010 9.87v4.263a1 1 0 001.555.832l3.197-2.132a1 1 0 000-1.664z"
            ></path><path
              stroke-linecap="round"
              stroke-linejoin="round"
              stroke-width="2"
              d="M21 12a9 9 0 11-18 0 9 9 0 0118 0z"
            ></path></svg
          >
        </div>
        <h2 class="text-xl font-black uppercase tracking-[0.4em] text-white">
          Selecione um Cenário
        </h2>
        <p
          class="mt-4 text-[10px] font-bold uppercase tracking-widest text-[var(--text-dim)]"
        >
          Utilize o menu lateral para carregar a ambiência
        </p>
      </div>
    {/if}
  </div>

  <!-- Channel Volumes (Right) -->
  <div
    class="w-[420px] bg-[var(--ui-mid)] border-l border-[var(--ui-light)] flex flex-col px-12 py-10 shrink-0 relative"
  >
    <div class="mb-10 pl-2">
      <h2 class="text-xs font-black uppercase tracking-[0.4em] text-white">
        Master Mix
      </h2>
      <div
        class="h-1 w-12 bg-white mt-2 rounded-full shadow-[0_0_10px_white]"
      ></div>
    </div>

    <div class="flex-1 grid grid-cols-4 items-stretch pb-24">
      <div class="flex justify-center border-r border-[var(--ui-light)]/20">
        <ChannelVolumeStrip
          label="Music"
          value={musicMaster}
          max={globalMaster}
          color="#fad241"
          onchange={(v: number) => (musicMaster = v)}
        />
      </div>
      <div class="flex justify-center border-r border-[var(--ui-light)]/20">
        <ChannelVolumeStrip
          label="Ambient"
          value={ambienceMaster}
          max={globalMaster}
          color="#55dcf6"
          onchange={(v: number) => (ambienceMaster = v)}
        />
      </div>
      <div class="flex justify-center">
        <ChannelVolumeStrip
          label="SFX"
          value={sfxMaster}
          max={globalMaster}
          color="#5fdc8c"
          onchange={(v: number) => (sfxMaster = v)}
        />
      </div>
      <div
        class="flex justify-center bg-[var(--ui-dark)]/10 rounded-t-3xl border-l border-[var(--ui-light)]/50"
      >
        <ChannelVolumeStrip
          label="Master"
          value={globalMaster}
          color="#ffffff"
          onchange={(v: number) => (globalMaster = v)}
        />
      </div>
    </div>
  </div>
</div>
