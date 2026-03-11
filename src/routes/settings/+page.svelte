<script lang="ts">
    import { settingsStore, type Theme } from "$lib/stores/settingsStore.svelte";

    const themes: { id: Theme; name: string; desc: string; colors: string[] }[] = [
        { 
            id: "theme-standard", 
            name: "Padrão", 
            desc: "Visual clássico industrial",
            colors: ["#14140f", "#fad241", "#55dcf6"] 
        },
        { 
            id: "theme-light", 
            name: "Claro", 
            desc: "Limpo e focado em visibilidade",
            colors: ["#f8fafc", "#d97706", "#2563eb"] 
        },
        { 
            id: "theme-dark", 
            name: "OLED", 
            desc: "Pretos profundos e foco",
            colors: ["#000000", "#ffffff", "#a1a1aa"] 
        },
        { 
            id: "theme-dnd", 
            name: "Medieval", 
            desc: "Papiro, ouro e madeira",
            colors: ["#1e130c", "#ffd700", "#cd7f32"] 
        },
        { 
            id: "theme-cyberpunk", 
            name: "Cyberpunk", 
            desc: "Neon e sombras futuristas",
            colors: ["#0d0221", "#ff00ff", "#00ffff"] 
        },
        { 
            id: "theme-galactic", 
            name: "Galáctico", 
            desc: "Hologramas e vácuo estelar",
            colors: ["#050a14", "#38bdf8", "#ef4444"] 
        }
    ];

    let activeTab = $state("appearance");
</script>

<div class="px-6 py-12 md:px-12 max-w-5xl mx-auto h-full overflow-y-auto custom-scrollbar">
    <div class="mb-12">
        <h1 class="text-4xl font-black text-[var(--text-main)] tracking-widest uppercase mb-4">
            Configurações
        </h1>
        <div class="h-1.5 w-24 bg-[var(--music-color)] rounded-full shadow-[0_0_15px_var(--music-color)]"></div>
    </div>

    <!-- Modular Tabs -->
    <div class="flex gap-2 mb-10 bg-[var(--ui-mid)] p-1.5 rounded-2xl border border-[var(--ui-light)] w-fit overflow-x-auto no-scrollbar">
        {#each ["appearance", "audio", "network", "general"] as tab}
            <button 
                onclick={() => activeTab = tab}
                class="px-6 py-2.5 rounded-xl text-[10px] font-black uppercase tracking-[0.2em] transition-all shrink-0 {activeTab === tab ? 'bg-[var(--text-main)] text-[var(--ui-dark)] shadow-lg' : 'text-[var(--text-dim)] hover:text-[var(--text-main)] hover:bg-[var(--text-main)]/5'}"
            >
                {tab === "appearance" ? "Aparência" : tab === "audio" ? "Áudio" : tab === "network" ? "Rede" : "Geral"}
            </button>
        {/each}
    </div>

    <!-- Content Area -->
    <div class="space-y-12">
        {#if activeTab === "appearance"}
            <section class="animate-in fade-in slide-in-from-bottom-4 duration-500">
                <div class="mb-8">
                    <h2 class="text-xs font-black text-[var(--text-dim)] uppercase tracking-[0.3em] mb-2">Tema Visual</h2>
                    <p class="text-sm text-[var(--text-dim)]">Selecione o ambiente visual da sua forja.</p>
                </div>
                
                <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-6">
                    {#each themes as theme}
                        <button 
                            onclick={() => settingsStore.setTheme(theme.id)}
                            class="group relative flex flex-col items-start p-6 rounded-[2rem] border-2 transition-all duration-500 hover:scale-[1.02] active:scale-[0.98] {settingsStore.theme === theme.id ? 'bg-[var(--ui-mid)] border-[var(--music-color)] shadow-[0_0_30px_var(--music-color)]/10' : 'bg-[var(--ui-mid)] border-[var(--ui-light)] hover:border-[var(--text-dim)]/50'}"
                        >
                            {#if settingsStore.theme === theme.id}
                                <div class="absolute top-4 right-4 w-6 h-6 bg-[var(--music-color)] text-[var(--ui-dark)] rounded-full flex items-center justify-center shadow-lg">
                                    <svg class="w-4 h-4" fill="currentColor" viewBox="0 0 20 20">
                                        <path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"></path>
                                    </svg>
                                </div>
                            {/if}

                            <!-- Dynamic Color Swatches -->
                            <div class="flex gap-1.5 mb-6">
                                {#each theme.colors as color}
                                    <div class="w-8 h-8 rounded-full border border-black/10" style="background-color: {color}"></div>
                                {/each}
                            </div>

                            <div class="text-left">
                                <h3 class="text-xs font-black uppercase tracking-widest text-[var(--text-main)] mb-1">
                                    {theme.name}
                                </h3>
                                <p class="text-[10px] text-[var(--text-dim)] uppercase font-bold tracking-widest leading-relaxed">
                                    {theme.desc}
                                </p>
                            </div>
                        </button>
                    {/each}
                </div>
            </section>
        {:else}
            <section class="p-12 text-center opacity-40 bg-[var(--ui-mid)] rounded-[3rem] border border-dashed border-[var(--ui-light)]">
                <div class="w-16 h-16 rounded-full border-2 border-[var(--text-dim)] flex items-center justify-center mx-auto mb-6">
                    <svg class="w-8 h-8 text-[var(--text-dim)]" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 6V4m0 2a2 2 0 100 4m0-4a2 2 0 110 4m-6 8a2 2 0 100-4m0 4a2 2 0 110-4m0 4v2m0-6V4m6 6v10m6-2a2 2 0 100-4m0 4a2 2 0 110-4m0 4v2m0-6V4"></path>
                    </svg>
                </div>
                <h3 class="text-xs font-black uppercase tracking-[0.5em] text-[var(--text-main)]">Em Desenvolvimento</h3>
                <p class="text-[11px] mt-4 text-[var(--text-dim)] max-w-xs mx-auto leading-relaxed">As definições avançadas de áudio e rede estão a ser forjadas.</p>
            </section>
        {/if}
    </div>
</div>

<style>
    .no-scrollbar::-webkit-scrollbar {
        display: none;
    }
</style>
