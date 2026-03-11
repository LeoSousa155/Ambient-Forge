import { Store as TauriStore } from "@tauri-apps/plugin-store";
import { browser } from "$app/environment";

export type Theme = "theme-standard" | "theme-light" | "theme-dark" | "theme-dnd" | "theme-cyberpunk" | "theme-galactic";

let currentTheme = $state<Theme>("theme-standard");
let store: TauriStore | null = null;

function applyThemeToDom(theme: Theme) {
    if (browser) {
        const root = document.documentElement;
        const themes = ["theme-standard", "theme-light", "theme-dark", "theme-dnd", "theme-cyberpunk", "theme-galactic"];
        themes.forEach(t => root.classList.remove(t));
        root.classList.add(theme);
    }
}

export const settingsStore = {
    get theme() { return currentTheme; },
    
    async init() {
        if (!browser) return;
        try {
            if (!store) {
                store = await TauriStore.load("settings.json");
            }
            const savedTheme = await store.get<Theme>("theme_id");
            if (savedTheme) {
                currentTheme = savedTheme;
                applyThemeToDom(savedTheme);
            }
        } catch (error) {
            console.error("[SettingsStore] Init failed:", error);
        }
    },

    async setTheme(newTheme: Theme) {
        currentTheme = newTheme;
        applyThemeToDom(newTheme);
        if (browser) {
            try {
                if (!store) store = await TauriStore.load("settings.json");
                await store.set("theme_id", newTheme);
                await store.save();
            } catch (error) {
                console.error("[SettingsStore] Set failed:", error);
            }
        }
    }
};
