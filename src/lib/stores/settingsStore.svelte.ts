import { Store as TauriStore } from "@tauri-apps/plugin-store";
import { browser } from "$app/environment";
import type { Language } from "$lib/i18n.svelte";

export type Theme = "theme-standard" | "theme-light" | "theme-dark" | "theme-dnd" | "theme-cyberpunk" | "theme-galactic";

let currentTheme = $state<Theme>("theme-standard");
let currentLanguage = $state<Language>("en");
let fadeDuration = $state<number>(3.0);
let highQualityAudio = $state<boolean>(true);
let lowLatencyMode = $state<boolean>(true);
let masterVolumeLimit = $state<number>(1.0);
let broadcastQuality = $state<"standard" | "high">("standard");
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
    version: "1.1.3",
    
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

            const savedLang = await store.get<Language>("language");
            if (savedLang) currentLanguage = savedLang;
            
            const savedFade = await store.get<number>("fade_duration");
            if (savedFade !== undefined && savedFade !== null) fadeDuration = savedFade;
            
            const savedHq = await store.get<boolean>("high_quality_audio");
            if (savedHq !== undefined && savedHq !== null) highQualityAudio = savedHq;
            
            const savedLat = await store.get<boolean>("low_latency_mode");
            if (savedLat !== undefined && savedLat !== null) lowLatencyMode = savedLat;

            const savedMasterVol = await store.get<number>("master_volume_limit");
            if (savedMasterVol !== undefined && savedMasterVol !== null) masterVolumeLimit = savedMasterVol;

            const savedQuality = await store.get<"standard" | "high">("broadcast_quality");
            if (savedQuality) broadcastQuality = savedQuality;
            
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
    },

    get language() { return currentLanguage; },
    async setLanguage(newLang: Language) {
        currentLanguage = newLang;
        if (browser) {
            try {
                if (!store) store = await TauriStore.load("settings.json");
                await store.set("language", newLang);
                await store.save();
            } catch (error) {
                console.error("[SettingsStore] Set language failed:", error);
            }
        }
    },
    
    get fadeDuration() { return fadeDuration; },
    async setFadeDuration(val: number) {
        fadeDuration = val;
        if (browser && store) {
            await store.set("fade_duration", val);
            await store.save();
        }
    },
    
    get highQualityAudio() { return highQualityAudio; },
    async setHighQualityAudio(val: boolean) {
        highQualityAudio = val;
        if (browser && store) {
            await store.set("high_quality_audio", val);
            await store.save();
        }
    },
    
    get lowLatencyMode() { return lowLatencyMode; },
    async setLowLatencyMode(val: boolean) {
        lowLatencyMode = val;
        if (browser && store) {
            await store.set("low_latency_mode", val);
            await store.save();
        }
    },

    get masterVolumeLimit() { return masterVolumeLimit; },
    async setMasterVolumeLimit(val: number) {
        masterVolumeLimit = val;
        if (browser && store) {
            await store.set("master_volume_limit", val);
            await store.save();
        }
    },

    get broadcastQuality() { return broadcastQuality; },
    async setBroadcastQuality(val: "standard" | "high") {
        broadcastQuality = val;
        if (browser && store) {
            await store.set("broadcast_quality", val);
            await store.save();
        }
    }
};
