<script lang="ts">
    import { page } from "$app/state";
    import { onNavigate } from "$app/navigation";
    import { t } from "$lib/i18n.svelte";
    import { settingsStore } from "$lib/stores/settingsStore.svelte";

    const navItems = $derived([
        { label: t.player, path: "/", icon: "dashboard" },
        { label: t.campaigns, path: "/campaigns", icon: "campaigns" },
        { label: t.scenarios, path: "/scenarios", icon: "scenarios" },
        { label: t.musics, path: "/musics", icon: "musics" },
        { label: t.settings, path: "/settings", icon: "settings" },
    ]);

    let isMenuOpen = $state(false);

    onNavigate(() => {
        isMenuOpen = false;
    });
</script>

<header
    class="h-20 bg-[var(--ui-mid)] border-b border-[var(--ui-light)] flex items-center px-6 md:px-10 shrink-0 z-[110] relative"
>
    <!-- Mobile Toggle -->
    <button
        onclick={() => (isMenuOpen = !isMenuOpen)}
        class="lg:hidden p-2 text-[var(--text-dim)] hover:text-[var(--text-main)] transition-colors mr-4"
        aria-label="Menu"
    >
        {#if isMenuOpen}
            <svg
                class="w-6 h-6"
                fill="none"
                stroke="currentColor"
                viewBox="0 0 24 24"
            >
                <path
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    stroke-width="2"
                    d="M6 18L18 6M6 6l12 12"
                ></path>
            </svg>
        {:else}
            <svg
                class="w-6 h-6"
                fill="none"
                stroke="currentColor"
                viewBox="0 0 24 24"
            >
                <path
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    stroke-width="2"
                    d="M4 6h16M4 12h16M4 18h16"
                ></path>
            </svg>
        {/if}
    </button>

    <div class="flex items-center gap-3 mr-6 md:mr-12">
        <img
            src="/icon.svg"
            alt="Logo"
            class="w-8 h-8 md:w-10 md:h-10 drop-shadow-[0_0_8px_rgba(255,224,102,0.3)] shrink-0"
        />
        <h1
            class="text-xl md:text-2xl font-black tracking-tighter text-[var(--text-main)]"
        >
            AMBIENT <span class="text-[var(--music-color)]">FORGE</span>
        </h1>
    </div>

    <!-- Desktop Nav -->
    <nav class="hidden lg:flex flex-1 items-center gap-6">
        {#each navItems as item}
            <a
                href={item.path}
                class="px-5 py-2 rounded-xl transition-all duration-300 text-sm font-bold uppercase tracking-widest shrink-0 {page
                    .url.pathname === item.path
                    ? 'bg-[var(--ui-light)] text-[var(--music-color)] shadow-lg shadow-black/20'
                    : 'text-[var(--text-dim)] hover:text-[var(--text-main)] hover:bg-[var(--ui-light)]/50'}"
            >
                {item.label}
            </a>
        {/each}
    </nav>

    <div
        class="hidden sm:block text-[10px] text-[var(--text-dim)] font-black uppercase tracking-[0.3em] pl-6 border-l border-[var(--ui-light)]"
    >
        Engine <span class="text-[var(--text-main)]">v{settingsStore.version}</span>
    </div>

    <!-- Mobile Drawer Overlay -->
    {#if isMenuOpen}
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div
            onclick={() => (isMenuOpen = false)}
            class="fixed inset-0 bg-black/60 backdrop-blur-sm z-[100] lg:hidden"
        ></div>
    {/if}

    <!-- Mobile Drawer Content -->
    <div
        class="fixed top-20 left-0 bottom-0 w-72 bg-[var(--ui-mid)] border-r border-[var(--ui-light)] z-[110] transform {isMenuOpen
            ? 'translate-x-0'
            : '-translate-x-full'} transition-transform duration-300 ease-in-out lg:hidden"
    >
        <nav class="flex flex-col p-6 gap-2">
            {#each navItems as item}
                <a
                    href={item.path}
                    class="px-6 py-4 rounded-xl transition-all duration-300 text-sm font-bold uppercase tracking-widest {page
                        .url.pathname === item.path
                        ? 'bg-[var(--ui-light)] text-[var(--music-color)]'
                        : 'text-[var(--text-dim)] hover:text-[var(--text-main)] hover:bg-[var(--ui-light)]/50'}"
                >
                    {item.label}
                </a>
            {/each}
            <div class="mt-10 pt-6 border-t border-[var(--ui-light)] space-y-4">
                <div
                    class="px-6 text-[10px] text-[var(--text-dim)] font-black uppercase tracking-[0.3em]"
                >
                    {t.active_session}
                </div>
                <div
                    class="px-6 py-4 bg-[var(--ui-dark)]/50 rounded-xl border border-[var(--ui-light)]/30"
                >
                    <p
                        class="text-[10px] font-bold text-[var(--text-dim)] uppercase tracking-widest mb-1"
                    >
                        {t.app_version}
                    </p>
                    <p class="text-xs font-black text-[var(--text-main)]">
                        v{settingsStore.version} (Ambient-Forge)
                    </p>
                </div>
            </div>
        </nav>
    </div>
</header>
