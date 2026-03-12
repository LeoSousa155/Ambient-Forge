<script lang="ts">
    import { onMount } from "svelte";
    import { invoke } from "@tauri-apps/api/core";
    import { Store } from "@tauri-apps/plugin-store";
    import ConfirmationModal from "$lib/components/ConfirmationModal.svelte";

    interface Track {
        id: string;
        name: string;
        path: string;
        playing?: boolean;
        volume?: number;
        channel: "music" | "ambience" | "sfx";
        exists?: boolean;
        tags?: string[];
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
    let store = $state<Store | null>(null);
    let scenariosStore = $state<Store | null>(null);

    // View States
    let currentView = $state<"list" | "edit">("list");
    let editingScenarioId = $state<string | null>(null);
    let searchQuery = $state("");
    let expandedChannel = $state<"music" | "ambient" | "sfx" | null>("music");

    // Delete Modal
    let deleteModalShow = $state(false);
    let deleteScenarioId = $state<string | null>(null);
    let selectedScenarioIds = $state<string[]>([]);
    let isBulkDelete = $state(false);
    let isSelectionMode = $state(false);

    // Search for tracks within editor
    let trackSearchQuery = $state("");

    const filteredScenarios = $derived(
        scenarios.filter((s) =>
            s.name.toLowerCase().includes(searchQuery.toLowerCase()),
        ),
    );

    const currentScenario = $derived(
        scenarios.find((s) => s.id === editingScenarioId),
    );

    const hasMissingTracks = (scenario: Scenario) => {
        const allIds = [
            ...(scenario.musicIds || []),
            ...(scenario.ambientIds || []),
            ...(scenario.sfxIds || []),
        ];
        return allIds.some(
            (id) => tracks.find((t) => t.id === id)?.exists === false,
        );
    };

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

    const filteredTracksForEditor = $derived(
        tracks.filter((t) => {
            const matchesQuery = t.name
                .toLowerCase()
                .includes(trackSearchQuery.toLowerCase());
            return matchesQuery;
        }),
    );

    onMount(async () => {
        try {
            const BASE_PATH = "c:\\Users\\Leonardo\\Github Projects\\Ambient-Forge\\static\\";

            store = await Store.load("tracks.json", {
                autoSave: true,
                defaults: { tracks: [] },
            });
            let savedTracks = await store.get<Track[]>("tracks");
            
            // Initialize Default Tracks if empty
            if (!savedTracks || savedTracks.length === 0) {
                const defaultTracks: Track[] = [
                    {
                        id: "default-music-1",
                        name: "I Really Want to Stay At Your House",
                        path: BASE_PATH + "I Really Want to Stay At Your House.mp3",
                        playing: false,
                        volume: 0.8,
                        channel: "music",
                        tags: ["music"]
                    },
                    {
                        id: "default-ambient-1",
                        name: "Chuva Relaxante",
                        path: BASE_PATH + "rain.mp3",
                        playing: false,
                        volume: 0.6,
                        channel: "ambience",
                        tags: ["ambience"]
                    },
                    {
                        id: "default-sfx-1",
                        name: "Efeito FAA",
                        path: BASE_PATH + "faa.mp3",
                        playing: false,
                        volume: 1.0,
                        channel: "sfx",
                        tags: ["sfx"]
                    }
                ];
                await store.set("tracks", defaultTracks);
                savedTracks = defaultTracks;
            }

            if (savedTracks) {
                tracks = savedTracks.map((t) => ({
                    ...t,
                    tags: t.tags || [],
                }));
                await verifyTracks();
            }

            scenariosStore = await Store.load("scenarios.json", {
                autoSave: true,
                defaults: { scenarios: [] },
            });
            let savedScenarios =
                await scenariosStore.get<Scenario[]>("scenarios");
            
            // Initialize Default Scenario if empty
            if (!savedScenarios || savedScenarios.length === 0) {
                const defaultScenario: Scenario = {
                    id: "default-scenario",
                    name: "Cenário de Exemplo",
                    musicIds: ["default-music-1"],
                    ambientIds: ["default-ambient-1"],
                    sfxIds: ["default-sfx-1"]
                };
                await scenariosStore.set("scenarios", [defaultScenario]);
                savedScenarios = [defaultScenario];
            }

            if (savedScenarios) {
                scenarios = savedScenarios.map((s) => ({
                    ...s,
                    musicIds: s.musicIds || [],
                    ambientIds: s.ambientIds || [],
                    sfxIds: s.sfxIds || [],
                }));
            }
        } catch (e) {
            console.error("Failed to load stores:", e);
        }
    });

    function addScenario() {
        const newScenario: Scenario = {
            id: Math.random().toString(36).substr(2, 9),
            name: "Novo Cenário",
            musicIds: [],
            ambientIds: [],
            sfxIds: [],
        };
        scenarios.push(newScenario);
        updateScenario();
        editingScenarioId = newScenario.id;
        currentView = "edit";
    }

    function requestRemoveScenario(id: string) {
        deleteScenarioId = id;
        isBulkDelete = false;
        deleteModalShow = true;
    }

    function requestBulkDelete() {
        if (selectedScenarioIds.length === 0) return;
        isBulkDelete = true;
        deleteModalShow = true;
    }

    function confirmRemoveScenario() {
        if (isBulkDelete) {
            scenarios = scenarios.filter((s) => !selectedScenarioIds.includes(s.id));
            selectedScenarioIds = [];
            isSelectionMode = false;
        } else if (deleteScenarioId) {
            scenarios = scenarios.filter((s) => s.id !== deleteScenarioId);
            if (editingScenarioId === deleteScenarioId) {
                currentView = "list";
                editingScenarioId = null;
            }
        }
        updateScenario();
        deleteModalShow = false;
        deleteScenarioId = null;
        isBulkDelete = false;
    }

    function updateScenario() {
        scenariosStore?.set("scenarios", scenarios);
    }

    function addTrackToScenario(
        scenario: Scenario,
        type: "music" | "ambient" | "sfx",
        trackId: string,
    ) {
        if (!trackId) return;
        const target =
            type === "music"
                ? scenario.musicIds
                : type === "ambient"
                  ? scenario.ambientIds
                  : scenario.sfxIds;

        if (!target.includes(trackId)) {
            target.push(trackId);
            updateScenario();
        }
    }

    function removeTrackFromScenario(
        scenario: Scenario,
        type: "music" | "ambient" | "sfx",
        trackId: string,
    ) {
        if (type === "music")
            scenario.musicIds = scenario.musicIds.filter(
                (id) => id !== trackId,
            );
        else if (type === "ambient")
            scenario.ambientIds = scenario.ambientIds.filter(
                (id) => id !== trackId,
            );
        else scenario.sfxIds = scenario.sfxIds.filter((id) => id !== trackId);
        updateScenario();
    }

    function openEditor(id: string) {
        editingScenarioId = id;
        currentView = "edit";
    }

    function closeEditor() {
        currentView = "list";
        editingScenarioId = null;
    }
</script>

<div class="px-6 md:p-10 space-y-8 md:space-y-12 bg-transparent pb-20 max-w-6xl mx-auto text-[var(--text-main)]">
    {#if currentView === "list"}
        <header
            class="flex flex-col md:flex-row md:items-end justify-between border-b border-[var(--ui-light)] pb-10 gap-8"
        >
            <div class="space-y-6 flex-1">
                <div>
                    <h1 class="text-3xl md:text-4xl font-black tracking-tight">
                        Gestão de <span class="text-[var(--music-color)]"
                            >Cenários</span
                        >
                    </h1>
                    <p
                        class="text-[10px] md:text-[11px] font-black uppercase tracking-[0.4em] text-[var(--text-dim)] mt-2"
                    >
                        Agrupe várias trilhas para cada cena
                    </p>
                </div>

                <!-- Search Bar -->
                <div class="relative w-full md:max-w-md group">
                    <input
                        type="text"
                        bind:value={searchQuery}
                        placeholder="Procurar cenários..."
                        class="w-full bg-[var(--ui-mid)] border border-[var(--ui-light)] rounded-2xl px-12 py-4 text-sm text-[var(--text-main)] placeholder-[var(--text-dim)] outline-none focus:border-[var(--music-color)]/50 focus:ring-4 focus:ring-[var(--music-color)]/5 transition-all"
                    />
                    <svg
                        class="absolute left-4 top-1/2 -translate-y-1/2 w-5 h-5 text-[var(--text-dim)] group-focus-within:text-[var(--music-color)] transition-colors"
                        fill="none"
                        stroke="currentColor"
                        viewBox="0 0 24 24"
                    ><path
                        stroke-linecap="round"
                        stroke-linejoin="round"
                        stroke-width="2"
                        d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z"
                    ></path></svg>
                    {#if searchQuery}
                        <button
                            onclick={() => (searchQuery = "")}
                            class="absolute right-4 top-1/2 -translate-y-1/2 text-[var(--text-dim)] hover:text-[var(--text-main)] transition-colors"
                            aria-label="Limpar busca"
                            title="Limpar busca"
                        >
                            <svg
                                class="w-4 h-4"
                                fill="currentColor"
                                viewBox="0 0 24 24"
                            >
                                <path
                                    d="M19 6.41L17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z"
                                ></path>
                            </svg>
                        </button>
                    {/if}
                </div>

                <!-- Bulk Actions -->
                {#if filteredScenarios.length > 0}
                    <div class="flex items-center gap-4 {isSelectionMode ? 'bg-[var(--music-color)]/10 border-[var(--music-color)]/30' : 'bg-[var(--ui-mid)]/50 border border-[var(--ui-light)]/50'} px-6 py-3 rounded-2xl transition-all duration-300">
                        {#if !isSelectionMode}
                            <button
                                onclick={() => isSelectionMode = true}
                                class="flex items-center gap-2 px-3 py-1.5 rounded-lg bg-[var(--ui-light)]/30 hover:bg-[var(--ui-light)] hover:text-[var(--music-color)] border border-[var(--ui-light)] transition-all group"
                            >
                                <svg class="w-4 h-4 text-[var(--music-color)]" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 5H7a2 2 0 00-2 2v12a2 2 0 002 2h10a2 2 0 002-2V7a2 2 0 00-2-2h-2M9 5a2 2 0 002 2h2a2 2 0 002-2M9 5a2 2 0 012-2h2a2 2 0 012 2"></path>
                                </svg>
                                <span class="text-[10px] font-black uppercase tracking-widest text-[var(--text-main)] transition-colors">Modo Seleção</span>
                            </button>
                        {:else}
                            <label class="flex items-center gap-3 cursor-pointer group">
                                <div class="relative w-5 h-5">
                                    <input
                                        type="checkbox"
                                        checked={selectedScenarioIds.length === filteredScenarios.length && filteredScenarios.length > 0}
                                        onchange={(e) => {
                                            if (e.currentTarget.checked) {
                                                selectedScenarioIds = filteredScenarios.map(s => s.id);
                                            } else {
                                                selectedScenarioIds = [];
                                            }
                                        }}
                                        class="peer absolute inset-0 opacity-0 cursor-pointer z-10"
                                    />
                                    <div class="absolute inset-0 border-2 border-[var(--ui-light)] rounded-md transition-all peer-checked:bg-[var(--music-color)] peer-checked:border-[var(--music-color)] group-hover:border-[var(--music-color)]/50"></div>
                                    <svg class="absolute inset-1 w-3 h-3 text-[var(--ui-dark)] opacity-0 peer-checked:opacity-100 transition-opacity" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="4" d="M5 13l4 4L19 7"></path>
                                    </svg>
                                </div>
                                <span class="text-[10px] font-black uppercase tracking-widest text-[var(--text-dim)] group-hover:text-[var(--text-main)] transition-colors">
                                    {selectedScenarioIds.length === filteredScenarios.length ? 'Desmarcar Todos' : 'Selecionar Todos'}
                                </span>
                            </label>

                            <div class="h-4 w-px bg-[var(--ui-light)]"></div>

                            {#if selectedScenarioIds.length > 0}
                                <button
                                    onclick={requestBulkDelete}
                                    class="flex items-center gap-2 text-red-500 hover:text-red-400 transition-colors"
                                >
                                    <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16"></path>
                                    </svg>
                                    <span class="text-[10px] font-black uppercase tracking-widest">Apagar Selecionados ({selectedScenarioIds.length})</span>
                                </button>
                            {/if}

                            <button
                                onclick={() => {
                                    isSelectionMode = false;
                                    selectedScenarioIds = [];
                                }}
                                class="text-[10px] font-black uppercase tracking-widest text-[var(--text-dim)] hover:text-[var(--text-main)] ml-auto"
                            >
                                Cancelar
                            </button>
                        {/if}
                    </div>
                {/if}
            </div>

            <button
                onclick={addScenario}
                class="w-full md:w-auto bg-[var(--music-color)] hover:bg-[#ffe066] active:scale-95 text-[var(--ui-dark)] font-black uppercase text-[11px] tracking-widest px-8 py-4 rounded-xl transition-all shadow-lg flex items-center justify-center gap-2"
            >
                <svg
                    class="w-4 h-4"
                    fill="none"
                    stroke="currentColor"
                    viewBox="0 0 24 24"
                >
                    <path
                        stroke-linecap="round"
                        stroke-linejoin="round"
                        stroke-width="3"
                        d="M12 4v16m8-8H4"
                    ></path>
                </svg>
                Criar Cenário
            </button>
        </header>

        <section class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
            {#each filteredScenarios as scenario (scenario.id)}
                <!-- svelte-ignore a11y_click_events_have_key_events -->
                <!-- svelte-ignore a11y_no_static_element_interactions -->
                <div
                    onclick={() => {
                        if (isSelectionMode) {
                            if (selectedScenarioIds.includes(scenario.id)) {
                                selectedScenarioIds = selectedScenarioIds.filter(id => id !== scenario.id);
                            } else {
                                selectedScenarioIds = [...selectedScenarioIds, scenario.id];
                            }
                        } else {
                            openEditor(scenario.id);
                        }
                    }}
                    class="bg-[var(--ui-mid)] border border-[var(--ui-light)] p-8 rounded-[2rem] text-left group transition-all duration-300 hover:border-[var(--music-color)]/30 hover:shadow-xl hover:shadow-[var(--music-color)]/5 relative overflow-hidden cursor-pointer {selectedScenarioIds.includes(scenario.id) ? 'ring-2 ring-[var(--music-color)] border-[var(--music-color)]/50 bg-[var(--music-color)]/5' : ''}"
                >
                    <div class="relative z-10 space-y-6">
                        <div class="flex justify-between items-start gap-4">
                            {#if isSelectionMode}
                                <div class="relative w-6 h-6 flex-shrink-0 mt-1">
                                    <div class="absolute inset-0 border-2 border-[var(--ui-light)] rounded-lg transition-all {selectedScenarioIds.includes(scenario.id) ? 'bg-[var(--music-color)] border-[var(--music-color)]' : 'group-hover:border-[var(--music-color)]/40'}"></div>
                                    <svg class="absolute inset-1 w-4 h-4 text-[var(--ui-dark)] opacity-0 {selectedScenarioIds.includes(scenario.id) ? 'opacity-100' : ''} transition-opacity" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="4" d="M5 13l4 4L19 7"></path>
                                    </svg>
                                </div>
                            {/if}
                            <div class="min-w-0 flex-grow">
                                <h3
                                    class="text-xl font-black group-hover:text-[var(--music-color)] transition-colors truncate"
                                >
                                    {scenario.name}
                                </h3>
                                {#if hasMissingTracks(scenario)}
                                    <div class="flex items-center gap-1.5 mt-2 bg-red-500/10 border border-red-500/20 px-2 py-0.5 rounded-lg w-fit">
                                        <svg class="w-3 h-3 text-red-400" fill="currentColor" viewBox="0 0 24 24">
                                            <path d="M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm1 15h-2v-2h2v2zm0-4h-2V7h2v6z"></path>
                                        </svg>
                                        <span class="text-[9px] text-red-300 font-bold uppercase tracking-widest">Arquivos Ausentes</span>
                                    </div>
                                {/if}
                            </div>
                            <button
                                onclick={(e) => {
                                    e.stopPropagation();
                                    requestRemoveScenario(scenario.id);
                                }}
                                class="text-[var(--text-dim)] hover:text-red-400 p-2 transition-colors opacity-100 sm:opacity-0 group-hover:opacity-100 shrink-0"
                                aria-label="Remover cenário"
                            >
                                <svg
                                    class="w-5 h-5"
                                    fill="none"
                                    stroke="currentColor"
                                    viewBox="0 0 24 24"
                                >
                                    <path
                                        stroke-linecap="round"
                                        stroke-linejoin="round"
                                        stroke-width="2"
                                        d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16"
                                    ></path>
                                </svg>
                            </button>
                        </div>

                        <div class="flex gap-4">
                            <div
                                class="flex items-center gap-2 bg-white/5 px-3 py-1.5 rounded-full border border-white/5"
                            >
                                <div
                                    class="w-1.5 h-1.5 rounded-full bg-[var(--music-color)]"
                                ></div>
                                <span
                                    class="text-[10px] font-black uppercase text-[var(--text-dim)]"
                                    >{scenario.musicIds.length}</span
                                >
                            </div>
                            <div
                                class="flex items-center gap-2 bg-white/5 px-3 py-1.5 rounded-full border border-white/5"
                            >
                                <div
                                    class="w-1.5 h-1.5 rounded-full bg-[var(--ambient-color)]"
                                ></div>
                                <span
                                    class="text-[10px] font-black uppercase text-[var(--text-dim)]"
                                    >{scenario.ambientIds.length}</span
                                >
                            </div>
                            <div
                                class="flex items-center gap-2 bg-white/5 px-3 py-1.5 rounded-full border border-white/5"
                            >
                                <div
                                    class="w-1.5 h-1.5 rounded-full bg-[var(--sfx-color)]"
                                ></div>
                                <span
                                    class="text-[10px] font-black uppercase text-[var(--text-dim)]"
                                    >{scenario.sfxIds.length}</span
                                >
                            </div>
                        </div>
                    </div>

                    <!-- Decorative Background element -->
                    <div
                        class="absolute top-0 right-0 w-32 h-32 bg-[var(--music-color)]/5 blur-3xl -mr-16 -mt-16 group-hover:bg-[var(--music-color)]/10 transition-colors"
                    ></div>
                </div>
            {/each}

            {#if filteredScenarios.length === 0}
                <div
                    class="col-span-full py-40 flex flex-col items-center justify-center border-2 border-dashed border-[var(--ui-light)] rounded-[2.5rem] opacity-20"
                >
                    <svg
                        class="w-20 h-20 mb-6 text-[var(--text-dim)]"
                        fill="none"
                        stroke="currentColor"
                        viewBox="0 0 24 24"
                        ><path d="M12 6v6m0 0v6m0-6h6m-6 0H6"></path></svg
                    >
                    <p
                        class="text-xs font-black uppercase tracking-[0.3em] text-[var(--text-dim)]"
                    >
                        {searchQuery
                            ? "Cenário não encontrado"
                            : "Nenhum cenário criado"}
                    </p>
                </div>
            {/if}
        </section>
    {:else if currentScenario}
        <header class="flex flex-col sm:flex-row sm:items-center justify-between gap-6 sm:gap-8">
            <div class="flex items-center gap-4 sm:gap-6 flex-grow min-w-0">
                <button
                    onclick={closeEditor}
                    aria-label="Voltar para lista"
                    title="Voltar para lista"
                    class="w-10 h-10 sm:w-12 sm:h-12 flex items-center justify-center bg-[var(--ui-mid)] border border-[var(--ui-light)] rounded-xl hover:bg-[var(--ui-light)] transition-all active:scale-95 shrink-0"
                >
                    <svg
                        class="w-5 h-5 sm:w-6 sm:h-6"
                        fill="none"
                        stroke="currentColor"
                        viewBox="0 0 24 24"
                    >
                        <path
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            stroke-width="2"
                            d="M15 19l-7-7 7-7"
                        ></path>
                    </svg>
                </button>
                <div class="flex-grow min-w-0">
                    <input
                        type="text"
                        bind:value={currentScenario.name}
                        onchange={updateScenario}
                        class="bg-transparent border-none text-2xl sm:text-4xl font-black text-[var(--text-main)] focus:ring-4 focus:ring-[var(--music-color)]/10 rounded-xl px-2 sm:px-4 -ml-2 sm:-ml-4 transition-all outline-none w-full truncate"
                    />
                    <p
                        class="text-[9px] sm:text-[11px] font-black uppercase tracking-[0.3em] sm:tracking-[0.4em] text-[var(--text-dim)] mt-1"
                    >
                        Editando cenário
                    </p>
                </div>
            </div>

            <button
                onclick={() => requestRemoveScenario(currentScenario.id)}
                class="w-full sm:w-auto px-6 py-4 rounded-xl border border-red-500/30 text-red-500 text-[10px] font-black uppercase tracking-widest hover:bg-red-500 hover:text-white transition-all active:scale-95 whitespace-nowrap"
            >
                Remover Cenário
            </button>
        </header>

        <section class="flex flex-col gap-6 pb-32">
            {#each ["music", "ambient", "sfx"] as type}
                {@const isExpanded = expandedChannel === type}
                {@const ids =
                    type === "music"
                        ? currentScenario.musicIds
                        : type === "ambient"
                          ? currentScenario.ambientIds
                          : currentScenario.sfxIds}
                {@const currentType = type === "ambient" ? "ambience" : type}
                {@const allUsedIds = [
                    ...currentScenario.musicIds,
                    ...currentScenario.ambientIds,
                    ...currentScenario.sfxIds,
                ]}
                {@const availableTracksForChannel =
                    filteredTracksForEditor.filter(
                        (t) =>
                            !allUsedIds.includes(t.id) &&
                            ((t.tags &&
                                (t.tags.length === 0 ||
                                    t.tags.includes(currentType as string))) ||
                                !t.tags),
                    )}
                {@const color =
                    type === "music"
                        ? "var(--music-color)"
                        : type === "ambient"
                          ? "var(--ambient-color)"
                          : "var(--sfx-color)"}
                {@const label =
                    type === "music"
                        ? "Canais de Música"
                        : type === "ambient"
                          ? "Canais de Ambiência"
                          : "Efeitos Sonoros (SFX)"}

                <div
                    class="bg-[var(--ui-mid)] border border-[var(--ui-light)] rounded-[2.5rem] overflow-hidden transition-all duration-500 {isExpanded
                        ? 'ring-2 ring-white/10'
                        : ''}"
                >
                    <!-- Header/Toggle Button -->
                    <button
                        onclick={() =>
                            (expandedChannel = isExpanded
                                ? null
                                : (type as any))}
                        class="w-full flex items-center justify-between p-8 hover:bg-white/5 transition-all group"
                    >
                        <div class="flex items-center gap-6">
                            <div
                                class="w-4 h-4 rounded-full shadow-[0_0_15px_rgba(255,255,255,0.1)]"
                                style="background-color: {color}"
                            ></div>
                            <div class="text-left">
                                <h3
                                    class="text-xl font-black group-hover:text-[var(--text-main)] transition-colors"
                                >
                                    {label}
                                </h3>
                                <p
                                    class="text-[10px] font-black uppercase tracking-widest text-[var(--text-dim)] mt-1"
                                >
                                    {ids.length} trilhas configuradas
                                </p>
                            </div>
                        </div>
                        <div class="flex items-center gap-4">
                            {#if ids.length > 0}
                                <div
                                    class="flex -space-x-3 opacity-40 group-hover:opacity-100 transition-opacity"
                                >
                                    {#each ids.slice(0, 3) as id}
                                        <div
                                            class="w-8 h-8 rounded-full bg-[var(--ui-dark)] border-2 border-[var(--ui-mid)] flex items-center justify-center"
                                        >
                                            <svg
                                                class="w-3 h-3 text-[var(--text-dim)]"
                                                fill="currentColor"
                                                viewBox="0 0 24 24"
                                                ><path
                                                    d="M12 3v10.55c-.59-.34-1.27-.55-2-.55-2.21 0-4 1.79-4 4s1.79 4 4 4 4-1.79 4-4V7h4V3h-6z"
                                                ></path></svg
                                            >
                                        </div>
                                    {/each}
                                </div>
                            {/if}
                            <div
                                class="w-10 h-10 rounded-full bg-white/5 flex items-center justify-center transition-transform duration-500 {isExpanded
                                    ? 'rotate-180 bg-white text-[var(--ui-dark)]'
                                    : ''}"
                            >
                                <svg
                                    class="w-5 h-5"
                                    fill="none"
                                    stroke="currentColor"
                                    viewBox="0 0 24 24"
                                >
                                    <path
                                        stroke-linecap="round"
                                        stroke-linejoin="round"
                                        stroke-width="3"
                                        d="M19 9l-7 7-7-7"
                                    ></path>
                                </svg>
                            </div>
                        </div>
                    </button>

                    {#if isExpanded}
                        <div
                            class="p-8 pt-0 grid grid-cols-1 lg:grid-cols-2 gap-10 animate-in fade-in slide-in-from-top-4 duration-500"
                        >
                            <!-- Selected Tracks -->
                            <div class="space-y-6">
                                <h4
                                    class="text-[10px] font-black uppercase tracking-widest opacity-50 flex items-center gap-2"
                                >
                                    <div
                                        class="w-1 h-3 rounded-full"
                                        style="background-color: {color}"
                                    ></div>
                                    Trilhas Ativas
                                </h4>
                                <div
                                    class="space-y-3 max-h-[400px] overflow-y-auto pr-2 custom-scrollbar"
                                >
                                    {#each ids as mid}
                                        {@const track = tracks.find((t) => t.id === mid)}
                                        <div
                                            class="flex items-center justify-between bg-[var(--ui-dark)] p-5 rounded-2xl border border-[var(--ui-light)]/50 group/item hover:border-white/20 transition-all"
                                        >
                                            <div
                                                class="flex items-center gap-4 min-w-0"
                                            >
                                                <span
                                                    class="text-xs font-bold truncate pr-4 {track?.exists === false ? 'text-red-400 opacity-60' : ''}"
                                                    >{track?.name || "Desconhecido"}</span
                                                >
                                                {#if track?.exists === false}
                                                    <span class="text-[8px] bg-red-500/20 text-red-500 px-1.5 py-0.5 rounded uppercase font-black shrink-0">Ausente</span>
                                                {/if}
                                            </div>
                                            <button
                                                onclick={() =>
                                                    removeTrackFromScenario(
                                                        currentScenario,
                                                        type as any,
                                                        mid,
                                                    )}
                                                class="w-8 h-8 flex items-center justify-center rounded-lg text-red-400 translate-x-2 opacity-0 group-hover/item:opacity-100 group-hover/item:translate-x-0 transition-all hover:bg-red-400/10"
                                                title="Remover trilha"
                                                ><svg
                                                    class="w-4 h-4"
                                                    fill="currentColor"
                                                    viewBox="0 0 24 24"
                                                >
                                                    <path
                                                        d="M19 6.41L17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z"
                                                    ></path>
                                                </svg></button
                                            >
                                        </div>
                                    {/each}

                                    {#if ids.length === 0}
                                        <div
                                            class="py-12 flex flex-col items-center justify-center border-2 border-dashed border-[var(--ui-light)] rounded-[2rem] opacity-20"
                                        >
                                            <p
                                                class="text-[10px] font-black uppercase tracking-widest"
                                            >
                                                Nenhuma trilha selecionada
                                            </p>
                                        </div>
                                    {/if}
                                </div>
                            </div>

                            <!-- Search/Library -->
                            <div class="space-y-6 pt-1">
                                <div class="flex items-center justify-between">
                                    <h4
                                        class="text-[10px] font-black uppercase tracking-widest opacity-50"
                                    >
                                        Adicionar da Biblioteca
                                    </h4>
                                    <div class="relative w-48">
                                        <input
                                            type="text"
                                            bind:value={trackSearchQuery}
                                            placeholder="Buscar..."
                                            class="w-full bg-[var(--ui-dark)] border border-[var(--ui-light)] rounded-full px-8 py-2 text-[10px] text-[var(--text-main)] placeholder-[var(--text-dim)] outline-none focus:border-[var(--music-color)]/30 transition-all font-bold"
                                        />
                                        <svg
                                            class="absolute left-3 top-2.5 w-3 h-3 text-[var(--text-dim)]"
                                            fill="none"
                                            stroke="currentColor"
                                            viewBox="0 0 24 24"
                                            ><path
                                                stroke-linecap="round"
                                                stroke-linejoin="round"
                                                stroke-width="3"
                                                d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z"
                                            ></path></svg
                                        >
                                    </div>
                                </div>

                                <div
                                    class="bg-[var(--ui-dark)]/50 rounded-3xl border border-[var(--ui-light)]/30 p-4"
                                >
                                    <div
                                        class="max-h-[350px] overflow-y-auto space-y-1 pr-2 custom-scrollbar"
                                    >
                                        {#each availableTracksForChannel as track}
                                            <button
                                                onclick={() => {
                                                    if (track.exists !== false) {
                                                        addTrackToScenario(
                                                            currentScenario,
                                                            type as any,
                                                            track.id,
                                                        );
                                                    }
                                                }}
                                                disabled={track.exists === false}
                                                class="w-full text-left p-4 rounded-xl hover:bg-white/5 transition-all flex items-center justify-between group/add {track.exists === false ? 'opacity-40 grayscale pointer-events-none' : ''}"
                                            >
                                                <div
                                                    class="flex items-center gap-4 min-w-0"
                                                >
                                                    <div
                                                        class="w-2 h-2 rounded-full {track.exists === false ? 'bg-red-500' : 'bg-[var(--text-dim)] group-hover/add:bg-[var(--music-color)]'} transition-all"
                                                    ></div>
                                                    <span
                                                        class="text-xs font-bold truncate {track.exists === false ? 'text-red-400' : 'text-[var(--text-dim)] group-hover/add:text-[var(--text-main)]'} transition-colors"
                                                        >{track.name}</span
                                                    >
                                                    {#if track.exists === false}
                                                        <span class="text-[8px] bg-red-500/20 text-red-500 px-1.5 py-0.5 rounded uppercase font-black shrink-0">Ausente</span>
                                                    {/if}
                                                </div>
                                                <div
                                                    class="w-8 h-8 rounded-lg bg-white/5 flex items-center justify-center opacity-0 group-hover/add:opacity-100 transition-all"
                                                >
                                                    <svg
                                                        class="w-4 h-4"
                                                        fill="none"
                                                        stroke="currentColor"
                                                        viewBox="0 0 24 24"
                                                        ><path
                                                            stroke-linecap="round"
                                                            stroke-linejoin="round"
                                                            stroke-width="3"
                                                            d="M12 5v14m-7-7h14"
                                                        ></path></svg
                                                    >
                                                </div>
                                            </button>
                                        {:else}
                                            <div
                                                class="py-12 flex flex-col items-center justify-center opacity-20"
                                            >
                                                <p
                                                    class="text-[10px] font-black uppercase tracking-widest text-center"
                                                >
                                                    Nenhuma trilha compatível<br
                                                    />disponível para adicionar
                                                </p>
                                            </div>
                                        {/each}
                                    </div>
                                </div>
                            </div>
                        </div>
                    {/if}
                </div>
            {/each}
        </section>
    {/if}
</div>

<ConfirmationModal
    show={deleteModalShow}
    title={isBulkDelete ? `Remover ${selectedScenarioIds.length} Cenários?` : (deleteScenarioId ? "Remover Cenário?" : "Confirmar Remoção")}
    message={isBulkDelete 
        ? `Esta ação removerá permanentemente ${selectedScenarioIds.length} cenários. As músicas na biblioteca não serão afetadas.`
        : "Esta ação apagará as configurações deste cenário. As músicas na biblioteca não serão afetadas."}
    onConfirm={confirmRemoveScenario}
    onCancel={() => {
        deleteModalShow = false;
        isBulkDelete = false;
    }}
/>

<style>
    .custom-scrollbar::-webkit-scrollbar {
        width: 4px;
    }
    .custom-scrollbar::-webkit-scrollbar-track {
        background: transparent;
    }
    .custom-scrollbar::-webkit-scrollbar-thumb {
        background: var(--ui-light);
        border-radius: 10px;
    }
    .custom-scrollbar::-webkit-scrollbar-thumb:hover {
        background: var(--text-dim);
    }
</style>
