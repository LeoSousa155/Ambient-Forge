<script lang="ts">
    import { onMount } from "svelte";
    import { Store } from "@tauri-apps/plugin-store";
    import { invoke } from "@tauri-apps/api/core";
    import { listen } from "@tauri-apps/api/event";
    import ConfirmationModal from "$lib/components/ConfirmationModal.svelte";
    import { t } from "$lib/i18n.svelte";
    import { settingsStore } from "$lib/stores/settingsStore.svelte";

    interface Scenario {
        id: string;
        name: string;
    }

    interface Track {
        id: string;
        name: string;
        path: string;
        tags?: string[];
    }

    interface Character {
        id: string;
        name: string;
        sfxIds: string[];
    }

    interface Campaign {
        id: string;
        name: string;
        description: string;
        scenarioIds: string[];
        characters: Character[];
    }

    let campaigns = $state<Campaign[]>([]);
    let scenarios = $state<Scenario[]>([]);
    let tracks = $state<Track[]>([]);

    let campaignsStore = $state<Store | null>(null);
    let scenariosStore = $state<Store | null>(null);
    let tracksStore = $state<Store | null>(null);

    // View States
    let currentView = $state<"list" | "edit">("list");
    let editingCampaignId = $state<string | null>(null);
    let searchQuery = $state("");
    let activeTab = $state<"scenarios" | "characters">("scenarios");

    // Editor Modals & Search
    let sceneSearchQuery = $state("");
    let sfxSearchQuery = $state("");
    let editingCharacterId = $state<string | null>(null);

    // Delete Modal
    let deleteModalShow = $state(false);
    let deleteCampaignId = $state<string | null>(null);
    let selectedCampaignIds = $state<string[]>([]);
    let isBulkDelete = $state(false);
    let isSelectionMode = $state(false);
    
    // Networking
    let serverIp = $state("");
    let serverPort = $state(0);
    let broadcastMode = $state(false);
    let characterQrs = $state<Record<string, string>>({});
    let showingQrCharId = $state<string | null>(null);
    let onlineCharacterIds = $state<Set<string>>(new Set());

    let deleteCharacterId = $state<string | null>(null);

    const filteredCampaigns = $derived(
        campaigns.filter((c) =>
            c.name.toLowerCase().includes(searchQuery.toLowerCase()),
        ),
    );

    const currentCampaign = $derived(
        campaigns.find((c) => c.id === editingCampaignId),
    );

    const availableScenarios = $derived(
        scenarios.filter((s) => 
            !currentCampaign?.scenarioIds.includes(s.id) &&
            s.name.toLowerCase().includes(sceneSearchQuery.toLowerCase())
        )
    );

    const availableSfx = $derived(
        tracks.filter((t) => 
            (!t.tags || t.tags.length === 0 || t.tags.includes("sfx")) &&
            t.name.toLowerCase().includes(sfxSearchQuery.toLowerCase())
        )
    );

    onMount(async () => {
        try {
            campaignsStore = await Store.load("campaigns.json", {
                autoSave: true,
                defaults: { campaigns: [] },
            });
            let savedCampaigns = await campaignsStore.get<Campaign[]>("campaigns");
            if (!savedCampaigns) {
                savedCampaigns = [];
                await campaignsStore.set("campaigns", savedCampaigns);
            }
            campaigns = savedCampaigns.map(c => ({
                ...c,
                scenarioIds: c.scenarioIds || [],
                characters: c.characters || []
            }));

            scenariosStore = await Store.load("scenarios.json", {
                autoSave: true,
                defaults: { scenarios: [] },
            });
            let savedScenarios = await scenariosStore.get<Scenario[]>("scenarios");
            if (savedScenarios) scenarios = savedScenarios;

            tracksStore = await Store.load("tracks.json", {
                autoSave: true,
                defaults: { tracks: [] },
            });
            let savedTracks = await tracksStore.get<Track[]>("tracks");
            if (savedTracks) tracks = savedTracks;

            // Load server info
            const info = await invoke<[string, number, boolean]>("get_server_info");
            serverIp = info[0];
            serverPort = info[1];
            broadcastMode = info[2];

            // Listen for player presence
            listen("player-joined", (event) => {
                const id = event.payload as string;
                onlineCharacterIds.add(id);
                onlineCharacterIds = new Set(onlineCharacterIds);
            });

            listen("player-left", (event) => {
                const id = event.payload as string;
                onlineCharacterIds.delete(id);
                onlineCharacterIds = new Set(onlineCharacterIds);
            });

            // Initial Online Status Query
            const initialOnline: string[] = await invoke("get_online_characters");
            initialOnline.forEach(id => onlineCharacterIds.add(id));

            // Listen for player triggers
            listen("sfx-trigger", (event) => {
                const msg = event.payload as { character_id: string, sfx_id: string };
                // NOTE: Audio playback removed from DM machine to follow user preference (local playback only)
                console.log(`[SFX] Player ${msg.character_id} triggered ${msg.sfx_id}`);
            });

            // Handle Navigation Params (Deep Linking)
            const params = new URLSearchParams(window.location.search);
            const campaignId = params.get("id");
            const tab = params.get("tab");

            if (campaignId) {
                const camp = campaigns.find(c => c.id === campaignId);
                if (camp) {
                    editingCampaignId = campaignId;
                    currentView = "edit";
                    if (tab === "characters") {
                        activeTab = "characters";
                    } else if (tab === "scenarios") {
                        activeTab = "scenarios";
                    }
                }
            }

        } catch (e) {
            console.error("Failed to load stores:", e);
        }
    });

    function addCampaign() {
        const newCampaign: Campaign = {
            id: Math.random().toString(36).substr(2, 9),
            name: "Nova Campanha",
            description: "",
            scenarioIds: [],
            characters: [],
        };
        campaigns = [...campaigns, newCampaign];
        updateCampaignStore();
        editingCampaignId = newCampaign.id;
        currentView = "edit";
        activeTab = "scenarios";
    }

    function requestRemoveCampaign(id: string) {
        deleteCampaignId = id;
        isBulkDelete = false;
        deleteModalShow = true;
    }

    function confirmRemoveCampaign() {
        if (isBulkDelete) {
            campaigns = campaigns.filter((c) => !selectedCampaignIds.includes(c.id));
            selectedCampaignIds = [];
            isSelectionMode = false;
        } else if (deleteCampaignId) {
            campaigns = campaigns.filter((c) => c.id !== deleteCampaignId);
            if (editingCampaignId === deleteCampaignId) {
                currentView = "list";
                editingCampaignId = null;
            }
        }
        updateCampaignStore();
        deleteModalShow = false;
        deleteCampaignId = null;
        isBulkDelete = false;
    }

    function updateCampaignStore() {
        campaigns = [...campaigns];
        campaignsStore?.set("campaigns", campaigns);
    }

    function openEditor(id: string) {
        editingCampaignId = id;
        currentView = "edit";
        activeTab = "scenarios";
    }

    function closeEditor() {
        currentView = "list";
        editingCampaignId = null;
    }

    /* SCENARIOS MANAGEMENT */
    function addScenario(id: string) {
        if (!currentCampaign) return;
        if (!currentCampaign.scenarioIds.includes(id)) {
            currentCampaign.scenarioIds.push(id);
            updateCampaignStore();
        }
    }

    function removeScenario(id: string) {
        if (!currentCampaign) return;
        currentCampaign.scenarioIds = currentCampaign.scenarioIds.filter((sid) => sid !== id);
        updateCampaignStore();
    }

    async function toggleBroadcast() {
        broadcastMode = await invoke<boolean>("toggle_server_broadcast");
    }

    async function loadQr(charId: string) {
        if (characterQrs[charId]) return;
        try {
            const qr = await invoke<string>("get_character_qr", { characterId: charId });
            characterQrs = { ...characterQrs, [charId]: qr };
        } catch (e) {
            console.error(e);
        }
    }

    async function syncToServer() {
        if (!currentCampaign) return;
        
        try {
            const charInfos = currentCampaign.characters.map(char => ({
                id: char.id,
                name: char.name,
                sfx: char.sfxIds.map(sfxId => {
                    const track = tracks.find(t => t.id === sfxId);
                    return { id: sfxId, name: track?.name || "Som Desconhecido" };
                })
            }));

            const pathMap: Record<string, string> = {};
            tracks.forEach(track => {
                pathMap[track.id] = track.path;
            });

            // 1. Sync paths to local Tauri backend for Master broadcasts
            await invoke("sync_tracks_to_server", { paths: pathMap });

            // 2. Sync character metadata to Axum server for mobile players
            await fetch(`http://localhost:${serverPort}/api/sync`, {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({
                    characters: charInfos,
                    language: settingsStore.language
                })
            });
            console.log("Sync complete for campaign:", currentCampaign.name);
        } catch (e) {
            console.error("Sync failed:", e);
        }
    }

    $effect(() => {
        if (currentCampaign && serverPort) syncToServer();
    });

    /* CHARACTERS MANAGEMENT */
    function addCharacter() {
        if (!currentCampaign) return;
        currentCampaign.characters.push({
            id: Math.random().toString(36).substr(2, 9),
            name: "Novo Personagem",
            sfxIds: []
        });
        updateCampaignStore();
    }

    function requestRemoveCharacter(id: string) {
        deleteCharacterId = id;
    }

    function confirmRemoveCharacter() {
        if (!currentCampaign || !deleteCharacterId) return;
        currentCampaign.characters = currentCampaign.characters.filter(c => c.id !== deleteCharacterId);
        updateCampaignStore();
        deleteCharacterId = null;
    }

    function addSfxToCharacter(charId: string, sfxId: string) {
        if (!currentCampaign) return;
        const char = currentCampaign.characters.find(c => c.id === charId);
        if (char && !char.sfxIds.includes(sfxId)) {
            char.sfxIds.push(sfxId);
            updateCampaignStore();
        }
    }

    function removeSfxFromCharacter(charId: string, sfxId: string) {
        if (!currentCampaign) return;
        const char = currentCampaign.characters.find(c => c.id === charId);
        if (char) {
            char.sfxIds = char.sfxIds.filter(id => id !== sfxId);
            updateCampaignStore();
        }
    }
</script>

<div class="px-6 md:p-10 space-y-8 md:space-y-12 bg-transparent pb-20 max-w-6xl mx-auto text-[var(--text-main)]">
    {#if currentView === "list"}
        <header class="flex flex-col md:flex-row md:items-end justify-between border-b border-[var(--ui-light)] pb-10 gap-8">
            <div class="space-y-6 flex-1">
                <div>
                    <h1 class="text-3xl md:text-4xl font-black tracking-tight">
                        {t.campaigns}
                    </h1>
                    <p class="text-[10px] md:text-[11px] font-black uppercase tracking-[0.4em] text-[var(--text-dim)] mt-2">
                        {t.search_campaigns}
                    </p>
                </div>

                <!-- Search Bar -->
                <div class="relative w-full md:max-w-md group">
                    <input
                        type="text"
                        bind:value={searchQuery}
                        placeholder={t.search_campaigns}
                        class="w-full bg-[var(--ui-mid)] border border-[var(--ui-light)] rounded-2xl px-12 py-4 text-sm text-[var(--text-main)] placeholder-[var(--text-dim)] outline-none focus:border-[var(--music-color)]/50 focus:ring-4 focus:ring-[var(--music-color)]/5 transition-all"
                    />
                    <svg class="absolute left-4 top-1/2 -translate-y-1/2 w-5 h-5 text-[var(--text-dim)] group-focus-within:text-[var(--music-color)] transition-colors" fill="none" stroke="currentColor" viewBox="0 0 24 24" aria-hidden="true"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z"></path></svg>
                    {#if searchQuery}
                        <button onclick={() => (searchQuery = "")} class="absolute right-4 top-1/2 -translate-y-1/2 text-[var(--text-dim)] hover:text-[var(--text-main)] transition-colors" aria-label="Limpar pesquisa">
                            <svg class="w-4 h-4" fill="currentColor" viewBox="0 0 24 24" aria-hidden="true"><path d="M19 6.41L17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z"></path></svg>
                        </button>
                    {/if}
                </div>
            </div>

            <button onclick={addCampaign} class="w-full md:w-auto bg-[var(--music-color)] hover:bg-[#ffe066] active:scale-95 text-[var(--ui-dark)] font-black uppercase text-[11px] tracking-widest px-8 py-4 rounded-xl transition-all shadow-lg flex items-center justify-center gap-2">
                <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M12 4v16m8-8H4"></path></svg>
                {t.create_campaign}
            </button>
        </header>

        <section class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
            {#each filteredCampaigns as campaign (campaign.id)}
                <div 
                    onclick={() => openEditor(campaign.id)} 
                    onkeydown={e => { if (e.key === 'Enter' || e.key === ' ') openEditor(campaign.id); }}
                    role="button"
                    tabindex="0"
                    aria-label="Abrir campanha {campaign.name}"
                    class="bg-[var(--ui-mid)] border border-[var(--ui-light)] p-8 rounded-[2rem] text-left group transition-all duration-300 hover:border-[var(--music-color)]/30 hover:shadow-xl hover:shadow-[var(--music-color)]/5 relative overflow-hidden cursor-pointer"
                >
                    <div class="relative z-10 space-y-6">
                        <div class="flex justify-between items-start gap-4">
                            <div class="min-w-0 flex-grow">
                                <h3 class="text-xl font-black group-hover:text-[var(--music-color)] transition-colors truncate">{campaign.name}</h3>
                                {#if campaign.description}
                                    <p class="text-sm text-[var(--text-dim)] truncate mt-1">{campaign.description}</p>
                                {/if}
                            </div>
                            <button onclick={(e) => { e.stopPropagation(); requestRemoveCampaign(campaign.id); }} class="text-[var(--text-dim)] hover:text-red-400 p-2 transition-colors opacity-100 sm:opacity-0 group-hover:opacity-100 shrink-0" aria-label="Remover campanha">
                                <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24" aria-hidden="true"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16"></path></svg>
                            </button>
                        </div>
                        <div class="flex gap-4">
                            <div class="flex items-center gap-2 bg-white/5 px-3 py-1.5 rounded-full border border-white/5">
                                <span class="text-[10px] font-black uppercase text-[var(--text-dim)]">{campaign.scenarioIds.length} Cenas</span>
                            </div>
                            <div class="flex items-center gap-2 bg-white/5 px-3 py-1.5 rounded-full border border-white/5">
                                <span class="text-[10px] font-black uppercase text-[var(--text-dim)]">{campaign.characters.length} Personagens</span>
                            </div>
                        </div>
                    </div>
                </div>
            {/each}
            {#if filteredCampaigns.length === 0}
                <div class="col-span-full py-40 flex flex-col items-center justify-center border-2 border-dashed border-[var(--ui-light)] rounded-[2.5rem] opacity-20">
                    <svg class="w-20 h-20 mb-6 text-[var(--text-dim)]" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path d="M12 6v6m0 0v6m0-6h6m-6 0H6"></path></svg>
                    <p class="text-xs font-black uppercase tracking-[0.3em] text-[var(--text-dim)]">{t.no_campaigns}</p>
                </div>
            {/if}
        </section>

    {:else if currentCampaign}
        <header class="flex flex-col sm:flex-row sm:items-center justify-between gap-6 sm:gap-8 border-b border-[var(--ui-light)] pb-10">
            <div class="flex items-center gap-4 sm:gap-6 flex-grow min-w-0">
                <button onclick={closeEditor} class="w-10 h-10 sm:w-12 sm:h-12 flex items-center justify-center bg-[var(--ui-mid)] border border-[var(--ui-light)] rounded-xl hover:bg-[var(--ui-light)] transition-all shrink-0" aria-label="Voltar para a lista">
                    <svg class="w-5 h-5 sm:w-6 sm:h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24" aria-hidden="true"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 19l-7-7 7-7"></path></svg>
                </button>
                <div class="flex-grow min-w-0 relative group">
                    <div class="absolute inset-x-0 -bottom-1 h-0.5 bg-[var(--music-color)]/20 opacity-0 group-hover:opacity-100 transition-opacity"></div>
                    <label class="sr-only" for="campaign-name">{t.name}</label>
                    <input id="campaign-name" type="text" bind:value={currentCampaign.name} onchange={updateCampaignStore} class="bg-transparent border-none text-2xl sm:text-4xl font-black text-[var(--text-main)] w-full truncate outline-none placeholder-[var(--text-dim)] focus:text-[var(--music-color)] transition-colors" placeholder={t.name} />
                    
                    <label class="sr-only" for="campaign-description">{t.description}</label>
                    <input id="campaign-description" type="text" bind:value={currentCampaign.description} onchange={updateCampaignStore} placeholder={t.description} class="bg-transparent border-none text-[9px] sm:text-[11px] font-black uppercase tracking-[0.2em] sm:tracking-[0.3em] text-[var(--text-dim)] mt-2 w-full outline-none hover:text-[var(--text-main)] focus:text-[var(--music-color)] transition-colors" />
                </div>
            </div>
            <button onclick={() => requestRemoveCampaign(currentCampaign.id)} class="w-full sm:w-auto px-6 py-4 rounded-xl border border-red-500/30 text-red-500 text-[10px] font-black uppercase tracking-widest hover:bg-red-500 hover:text-white transition-all whitespace-nowrap">
                {t.remove}
            </button>
        </header>

        <div class="flex gap-4 border-b border-[var(--ui-light)] pb-6 mt-6">
            <button onclick={() => activeTab = 'scenarios'} class="px-6 py-3 rounded-xl font-black uppercase text-[10px] tracking-widest transition-all {activeTab === 'scenarios' ? 'bg-[var(--music-color)] text-[var(--ui-dark)]' : 'bg-transparent text-[var(--text-dim)] hover:text-[var(--text-main)]'}">{t.scenarios}</button>
            <button onclick={() => activeTab = 'characters'} class="px-6 py-3 rounded-xl font-black uppercase text-[10px] tracking-widest transition-all {activeTab === 'characters' ? 'bg-[var(--music-color)] text-[var(--ui-dark)]' : 'bg-transparent text-[var(--text-dim)] hover:text-[var(--text-main)]'}">{t.characters}</button>
        </div>

        {#if activeTab === 'scenarios'}
            <section class="flex flex-col lg:flex-row gap-8">
                <!-- Added Scenarios -->
                <div class="flex-1 bg-[var(--ui-mid)] border border-[var(--ui-light)] rounded-[2rem] p-6 lg:p-8 flex flex-col h-[600px]">
                    <div class="flex items-center justify-between mb-6">
                        <div class="flex items-center gap-3">
                            <div class="w-2 h-2 rounded-full bg-[var(--music-color)]"></div>
                            <h2 class="text-sm font-black uppercase tracking-widest">{t.scenarios}</h2>
                        </div>
                        <span class="text-xs font-bold text-[var(--text-dim)] bg-[var(--ui-dark)] px-3 py-1 rounded-full">{currentCampaign.scenarioIds.length}</span>
                    </div>
                    <div class="flex-1 overflow-y-auto space-y-3 custom-scrollbar pr-2">
                        {#each currentCampaign.scenarioIds as sid}
                            {@const s = scenarios.find(scene => scene.id === sid)}
                            {#if s}
                                <div class="group flex items-center justify-between bg-[var(--ui-dark)]/50 border border-[var(--ui-light)]/50 p-4 rounded-2xl hover:border-[var(--music-color)]/30 transition-all">
                                    <div class="font-bold">{s.name}</div>
                                    <!-- Use a MINUS sign for detaching a scenario -->
                                    <button onclick={() => removeScenario(s.id)} class="text-[var(--text-dim)] hover:text-red-400 opacity-0 group-hover:opacity-100 p-2 transition-all" title={t.remove}>
                                        <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M20 12H4"></path></svg>
                                    </button>
                                </div>
                            {/if}
                        {/each}
                        {#if currentCampaign.scenarioIds.length === 0}
                            <div class="h-full flex items-center justify-center opacity-30 text-[9px] font-black uppercase tracking-widest text-center">Nenhuma cena adicionada</div>
                        {/if}
                    </div>
                </div>

                <!-- Available Scenarios -->
                <div class="flex-1 bg-[var(--ui-mid)]/30 border border-[var(--ui-light)]/50 rounded-[2rem] p-6 lg:p-8 flex flex-col h-[600px]">
                    <div class="flex items-center gap-3 mb-6">
                        <svg class="w-4 h-4 text-[var(--text-dim)]" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z"></path></svg>
                        <input type="text" bind:value={sceneSearchQuery} placeholder={t.search_campaigns} class="bg-transparent border-none outline-none text-sm font-bold w-full placeholder-[var(--text-dim)]" />
                    </div>
                    <div class="flex-1 overflow-y-auto space-y-3 custom-scrollbar pr-2">
                        {#each availableScenarios as s}
                            <button onclick={() => addScenario(s.id)} class="w-full group flex items-center justify-between text-left bg-[var(--ui-dark)]/30 border border-transparent p-4 rounded-2xl hover:bg-[var(--ui-light)]/10 hover:border-[var(--music-color)]/30 transition-all text-[var(--text-dim)] hover:text-[var(--text-main)]">
                                <div class="font-bold transition-colors">{s.name}</div>
                                <svg class="w-5 h-5 text-[var(--music-color)] opacity-0 group-hover:opacity-100 transition-all -translate-x-2 group-hover:translate-x-0" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M12 4v16m8-8H4"></path></svg>
                            </button>
                        {/each}
                    </div>
                </div>
            </section>
        {:else if activeTab === 'characters'}
            <section class="bg-[var(--ui-mid)] border border-[var(--ui-light)] rounded-[2rem] overflow-hidden flex flex-col">
                <div class="flex justify-between items-center px-6 py-4 border-b border-[var(--ui-light)] bg-[var(--ui-dark)]">
                    <h2 class="font-black uppercase tracking-widest text-xs text-[var(--text-main)]">{t.characters}</h2>
                    <button onclick={addCharacter} class="text-[10px] font-black uppercase text-[var(--ui-dark)] tracking-widest px-4 py-2 bg-[var(--music-color)] rounded-lg hover:bg-[#ffe066] transition-all">{t.add} {t.player}</button>
                </div>
                
                {#if currentCampaign.characters.length === 0}
                    <div class="p-20 text-center text-[var(--text-dim)] font-bold text-xs uppercase tracking-widest opacity-50">Nenhum personagem associado.</div>
                {:else}
                    <div class="overflow-x-auto">
                        <table class="w-full text-left text-sm text-[var(--text-main)]">
                            <thead class="bg-[var(--ui-dark)]/50 border-b border-[var(--ui-light)]">
                                <tr>
                                    <th class="px-6 py-4 font-black text-xs uppercase tracking-widest text-[var(--text-dim)]">{t.name}</th>
                                    <th class="px-6 py-4 font-black text-xs uppercase tracking-widest text-[var(--text-dim)]">{t.sfx}</th>
                                    <th class="px-6 py-4 font-black text-xs uppercase tracking-widest text-[var(--text-dim)] w-24 text-center">QR Code</th>
                                    <th class="px-4 py-4 w-10"></th>
                                </tr>
                            </thead>
                            <tbody>
                                {#each currentCampaign.characters as char}
                                    <tr 
                                        class="border-b border-[var(--ui-light)]/50 hover:bg-[var(--ui-light)]/10 transition-colors group cursor-pointer" 
                                        onclick={() => editingCharacterId = char.id}
                                        onkeydown={e => { if (e.key === 'Enter' || e.key === ' ') editingCharacterId = char.id; }}
                                        role="button"
                                        aria-label="Editar personagem {char.name}"
                                        tabindex="0"
                                    >
                                        <td class="px-6 py-4">
                                            <div class="flex items-center gap-3">
                                                <div class="font-bold text-[var(--text-main)] truncate max-w-[150px] transition-colors group-hover:text-[var(--music-color)]">{char.name}</div>
                                                 <div class="flex items-center gap-1.5 px-2 py-0.5 rounded-full {onlineCharacterIds.has(char.id) ? 'bg-green-500/20 border-green-500/30' : 'bg-red-500/10 border-red-500/20 opacity-40'} border transition-all shrink-0">
                                                     <div class="w-1 h-1 rounded-full {onlineCharacterIds.has(char.id) ? 'bg-green-500 animate-pulse' : 'bg-red-500/40'}"></div>
                                                     <span class="text-[8px] font-black uppercase tracking-tighter {onlineCharacterIds.has(char.id) ? 'text-green-400' : 'text-red-400/80'}">
                                                         {onlineCharacterIds.has(char.id) ? t.online : 'OFF'}
                                                     </span>
                                                 </div>
                                            </div>
                                            <div class="text-[9px] uppercase font-bold text-[var(--text-dim)] mt-1 opacity-0 group-hover:opacity-100 transition-opacity">{t.edit}</div>
                                        </td>
                                        <td class="px-6 py-4">
                                            <div class="flex flex-wrap gap-2">
                                                {#each char.sfxIds as sfxId}
                                                    {@const tr = tracks.find(t => t.id === sfxId)}
                                                    {#if tr}
                                                        <span class="flex items-center gap-1 text-[9px] uppercase tracking-wider font-extrabold bg-[var(--sfx-color)]/10 text-[var(--sfx-color)] px-2 py-1 rounded-md border border-[var(--sfx-color)]/20">
                                                            {tr.name}
                                                        </span>
                                                    {/if}
                                                {/each}
                                                {#if char.sfxIds.length === 0}
                                                    <span class="text-[9px] font-bold uppercase text-[var(--text-dim)] opacity-50">Sem SFX Associados</span>
                                                {/if}
                                            </div>
                                        </td>
                                        <td 
                                            class="px-2 py-4 border-l border-r border-[var(--ui-light)]/30 text-center relative w-24" 
                                            onclick={e => { e.stopPropagation(); showingQrCharId = char.id; loadQr(char.id); }}
                                            onkeydown={e => { if (e.key === 'Enter' || e.key === ' ') { e.stopPropagation(); showingQrCharId = char.id; loadQr(char.id); } }}
                                            role="button"
                                            tabindex="0"
                                            aria-label="Ver QR Code do personagem"
                                        >
                                            <div class="w-12 h-12 mx-auto bg-white p-1 rounded-lg border-2 border-[var(--ui-light)]/30 hover:border-[var(--music-color)] shadow-sm hover:shadow-[0_0_15px_var(--music-color)]/20 transition-all cursor-pointer flex items-center justify-center overflow-hidden">
                                                {#if characterQrs[char.id]}
                                                    <div class="w-full h-full flex items-center justify-center">
                                                        {@html characterQrs[char.id]}
                                                    </div>
                                                {:else}
                                                    <svg class="w-6 h-6 text-black/20" viewBox="0 0 24 24" fill="currentColor"><path d="M3 3h8v8H3V3zm2 2v4h4V5H5zm8-2h8v8h-8V3zm2 2v4h4V5h-4zM3 13h8v8H3v-8zm2 2v4h4v-4H5z"></path></svg>
                                                {/if}
                                            </div>
                                            <div class="text-[8px] font-black uppercase text-[var(--text-dim)] mt-1 tracking-tighter opacity-0 group-hover:opacity-100 transition-opacity">Ver Grande</div>
                                        </td>
                                        <td class="px-4 py-4 text-center">
                                            <button onclick={(e) => { e.stopPropagation(); requestRemoveCharacter(char.id); }} class="text-[var(--text-dim)] hover:text-red-400 opacity-0 group-hover:opacity-100 transition-all p-2" title="Remover Personagem">
                                                <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16"></path></svg>
                                            </button>
                                        </td>
                                    </tr>
                                {/each}
                            </tbody>
                        </table>
                    </div>
                {/if}
            </section>
        {/if}
    {/if}
</div>

{#if editingCharacterId && currentCampaign}
    {@const activeChar = currentCampaign.characters.find(c => c.id === editingCharacterId)}
    {#if activeChar}
        <div 
            class="fixed inset-0 z-[200] flex items-center justify-center p-4 bg-black/80 backdrop-blur-sm" 
            onclick={() => editingCharacterId = null}
            onkeydown={e => { if (e.key === 'Escape') editingCharacterId = null; }}
            role="dialog"
            aria-modal="true"
            aria-labelledby="character-name-edit"
            tabindex="-1"
        >
            <div class="bg-[var(--ui-mid)] border border-[var(--ui-light)] rounded-3xl w-full max-w-lg flex flex-col overflow-hidden max-h-[90vh] shadow-2xl" onclick={e => e.stopPropagation()} onkeydown={e => e.stopPropagation()} role="document">
                
                <header class="p-8 border-b border-[var(--ui-light)] relative">
                    <button onclick={() => editingCharacterId = null} class="absolute right-6 top-6 text-[var(--text-dim)] hover:text-white transition-colors bg-[var(--ui-dark)] rounded-full p-2" aria-label="Fechar edição">
                        <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24" aria-hidden="true"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"></path></svg>
                    </button>
                    
                    <div class="flex items-center gap-4">
                        <div class="w-16 h-16 bg-[var(--ui-dark)] border-2 border-[var(--ui-light)] rounded-2xl flex items-center justify-center text-[var(--text-dim)]">
                            <svg class="w-8 h-8" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M16 7a4 4 0 11-8 0 4 4 0 018 0zM12 14a7 7 0 00-7 7h14a7 7 0 00-7-7z"></path></svg>
                        </div>
                        <div class="flex-grow min-w-0">
                            <label class="sr-only" for="character-name-edit">Nome do Personagem</label>
                            <input id="character-name-edit" type="text" bind:value={activeChar.name} onchange={updateCampaignStore} class="bg-transparent border-none text-2xl font-black text-[var(--text-main)] w-full outline-none placeholder-[var(--text-dim)] focus:text-[var(--music-color)] border-b border-transparent focus:border-[var(--music-color)] transition-all pb-1" placeholder={t.name} />
                            <p class="text-[10px] font-black uppercase text-[var(--text-dim)] tracking-widest mt-1">{t.characters}</p>
                        </div>
                    </div>
                </header>

                <div class="p-6 bg-[var(--ui-dark)]/50">
                    <p class="text-xs font-bold uppercase tracking-widest text-[var(--text-dim)] mb-4">Adicionar / Remover Efeitos Sonoros</p>
                    <div class="flex items-center gap-3 bg-[var(--ui-mid)] border border-[var(--ui-light)] rounded-xl px-4 py-3">
                        <svg class="w-4 h-4 text-[var(--text-dim)]" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z"></path></svg>
                        <input type="text" bind:value={sfxSearchQuery} placeholder={t.search_campaigns} class="w-full bg-transparent border-none outline-none text-sm text-[var(--text-main)] placeholder-[var(--text-dim)]" />
                    </div>
                </div>

                <div class="flex-1 overflow-y-auto p-6 space-y-2 custom-scrollbar bg-[var(--ui-mid)]">
                    {#each availableSfx as sfx}
                        {@const isAdded = activeChar.sfxIds.includes(sfx.id)}
                        <button onclick={() => isAdded ? removeSfxFromCharacter(activeChar.id, sfx.id) : addSfxToCharacter(activeChar.id, sfx.id)} class="w-full flex items-center justify-between p-4 rounded-xl border transition-all {isAdded ? 'bg-[var(--sfx-color)]/10 border-[var(--sfx-color)]/30 text-[var(--sfx-color)]' : 'bg-[var(--ui-dark)] border-[var(--ui-light)]/30 hover:border-[var(--sfx-color)]/50 text-[var(--text-dim)] hover:text-[var(--text-main)]'}">
                            <span class="font-bold text-sm text-left truncate flex-grow">{sfx.name}</span>
                            {#if isAdded}
                                <svg class="w-5 h-5 shrink-0 ml-4" viewBox="0 0 24 24" fill="none" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M5 13l4 4L19 7"></path></svg>
                            {:else}
                                <div class="w-6 h-6 rounded-md bg-[var(--ui-light)]/20 flex items-center justify-center shrink-0 ml-4">
                                    <svg class="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M12 4v16m8-8H4"></path></svg>
                                </div>
                            {/if}
                        </button>
                    {/each}
                    {#if availableSfx.length === 0}
                        <div class="text-center p-8 opacity-50 text-xs font-bold uppercase tracking-widest">Nenhum SFX encontrado.</div>
                    {/if}
                </div>
            </div>
        </div>
    {/if}
{/if}

<ConfirmationModal
    show={deleteModalShow}
    title="Remover Campanha?"
    message="Esta ação é permanente. Todos os personagens criados dentro desta campanha serão apagados, mas os SFX e Cenas manter-se-ão na biblioteca."
    onConfirm={confirmRemoveCampaign}
    onCancel={() => { deleteModalShow = false; deleteCampaignId = null; isBulkDelete = false; }}
/>

{#if showingQrCharId}
    {@const char = currentCampaign?.characters.find(c => c.id === showingQrCharId)}
    <div 
        class="fixed inset-0 z-[1000] flex items-center justify-center bg-black/80 backdrop-blur-md p-6 overflow-hidden"
        onclick={() => showingQrCharId = null}
    >
        <div 
            class="bg-white p-10 rounded-[3rem] shadow-[0_0_100px_rgba(255,255,255,0.1)] flex flex-col items-center gap-8 max-w-sm w-full animate-in zoom-in-95 duration-200"
            onclick={e => e.stopPropagation()}
        >
            <div class="text-center">
                <p class="text-[10px] font-black uppercase tracking-[0.3em] text-black/40 mb-2">{t.connect_character}</p>
                <h2 class="text-2xl font-black text-black leading-tight uppercase tracking-tighter">{char?.name}</h2>
            </div>
            
            <div class="w-64 h-64 flex items-center justify-center bg-zinc-50 rounded-[2.5rem] border-4 border-zinc-100 overflow-hidden relative">
                {#if onlineCharacterIds.has(showingQrCharId)}
                    <div class="absolute inset-0 bg-green-500 flex flex-col items-center justify-center p-6 text-center animate-in fade-in zoom-in duration-500">
                        <div class="w-16 h-16 bg-white rounded-full flex items-center justify-center mb-4 shadow-lg">
                            <svg class="w-8 h-8 text-green-500" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M5 13l4 4L19 7"></path></svg>
                        </div>
                        <h3 class="text-white font-black uppercase tracking-widest text-sm mb-1">{t.online}</h3>
                        <p class="text-white/70 text-[9px] font-bold uppercase leading-relaxed">Dispositivo sincronizado</p>
                    </div>
                {:else}
                    <div class="p-4 bg-white w-full h-full flex items-center justify-center">
                        {#if characterQrs[showingQrCharId]}
                            {@html characterQrs[showingQrCharId]}
                        {:else}
                            <div class="flex flex-col items-center gap-3 opacity-20">
                                <div class="w-10 h-10 border-4 border-black border-t-transparent rounded-full animate-spin"></div>
                            </div>
                        {/if}
                    </div>
                {/if}
            </div>

            {#if !onlineCharacterIds.has(showingQrCharId)}
                <div class="space-y-4 w-full">
                    <p class="text-[10px] font-bold text-black/30 text-center leading-relaxed">
                        {t.scan_qr}<br/>{t.or_access}: <span class="text-black/60 font-mono text-[11px]">http://{serverIp}:{serverPort}/player/{showingQrCharId}</span>
                    </p>

                    <div class="bg-zinc-50 border border-zinc-100 rounded-2xl p-4 space-y-2">
                        <div class="flex items-center gap-2 text-zinc-400">
                            <svg class="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M13 16h-1v-4h-1m1-4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z"></path></svg>
                            <span class="text-[9px] font-black uppercase tracking-widest">{t.connection_issues}</span>
                        </div>
                        <p class="text-[9px] text-zinc-500 leading-relaxed">
                            {t.firewall_error_desc}
                        </p>
                        <button 
                            onclick={() => invoke("open_firewall_settings")}
                            class="text-[9px] font-black text-blue-600 hover:text-blue-700 hover:underline uppercase tracking-widest flex items-center gap-1.5 transition-colors"
                        >
                            {t.open_firewall_settings}
                            <svg class="w-3 h-3" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M10 6H6a2 2 0 00-2 2v10a2 2 0 002 2h10a2 2 0 002-2v-4M14 4h6m0 0v6m0-6L10 14"></path></svg>
                        </button>
                    </div>
                </div>
            {/if}

            <button 
                onclick={() => showingQrCharId = null}
                class="w-full py-4 {onlineCharacterIds.has(showingQrCharId) ? 'bg-green-600' : 'bg-black'} text-white font-black uppercase text-xs tracking-widest rounded-2xl hover:opacity-90 transition-all"
            >
                {onlineCharacterIds.has(showingQrCharId) ? t.save : t.close}
            </button>
        </div>
    </div>
{/if}

<ConfirmationModal
    show={!!deleteCharacterId}
    title="Remover Personagem?"
    message="Esta ação é permanente. As configurações e sons anexados a este personagem serão perdidos."
    onConfirm={confirmRemoveCharacter}
    onCancel={() => deleteCharacterId = null}
/>

<style>
    :global(.w-12 svg), :global(.w-64 svg) {
        width: 100% !important;
        height: 100% !important;
        display: block;
    }
</style>
