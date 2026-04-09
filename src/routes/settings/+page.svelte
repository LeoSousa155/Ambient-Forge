<script lang="ts">
    import { settingsStore, type Theme } from "$lib/stores/settingsStore.svelte";
    import { t, type Language } from "$lib/i18n.svelte";

    const languages = $derived<{ id: Language; name: string }[]>([
        { id: "pt", name: t.lang_pt },
        { id: "en", name: t.lang_en },
        { id: "es", name: t.lang_es },
        { id: "fr", name: t.lang_fr },
        { id: "de", name: t.lang_de },
        { id: "it", name: t.lang_it }
    ]);

    const themes = $derived<{ id: Theme; name: string; desc: string; colors: string[] }[]>([
        { 
            id: "theme-standard", 
            name: t.theme_industrial, 
            desc: t.theme_desc_industrial,
            colors: ["#14140f", "#fad241", "#55dcf6"] 
        },
        { 
            id: "theme-light", 
            name: t.theme_light, 
            desc: t.theme_desc_light,
            colors: ["#f8fafc", "#d97706", "#2563eb"] 
        },
        { 
            id: "theme-dark", 
            name: t.theme_dark, 
            desc: t.theme_desc_dark,
            colors: ["#000000", "#ffffff", "#a1a1aa"] 
        },
        { 
            id: "theme-dnd", 
            name: t.theme_medieval, 
            desc: t.theme_desc_medieval,
            colors: ["#1e130c", "#ffd700", "#cd7f32"] 
        },
        { 
            id: "theme-cyberpunk", 
            name: t.theme_cyberpunk, 
            desc: t.theme_desc_cyberpunk,
            colors: ["#0d0221", "#ff00ff", "#00ffff"] 
        },
        { 
            id: "theme-galactic", 
            name: t.theme_galactic, 
            desc: t.theme_desc_galactic,
            colors: ["#050a14", "#38bdf8", "#ef4444"] 
        }
    ]);
</script>

<div class="px-6 py-12 md:px-12 max-w-5xl mx-auto h-full overflow-y-auto custom-scrollbar">
    <div class="mb-12">
        <h1 class="text-4xl font-black text-[var(--text-main)] tracking-widest uppercase mb-4">
            {t.settings}
        </h1>
        <div class="h-1.5 w-24 bg-[var(--music-color)] rounded-full shadow-[0_0_15px_var(--music-color)]"></div>
    </div>

    <div class="space-y-16 pb-20">
        <!-- Language Section -->
        <section class="animate-in fade-in slide-in-from-bottom-4 duration-500">
            <div class="mb-8 p-6 bg-white/[0.02] border-l-4 border-[var(--music-color)] rounded-r-3xl flex flex-col md:flex-row md:items-center justify-between gap-6">
                <div>
                    <h2 class="text-xs font-black text-[var(--text-main)] uppercase tracking-[0.3em] mb-2">{t.language}</h2>
                    <p class="text-[11px] text-[var(--text-dim)] uppercase leading-relaxed font-bold opacity-60">{t.language}</p>
                </div>
                
                <div class="relative min-w-[200px]">
                    <select 
                        value={settingsStore.language} 
                        onchange={(e) => settingsStore.setLanguage(e.currentTarget.value as Language)}
                        class="w-full bg-[var(--ui-mid)] border border-[var(--ui-light)] text-[var(--text-main)] text-xs font-black uppercase tracking-widest px-6 py-4 rounded-xl outline-none appearance-none cursor-pointer focus:border-[var(--music-color)] transition-all"
                    >
                        {#each languages as lang}
                            <option value={lang.id}>{lang.name}</option>
                        {/each}
                    </select>
                    <div class="absolute right-4 top-1/2 -translate-y-1/2 pointer-events-none text-[var(--text-dim)]">
                        <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M19 9l-7 7-7-7"></path></svg>
                    </div>
                </div>
            </div>
        </section>

        <!-- Appearance Section -->
        <section class="animate-in fade-in slide-in-from-bottom-4 duration-500 delay-100">
            <div class="mb-8 p-6 bg-white/[0.02] border-l-4 border-[var(--music-color)] rounded-r-3xl">
                <h2 class="text-xs font-black text-[var(--text-main)] uppercase tracking-[0.3em] mb-2">{t.appearance}</h2>
                <p class="text-[11px] text-[var(--text-dim)] uppercase leading-relaxed font-bold opacity-60">{t.theme_desc_industrial}</p>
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
        
        <footer class="pt-8 border-t border-[var(--ui-light)] flex flex-col md:flex-row md:items-center justify-between gap-4 opacity-30">
            <div class="space-y-1">
                <p class="text-[9px] font-black uppercase tracking-[0.3em] text-[var(--text-main)]">Ambient Forge</p>
                <p class="text-[9px] font-bold uppercase tracking-widest text-[var(--text-dim)]">© 2026 Leonardo Sousa</p>
            </div>
            <div class="text-right">
                <p class="text-[9px] font-black uppercase tracking-[0.3em] text-[var(--text-main)]">Engine v{settingsStore.version}</p>
                <p class="text-[9px] font-bold uppercase tracking-widest text-[var(--text-dim)]">Status: Online</p>
            </div>
        </footer>
    </div>
</div>


