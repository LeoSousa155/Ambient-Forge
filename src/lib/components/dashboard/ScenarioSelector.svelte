<script lang="ts">
    import { goto } from "$app/navigation";
    import { t } from "$lib/i18n.svelte";

    interface Scenario {
        id: string;
        name: string;
        musicIds?: string[];
        ambientIds?: string[];
        sfxIds?: string[];
    }

    interface Campaign {
        id: string;
        name: string;
        scenarioIds: string[];
    }

    let { 
        scenarios = [], 
        campaigns = [], 
        activeId = null, 
        selectedCampaignId = "all",
        onlineIds = new Set<string>(), 
        onSelect,
        onCampaignSelect
    } = $props<{
        scenarios: Scenario[];
        campaigns?: Campaign[];
        activeId?: string | null;
        selectedCampaignId?: string;
        onlineIds?: Set<string>;
        onSelect: (id: string) => void;
        onCampaignSelect: (id: string) => void;
    }>();
    let searchQuery = $state("");

    const filteredScenarios = $derived((() => {
        let scens = scenarios;
        if (selectedCampaignId !== "all") {
            const camp = (campaigns as any[]).find(c => c.id === selectedCampaignId);
            if (camp) {
                scens = scenarios.filter((s: Scenario) => camp.scenarioIds.includes(s.id));
            }
        }
        return scens.filter((s: Scenario) => s.name.toLowerCase().includes(searchQuery.toLowerCase()));
    })());

    const activeCampaignCharacters = $derived((() => {
        if (selectedCampaignId === "all") return [];
        const camp = (campaigns as any[]).find(c => c.id === selectedCampaignId);
        return camp?.characters || [];
    })());
</script>

<div class="flex flex-col h-full bg-[var(--ui-mid)] border-r border-[var(--ui-light)] w-72">
    <!-- Search Header -->
    <div class="p-6 border-b border-[var(--ui-light)] space-y-4 shadow-sm z-10">
        {#if campaigns && campaigns.length > 0}
            <div class="relative group">
                <select 
                    value={selectedCampaignId}
                    onchange={(e) => onCampaignSelect(e.currentTarget.value)}
                    class="w-full bg-[var(--ui-dark)] border border-[var(--ui-light)] rounded-xl px-4 py-3 text-xs font-black uppercase tracking-widest text-[var(--text-main)] outline-none focus:border-[var(--music-color)]/50 focus:ring-2 focus:ring-[var(--music-color)]/20 shadow-inner appearance-none cursor-pointer transition-all hover:border-[var(--text-dim)]"
                >
                    <option value="all">⭐ {t.all_campaigns}</option>
                    {#each campaigns as camp}
                        <option value={camp.id}>📖 {camp.name}</option>
                    {/each}
                </select>
                <div class="absolute inset-y-0 right-4 flex items-center pointer-events-none text-[var(--text-dim)] group-hover:text-[var(--text-main)] transition-colors">
                    <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 9l-7 7-7-7"></path></svg>
                </div>
            </div>

            {#if selectedCampaignId !== "all"}
                <button
                    onclick={() => goto(`/campaigns?id=${selectedCampaignId}&tab=characters`)}
                    class="w-full flex items-center justify-center gap-2 py-2 bg-[var(--sfx-color)]/10 hover:bg-[var(--sfx-color)]/20 text-[var(--sfx-color)] font-black uppercase text-[9px] tracking-widest rounded-lg transition-all border border-[var(--sfx-color)]/20"
                >
                    <svg class="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M17 20h5v-2a3 3 0 00-5.356-1.857M17 20H7m10 0v-2c0-.656-.126-1.283-.356-1.857M7 20H2v-2a3 3 0 015.356-1.857M7 20v-2c0-.656.126-1.283.356-1.857m0 0a5.002 5.002 0 019.288 0M15 7a3 3 0 11-6 0 3 3 0 016 0zm6 3a2 2 0 11-4 0 2 2 0 014 0zM7 10a2 2 0 11-4 0 2 2 0 014 0z"></path></svg>
                    {t.characters}
                </button>
            {/if}
        {/if}

        <div class="relative">
            <input
                type="text"
                placeholder={t.search_campaigns}
                bind:value={searchQuery}
                class="w-full bg-[var(--ui-dark)] border border-[var(--ui-light)] rounded-xl px-10 py-3 text-sm text-[var(--text-main)] placeholder-[var(--text-dim)] focus:ring-2 focus:ring-[var(--music-color)]/20 focus:border-[var(--music-color)]/50 outline-none transition-all shadow-inner"
            />
            <svg
                class="absolute left-3 top-3.5 w-4 h-4 text-[var(--text-dim)]"
                fill="none"
                stroke="currentColor"
                viewBox="0 0 24 24"
                ><path
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    stroke-width="2"
                    d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z"
                ></path></svg
            >
        </div>
    </div>

    <!-- Scrollable List -->
    <div class="flex-1 overflow-y-auto px-4 py-6 space-y-3 custom-scrollbar relative">
        {#if filteredScenarios.length === 0}
            <div
                class="flex flex-col items-center justify-center py-12 opacity-30 px-4"
            >
                <svg
                    class="w-16 h-16 mb-4 text-[var(--text-dim)]"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    ><path stroke-linecap="round" stroke-linejoin="round" stroke-width="1.5" d="M2.5 12h19M12 2.5v19"></path></svg
                >
                <p
                    class="text-[10px] font-black uppercase tracking-widest text-[var(--text-dim)] text-center w-full leading-relaxed"
                >
                    {selectedCampaignId !== "all" ? t.no_campaigns : t.no_scenarios}
                </p>
            </div>
        {:else}
            {#each filteredScenarios as scenario}
                <button
                    onclick={() => onSelect(scenario.id)}
                    aria-label="Selecionar cenário {scenario.name}"
                    class="w-full group relative text-left p-4 rounded-xl transition-all duration-300 transform active:scale-[0.98] {activeId ===
                    scenario.id
                        ? 'bg-[var(--music-color)]/10 border-[var(--music-color)]/50 shadow-[0_0_20px_var(--music-color)]/5'
                        : 'bg-[var(--ui-light)]/20 hover:bg-[var(--ui-light)]/50 border-[var(--ui-light)]/50'}"
                >
                    {#if activeId === scenario.id}
                        <div
                            class="absolute left-0 top-3 bottom-3 w-1 bg-[var(--music-color)] rounded-r-full shadow-[0_0_15px_var(--music-color)]"
                        ></div>
                    {/if}
                    <div class="flex items-center justify-between mb-2 gap-2">
                        <h3
                            class="font-bold text-sm text-[var(--text-main)] group-hover:text-[var(--music-color)] transition-colors truncate"
                        >
                            {scenario.name}
                        </h3>
                        <div class="flex gap-1 shrink-0" title="Canais com áudio">
                            <span
                                class="w-1.5 h-1.5 rounded-full {(scenario
                                    .musicIds?.length || 0) > 0
                                    ? 'bg-[var(--music-color)] shadow-[0_0_5px_var(--music-color)]'
                                    : 'bg-[var(--text-dim)]/20'}"
                            ></span>
                            <span
                                class="w-1.5 h-1.5 rounded-full {(scenario
                                    .ambientIds?.length || 0) > 0
                                    ? 'bg-[var(--ambient-color)] shadow-[0_0_5px_var(--ambient-color)]'
                                    : 'bg-[var(--text-dim)]/20'}"
                            ></span>
                            <span
                                class="w-1.5 h-1.5 rounded-full {(scenario
                                    .sfxIds?.length || 0) > 0
                                    ? 'bg-[var(--sfx-color)] shadow-[0_0_5px_var(--sfx-color)]'
                                    : 'bg-[var(--text-dim)]/20'}"
                            ></span>
                        </div>
                    </div>
                    <div class="flex items-center gap-2 opacity-80">
                        <span
                            class="text-[11px] font-black uppercase tracking-widest text-[var(--text-dim)]"
                             >{(scenario.musicIds?.length || 0) +
                                 (scenario.ambientIds?.length || 0) +
                                 (scenario.sfxIds?.length || 0)} {t.total_sounds}</span
                        >
                    </div>
                </button>
            {/each}
        {/if}
    </div>


    <!-- Add Button Footer -->
    <div class="p-6 border-t border-[var(--ui-light)] bg-[var(--ui-mid)] relative z-10 shrink-0">
        <button
            onclick={() => goto("/scenarios")}
            class="w-full flex items-center justify-center gap-2 py-4 bg-[var(--music-color)] hover:bg-[#ffe066] active:scale-95 text-[var(--ui-dark)] font-black uppercase text-[10px] sm:text-xs tracking-widest rounded-xl transition-all shadow-lg shadow-[var(--music-color)]/20"
        >
            <svg
                class="w-4 h-4"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="3"><path d="M12 5v14m-7-7h14"></path></svg
            >
            {t.scenarios}
        </button>
    </div>
</div>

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
