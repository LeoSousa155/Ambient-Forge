<script lang="ts">
    import { page } from "$app/state";

    const navItems = [
        { label: "Dashboard", path: "/", icon: "dashboard" },
        { label: "Cenários", path: "/scenarios", icon: "scenarios" },
        { label: "Músicas", path: "/musics", icon: "musics" },
        { label: "SFX", path: "/sound-vault", icon: "vault" },
        { label: "Configurações", path: "/settings", icon: "settings" },
    ];
</script>

<header
    class="h-20 bg-[var(--ui-mid)] border-b border-[var(--ui-light)] flex items-center px-10 shrink-0"
>
    <div class="mr-12">
        <h1 class="text-2xl font-black tracking-tighter text-white">
            AMBIENT <span class="text-[var(--music-color)]">FORGE</span>
        </h1>
    </div>

    <nav class="flex-1 flex items-center gap-6">
        {#each navItems as item}
            <a
                href={item.path}
                class="px-5 py-2 rounded-xl transition-all duration-300 text-sm font-bold uppercase tracking-widest {page
                    .url.pathname === item.path
                    ? 'bg-[var(--ui-light)] text-[var(--music-color)] shadow-lg shadow-black/20'
                    : 'text-[var(--text-dim)] hover:text-white hover:bg-[var(--ui-light)]/50'}"
            >
                {item.label}
            </a>
        {/each}
    </nav>

    <div
        class="text-[10px] text-[var(--text-dim)] font-black uppercase tracking-[0.3em] pl-6 border-l border-[var(--ui-light)]"
    >
        Engine <span class="text-white">v0.1.0</span>
    </div>
</header>
