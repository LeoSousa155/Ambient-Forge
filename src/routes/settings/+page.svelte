<script lang="ts">
    import { settingsStore, type Theme } from "$lib/stores/settingsStore.svelte";

    const themes: { id: Theme; name: string; desc: string; colors: string[] }[] = [
        // ... (themes keep same as before)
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
</script>

<div class="px-6 py-12 md:px-12 max-w-5xl mx-auto h-full overflow-y-auto custom-scrollbar">
    <div class="mb-12">
        <h1 class="text-4xl font-black text-[var(--text-main)] tracking-widest uppercase mb-4">
            Forja de Configuração
        </h1>
        <div class="h-1.5 w-24 bg-[var(--music-color)] rounded-full shadow-[0_0_15px_var(--music-color)]"></div>
    </div>

    <!-- Consolidate everything in one clean scrollable view -->
    <div class="space-y-16 pb-20">
        <!-- Appearance Section -->
        <section class="animate-in fade-in slide-in-from-bottom-4 duration-500">
            <div class="mb-8 p-6 bg-white/[0.02] border-l-4 border-[var(--music-color)] rounded-r-3xl">
                <h2 class="text-xs font-black text-[var(--text-main)] uppercase tracking-[0.3em] mb-2">Aparência do Santuário</h2>
                <p class="text-[11px] text-[var(--text-dim)] uppercase leading-relaxed font-bold opacity-60">Escolha a atmosfera visual da sua mesa de jogo.</p>
            </div>
            
            <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-6">
                {#each themes as theme}
                    <button 
                        onclick={() => settingsStore.setTheme(theme.id)}
                        class="group relative flex flex-col items-start p-8 rounded-[2.5rem] border-2 transition-all duration-500 hover:scale-[1.02] active:scale-[0.98] {settingsStore.theme === theme.id ? 'bg-[var(--ui-mid)] border-[var(--music-color)] shadow-[0_0_40px_var(--music-color)]/10' : 'bg-[var(--ui-mid)] border-[var(--ui-light)] hover:border-[var(--text-dim)]/30'}"
                    >
                        {#if settingsStore.theme === theme.id}
                            <div class="absolute top-6 right-6 w-8 h-8 bg-[var(--music-color)] text-[var(--ui-dark)] rounded-full flex items-center justify-center shadow-lg animate-in zoom-in duration-300">
                                <svg class="w-5 h-5" fill="currentColor" viewBox="0 0 20 20">
                                    <path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"></path>
                                </svg>
                            </div>
                        {/if}

                        <div class="flex gap-2 mb-8">
                            {#each theme.colors as color}
                                <div class="w-10 h-10 rounded-full border-2 border-black/10 shadow-inner" style="background-color: {color}"></div>
                            {/each}
                        </div>

                        <div class="text-left">
                            <h3 class="text-sm font-black uppercase tracking-widest text-[var(--text-main)] mb-1">
                                {theme.name}
                            </h3>
                            <p class="text-[10px] text-[var(--text-dim)] font-bold tracking-widest opacity-40">
                                {theme.desc}
                            </p>
                        </div>
                    </button>
                {/each}
            </div>
        </section>
    </div>
</div>


