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
    channel?: "music" | "ambience" | "sfx";
    exists?: boolean;
    loop?: boolean;
    fade?: number;
    delay?: number;
    tags?: string[];
  }

  interface Scenario {
    id: string;
    name: string;
    musicIds: string[];
    ambientIds: string[];
    sfxIds: string[];
  }

  interface Campaign {
    id: string;
    name: string;
    scenarioIds: string[];
  }

  let tracks = $state<Track[]>([]);
  let scenarios = $state<Scenario[]>([]);
  let campaigns = $state<Campaign[]>([]);

  let musicMaster = $state(0.8);
  let ambienceMaster = $state(0.6);
  let sfxMaster = $state(0.5);
  let globalMaster = $state(1.0);
  let selectedScenarioId = $state<string | null>(null);
  let selectedCampaignId = $state<string>("all");
  let onlineCharacterIds = $state(new Set<string>());

  let store = $state<Store | null>(null);
  let scenariosStore = $state<Store | null>(null);
  let campaignsStore = $state<Store | null>(null);
  let sessionStore = $state<Store | null>(null);

  // Panel states (Overlays)
  let isLeftVisible = $state(false);
  let isRightVisible = $state(false);

  onMount(async () => {
    try {
      const BASE_PATH = "c:\\Users\\Leonardo\\Github Projects\\Ambient-Forge\\static\\";

      store = await Store.load("tracks.json", {
        autoSave: true,
        defaults: { tracks: [] },
      });
      let savedTracks = await store.get<Track[]>("tracks");

      // Initialize Default Tracks if empty
      if (!savedTracks) {
        savedTracks = [];
        await store.set("tracks", savedTracks);
      }

      tracks = savedTracks.map((t) => ({ ...t, playing: false }));

      scenariosStore = await Store.load("scenarios.json", {
        autoSave: true,
        defaults: { scenarios: [] },
      });
      let savedScenarios = await scenariosStore.get<Scenario[]>("scenarios");

      // Initialize Default Scenario if empty
      if (!savedScenarios) {
        savedScenarios = [];
        await scenariosStore.set("scenarios", savedScenarios);
      }

      scenarios = savedScenarios;

      campaignsStore = await Store.load("campaigns.json", {
        autoSave: true,
        defaults: { campaigns: [] },
      });
      let savedCampaigns = await campaignsStore.get<Campaign[]>("campaigns");
      if (savedCampaigns) {
        campaigns = savedCampaigns.map(c => ({
            ...c,
            scenarioIds: c.scenarioIds || []
        }));
      }

      sessionStore = await Store.load("session.json", {
        autoSave: true,
        defaults: { selectedScenarioId: null, selectedCampaignId: "all" },
      });
      const lastScenarioId = await sessionStore.get<string | null>(
        "selectedScenarioId",
      );
      
      if (lastScenarioId) {
        selectedScenarioId = lastScenarioId;
      } else if (scenarios.length > 0) {
        // Auto-select first scenario on first run
        selectedScenarioId = scenarios[0].id;
        sessionStore.set("selectedScenarioId", selectedScenarioId);
      }

      const lastCampaignId = await sessionStore.get<string>("selectedCampaignId");
      if (lastCampaignId) {
        selectedCampaignId = lastCampaignId;
      }

      // Map channels for the initial scenario
      const current = scenarios.find(s => s.id === selectedScenarioId);
      if (current) {
        mapScenarioChannels(current);
      }
      
      // Warm up the audio engine for active tracks
      const activeOnes = tracks.filter((t) => t.channel);
      for (const t of activeOnes) {
        if (t.path && t.channel) {
          invoke("load_audio", { path: t.path, channel: t.channel }).catch(
            () => {},
          );
        }
      }

      // Initial sync of track play states from backend
      await syncTrackStatuses();

      // Listen for player connection status
      const { listen } = await import("@tauri-apps/api/event");
      listen("player-joined", (event) => {
          onlineCharacterIds.add(event.payload as string);
          onlineCharacterIds = new Set(onlineCharacterIds);
      });
      listen("player-left", (event) => {
          onlineCharacterIds.delete(event.payload as string);
          onlineCharacterIds = new Set(onlineCharacterIds);
      });

      // Initial Master volume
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

  function mapScenarioChannels(scenario: Scenario) {
    tracks = tracks.map((t) => {
      let channel: "music" | "ambience" | "sfx" | undefined = undefined;
      if ((scenario.musicIds || []).includes(t.id)) channel = "music";
      else if ((scenario.ambientIds || []).includes(t.id)) channel = "ambience";
      else if ((scenario.sfxIds || []).includes(t.id)) channel = "sfx";

      return { ...t, channel };
    });
  }

  async function handleScenarioSelect(id: string) {
    if (selectedScenarioId === id) return;

    // Stop all currently playing sounds when switching scenario
    for (const track of tracks) {
      if (track.playing && track.channel) {
        try {
          await invoke("stop_audio", {
            path: track.path,
            channel: track.channel,
          });
        } catch (e) {
          // Ignored
        }
      }
    }
    // Deep copy to update UI states
    tracks = tracks.map((t) => ({ ...t, playing: false }));

    selectedScenarioId = id;
    sessionStore?.set("selectedScenarioId", id);

    const scenario = scenarios.find((s) => s.id === id);
    if (!scenario) return;

    mapScenarioChannels(scenario);

    // Warm up the audio engine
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
    // Send raw music master to backend
    invoke("set_channel_volume", { channel: "music", volume: musicMaster });
  });

  $effect(() => {
    invoke("set_channel_volume", {
      channel: "ambience",
      volume: ambienceMaster,
    });
  });

  $effect(() => {
    invoke("set_channel_volume", { channel: "sfx", volume: sfxMaster });
  });
</script>

<svelte:head>
  <title>Dashboard | Ambient Forge</title>
</svelte:head>

<div class="flex h-full bg-[var(--ui-dark)] overflow-hidden relative">
  <!-- Dashboard Control Overlays: Left (Cenários) and Right (Master Mix) -->
  <div class="absolute top-6 left-6 z-50 flex items-center">
    <button 
      onclick={() => (isLeftVisible = !isLeftVisible)}
      class="flex items-center gap-2 md:gap-3 px-4 py-3 md:px-6 md:py-4 bg-[var(--ui-mid)] border-2 {isLeftVisible ? 'border-[var(--music-color)] shadow-[0_0_20px_var(--music-color)]/30' : 'border-[var(--ui-light)] hover:border-[var(--text-main)]/40'} rounded-full text-[var(--text-main)] shadow-2xl active:scale-95 transition-all group overflow-hidden relative"
    >
      {#if isLeftVisible}
        <div class="absolute inset-0 bg-[var(--music-color)]/5 animate-pulse"></div>
      {/if}
      
      <div 
        class="w-7 h-7 md:w-9 md:h-9 flex items-center justify-center rounded-lg md:rounded-xl transition-all {isLeftVisible ? 'bg-[var(--music-color)] text-[var(--ui-dark)] shadow-[0_0_15px_var(--music-color)]/40' : 'bg-[var(--text-main)]/10 text-[var(--text-main)] group-hover:bg-[var(--music-color)] group-hover:text-[var(--ui-dark)]'}"
      >
        <svg class="w-4 h-4 md:w-5 md:h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M4 6h16M4 12h16M4 18h7"></path>
        </svg>
      </div>
      
      <span class="text-[10px] md:text-[12px] font-black uppercase tracking-[0.15em] md:tracking-[0.25em] {isLeftVisible ? 'text-[var(--music-color)]' : 'text-[var(--text-main)]/90 group-hover:text-[var(--text-main)]'} transition-colors">
        {isLeftVisible ? 'Fechar' : 'Cenários'}
      </span>
    </button>
  </div>

  <div class="absolute top-6 right-6 z-50 flex items-center">
    <button 
      onclick={() => (isRightVisible = !isRightVisible)}
      class="flex items-center gap-2 md:gap-3 px-4 py-3 md:px-6 md:py-4 bg-[var(--ui-mid)] border-2 {isRightVisible ? 'border-[var(--ambient-color)] shadow-[0_0_20px_var(--ambient-color)]/30' : 'border-[var(--ui-light)] hover:border-[var(--text-main)]/40'} rounded-full text-[var(--text-main)] shadow-2xl active:scale-95 transition-all group overflow-hidden relative"
    >
      {#if isRightVisible}
        <div class="absolute inset-0 bg-[var(--ambient-color)]/5 animate-pulse"></div>
      {/if}

      <span class="text-[10px] md:text-[12px] font-black uppercase tracking-[0.15em] md:tracking-[0.25em] {isRightVisible ? 'text-[var(--ambient-color)]' : 'text-[var(--text-main)]/90 group-hover:text-[var(--text-main)]'} transition-colors">
        {isRightVisible ? 'Fechar' : 'Master Mix'}
      </span>

      <div 
        class="w-7 h-7 md:w-9 md:h-9 flex items-center justify-center rounded-lg md:rounded-xl transition-all {isRightVisible ? 'bg-[var(--ambient-color)] text-[var(--ui-dark)] shadow-[0_0_15px_var(--ambient-color)]/40' : 'bg-[var(--text-main)]/10 text-[var(--text-main)] group-hover:bg-[var(--ambient-color)] group-hover:text-[var(--ui-dark)]'}"
      >
        <svg class="w-4 h-4 md:w-5 md:h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2.5" d="M12 6V4m0 2a2 2 0 100 4m0-4a2 2 0 110 4m-6 8a2 2 0 100-4m0 4a2 2 0 110-4m0 4v2m0-6V4m6 6v10m6-2a2 2 0 100-4m0 4a2 2 0 110-4m0 4v2m0-6V4"></path>
        </svg>
      </div>
    </button>
  </div>

  <!-- Scenario Selector Overlay (Left) -->
  {#if isLeftVisible}
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div 
      onclick={() => (isLeftVisible = false)}
      class="fixed inset-0 bg-black/60 backdrop-blur-sm z-[120] transition-opacity duration-300"
    ></div>
  {/if}
  <div 
    class="fixed inset-y-0 left-0 z-[130] transform {isLeftVisible ? 'translate-x-0' : '-translate-x-full'} transition-transform duration-300 ease-out w-full sm:w-80 shadow-2xl overflow-hidden"
  >
    <div class="h-full w-full bg-[var(--ui-mid)] flex flex-col border-r border-[var(--ui-light)]">
      <div class="p-6 border-b border-[var(--ui-light)] flex items-center justify-between">
        <span class="text-[10px] font-black uppercase tracking-widest text-[var(--text-main)]">Seletor de Cenários</span>
        <button onclick={() => (isLeftVisible = false)} class="p-2 text-[var(--text-dim)] hover:text-[var(--text-main)]" aria-label="Fechar Seletor">
          <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path d="M6 18L18 6M6 6l12 12" stroke-width="2"></path></svg>
        </button>
      </div>
      <div class="flex-1 overflow-hidden">
        <ScenarioSelector
          scenarios={scenarios}
          campaigns={campaigns}
          activeId={selectedScenarioId}
          selectedCampaignId={selectedCampaignId}
          onlineIds={onlineCharacterIds}
          onCampaignSelect={(id: string) => {
            selectedCampaignId = id;
            sessionStore?.set("selectedCampaignId", id);
          }}
          onSelect={(id) => {
            handleScenarioSelect(id);
            isLeftVisible = false;
          }}
        />
      </div>
    </div>
  </div>

  <!-- Layer Mixer (Full Width Center) -->
  <div class="flex-1 flex flex-col min-w-0 overflow-hidden relative">
    {#if selectedScenarioId}
      <LayerMixer
        {selectedScenarioId}
        scenarioName={selectedScenarioName}
        tracks={activeTracks}
        onUpdate={updateTrack}
        musicMaster={musicMaster}
        ambienceMaster={ambienceMaster}
        sfxMaster={sfxMaster}
        globalMaster={globalMaster}
      />
    {:else}
      <div
        class="flex-1 flex flex-col items-center justify-center text-center p-8 pt-32 sm:p-20 sm:pt-40"
      >
        <div class="relative group mb-8">
          <div class="absolute inset-0 bg-[var(--music-color)]/20 blur-3xl rounded-full scale-150 group-hover:bg-[var(--music-color)]/30 transition-all duration-700"></div>
          <img src="/icon.svg" alt="Ambient Forge" class="w-32 h-32 relative z-10 drop-shadow-[0_0_15px_rgba(255,224,102,0.4)] opacity-60 group-hover:opacity-100 group-hover:scale-110 transition-all duration-700" />
        </div>
        <h2 class="text-xl font-black uppercase tracking-[0.4em] text-[var(--text-main)] opacity-40">
          Selecione um Cenário
        </h2>
        <p
          class="mt-4 text-[10px] font-bold uppercase tracking-widest text-[var(--text-dim)] opacity-40"
        >
          Utilize o menu flutuante para carregar a ambiência
        </p>
      </div>
    {/if}
  </div>

  <!-- Master Mix Overlay (Right) -->
  {#if isRightVisible}
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div 
      onclick={() => (isRightVisible = false)}
      class="fixed inset-0 bg-black/60 backdrop-blur-sm z-[120] transition-opacity duration-300"
    ></div>
  {/if}
  <div
    class="fixed inset-y-0 right-0 z-[130] transform {isRightVisible ? 'translate-x-0' : 'translate-x-full'} transition-transform duration-300 ease-out w-full sm:w-[520px] bg-[var(--ui-mid)] border-l border-[var(--ui-light)] flex flex-col shadow-2xl overflow-hidden"
  >
    {#if isRightVisible}
      <div class="px-8 md:px-12 py-10 flex flex-col h-full">
        <div class="mb-10 flex items-center justify-between">
          <div>
            <h2 class="text-xs font-black uppercase tracking-[0.4em] text-[var(--text-main)]">
              Master Mix
            </h2>
            <div
              class="h-1 w-12 bg-[var(--text-main)] mt-2 rounded-full"
            ></div>
          </div>
          <button 
            onclick={() => (isRightVisible = false)}
            class="p-2 text-[var(--text-dim)] hover:text-[var(--text-main)]"
            aria-label="Fechar Master Mix"
          >
            <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"></path>
            </svg>
          </button>
        </div>

        <div class="flex-1 grid grid-cols-4 items-stretch pb-24 md:pb-0">
          <div class="flex justify-center border-r border-[var(--ui-light)]/20">
            <ChannelVolumeStrip
              label="Music"
              value={musicMaster}
              cap={globalMaster}
              color="var(--music-color)"
              onchange={(v: number) => (musicMaster = v)}
            />
          </div>
          <div class="flex justify-center border-r border-[var(--ui-light)]/20">
            <ChannelVolumeStrip
              label="Ambient"
              value={ambienceMaster}
              cap={globalMaster}
              color="var(--ambient-color)"
              onchange={(v: number) => (ambienceMaster = v)}
            />
          </div>
          <div class="flex justify-center border-r border-[var(--ui-light)]/20">
            <ChannelVolumeStrip
              label="SFX"
              value={sfxMaster}
              cap={globalMaster}
              color="var(--sfx-color)"
              onchange={(v: number) => (sfxMaster = v)}
            />
          </div>
          <div
            class="flex justify-center bg-[var(--ui-dark)]/10 rounded-t-3xl border-l border-[var(--ui-light)]/40"
          >
            <ChannelVolumeStrip
              label="Master"
              value={globalMaster}
              color="var(--text-main)"
              onchange={(v: number) => (globalMaster = v)}
            />
          </div>
        </div>
      </div>
    {/if}
  </div>
</div>
