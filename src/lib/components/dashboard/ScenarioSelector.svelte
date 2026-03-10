<script lang="ts">
    import { goto } from "$app/navigation";

    interface Scenario {
        id: string;
        name: string;
        musicIds?: string[];
        ambientIds?: string[];
        sfxIds?: string[];
    }

    interface Props {
        scenarios: Scenario[];
        activeId?: string | null;
        onSelect: (id: string) => void;
    }

    let { scenarios = [], activeId = null, onSelect }: Props = $props();
    let searchQuery = $state("");

    const filteredScenarios = $derived(
        scenarios.filter((s) =>
            s.name.toLowerCase().includes(searchQuery.toLowerCase()),
        ),
    );
</script>

<div class="flex flex-col h-full bg-[#191914] border-r border-[#282319] w-72">
    <!-- Search Header -->
    <div class="p-6 border-b border-[#282319]">
        <div class="relative">
            <input
                type="text"
                placeholder="Procurar cenário..."
                bind:value={searchQuery}
                class="w-full bg-[#14140f] border border-[#282319] rounded-lg px-10 py-2.5 text-sm text-zinc-100 placeholder-[#727985] focus:ring-2 focus:ring-[#fad241]/20 focus:border-[#fad241]/50 outline-none transition-all"
            />
            <svg
                class="absolute left-3 top-3 w-4 h-4 text-[#727985]"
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
    <div class="flex-1 overflow-y-auto px-4 py-6 space-y-3 custom-scrollbar">
        {#if filteredScenarios.length === 0}
            <div
                class="flex flex-col items-center justify-center py-10 opacity-30"
            >
                <svg
                    class="w-12 h-12 mb-3 text-[#727985]"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    ><path d="M2.5 12h19M12 2.5v19"></path></svg
                >
                <p
                    class="text-[10px] font-bold uppercase tracking-widest text-[#727985] text-center px-4"
                >
                    Sem cenários<br />Gerencie para criar
                </p>
            </div>
        {:else}
            {#each filteredScenarios as scenario}
                <button
                    onclick={() => onSelect(scenario.id)}
                    aria-label="Selecionar cenário {scenario.name}"
                    class="w-full group relative text-left p-4 rounded-xl transition-all duration-300 transform active:scale-[0.98] {activeId ===
                    scenario.id
                        ? 'bg-[#fad241]/10 border-[#fad241]/50 shadow-[0_0_20px_rgba(250,210,65,0.05)]'
                        : 'bg-[#282319]/20 hover:bg-[#282319]/50 border-[#282319]'}"
                >
                    {#if activeId === scenario.id}
                        <div
                            class="absolute left-0 top-3 bottom-3 w-1 bg-[#fad241] rounded-r-full shadow-[0_0_15px_#fad241]"
                        ></div>
                    {/if}
                    <div class="flex items-center justify-between mb-2">
                        <h3
                            class="font-bold text-sm text-zinc-100 group-hover:text-[#fad241] transition-colors"
                        >
                            {scenario.name}
                        </h3>
                        <div class="flex gap-1" title="Canais com áudio">
                            <span
                                class="w-1.5 h-1.5 rounded-full {(scenario
                                    .musicIds?.length || 0) > 0
                                    ? 'bg-[#fad241]'
                                    : 'bg-[#727985]/20'}"
                            ></span>
                            <span
                                class="w-1.5 h-1.5 rounded-full {(scenario
                                    .ambientIds?.length || 0) > 0
                                    ? 'bg-[#55dcf6]'
                                    : 'bg-[#727985]/20'}"
                            ></span>
                            <span
                                class="w-1.5 h-1.5 rounded-full {(scenario
                                    .sfxIds?.length || 0) > 0
                                    ? 'bg-[#5fdc8c]'
                                    : 'bg-[#727985]/20'}"
                            ></span>
                        </div>
                    </div>
                    <div class="flex items-center gap-2 opacity-50">
                        <span
                            class="text-[9px] font-black uppercase tracking-widest text-[#727985]"
                            >{(scenario.musicIds?.length || 0) +
                                (scenario.ambientIds?.length || 0) +
                                (scenario.sfxIds?.length || 0)} Sons no total</span
                        >
                    </div>
                </button>
            {/each}
        {/if}
    </div>

    <!-- Add Button Footer -->
    <div class="p-6 border-t border-[#282319]">
        <button
            onclick={() => goto("/scenarios")}
            class="w-full flex items-center justify-center gap-2 py-3 bg-[#fad241] hover:bg-[#ffe066] active:scale-95 text-[#14140f] font-black uppercase text-[11px] tracking-widest rounded-xl transition-all shadow-lg shadow-[#fad241]/10"
        >
            <svg
                class="w-4 h-4"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="3"><path d="M12 5v14m-7-7h14"></path></svg
            >
            Gerir Cenários
        </button>
    </div>
</div>

<style>
    .custom-scrollbar::-webkit-scrollbar {
        width: 3px;
    }
    .custom-scrollbar::-webkit-scrollbar-track {
        background: transparent;
    }
    .custom-scrollbar::-webkit-scrollbar-thumb {
        background: #282319;
        border-radius: 10px;
    }
</style>
