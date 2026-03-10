<script lang="ts">
    import { onMount } from "svelte";
    import { Store } from "@tauri-apps/plugin-store";

    interface Track {
        id: string;
        name: string;
        path: string;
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

    onMount(async () => {
        try {
            store = await Store.load("tracks.json", {
                autoSave: true,
                defaults: { tracks: [] },
            });
            const savedTracks = await store.get<Track[]>("tracks");
            if (savedTracks) tracks = savedTracks;

            scenariosStore = await Store.load("scenarios.json", {
                autoSave: true,
                defaults: { scenarios: [] },
            });
            const savedScenarios =
                await scenariosStore.get<Scenario[]>("scenarios");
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
    }

    function removeScenario(id: string) {
        scenarios = scenarios.filter((s) => s.id !== id);
        updateScenario();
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
</script>

<div class="p-10 space-y-12 bg-transparent pb-20 max-w-6xl mx-auto text-white">
    <header
        class="flex items-end justify-between border-b border-[var(--ui-light)] pb-10"
    >
        <div>
            <h1 class="text-4xl font-black tracking-tight">
                Gestão de <span class="text-[var(--music-color)]">Cenários</span
                >
            </h1>
            <p
                class="text-[11px] font-black uppercase tracking-[0.4em] text-[var(--text-dim)] mt-2"
            >
                Agrupe várias trilhas para cada cena
            </p>
        </div>
        <button
            onclick={addScenario}
            class="bg-[var(--music-color)] hover:bg-[#ffe066] active:scale-95 text-[var(--ui-dark)] font-black uppercase text-[11px] tracking-widest px-8 py-4 rounded-xl transition-all shadow-lg flex items-center gap-2"
            >Criar Cenário</button
        >
    </header>

    <section class="grid gap-8">
        {#each scenarios as scenario (scenario.id)}
            <div
                class="bg-[var(--ui-mid)] border border-[var(--ui-light)] p-8 rounded-3xl space-y-10 group transition-all duration-300 hover:border-[var(--ui-light)]/80"
            >
                <div class="flex items-center justify-between">
                    <input
                        type="text"
                        bind:value={scenario.name}
                        onchange={updateScenario}
                        class="bg-transparent border-none text-2xl font-black focus:ring-1 focus:ring-[var(--music-color)]/30 rounded px-2 -ml-2 transition-all outline-none w-full"
                    />
                    <button
                        onclick={() => removeScenario(scenario.id)}
                        class="text-[var(--text-dim)] hover:text-red-400 p-2 transition-colors"
                        title="Remover cenário"
                        ><svg
                            class="w-6 h-6"
                            fill="none"
                            stroke="currentColor"
                            viewBox="0 0 24 24"
                            ><path
                                stroke-linecap="round"
                                stroke-linejoin="round"
                                stroke-width="2"
                                d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16"
                            ></path></svg
                        ></button
                    >
                </div>

                <div class="grid grid-cols-1 md:grid-cols-3 gap-10">
                    <!-- Music Column -->
                    <div class="space-y-4">
                        <label
                            for="music-select-{scenario.id}"
                            class="text-[10px] font-black uppercase tracking-widest text-[var(--music-color)] opacity-70"
                            >Músicas</label
                        >
                        <div class="space-y-2 max-h-48 overflow-y-auto pr-2">
                            {#each scenario.musicIds as mid}
                                <div
                                    class="flex items-center justify-between bg-[var(--ui-dark)] p-3 rounded-xl border border-[var(--ui-light)]"
                                >
                                    <span
                                        class="text-xs font-bold truncate pr-2"
                                        >{tracks.find((t) => t.id === mid)
                                            ?.name || "Desconhecido"}</span
                                    >
                                    <button
                                        onclick={() =>
                                            removeTrackFromScenario(
                                                scenario,
                                                "music",
                                                mid,
                                            )}
                                        class="text-red-400/50 hover:text-red-400 transition-colors"
                                        title="Remover trilha"
                                        ><svg
                                            class="w-4 h-4"
                                            fill="currentColor"
                                            viewBox="0 0 24 24"
                                            ><path
                                                d="M19 6.41L17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z"
                                            ></path></svg
                                        ></button
                                    >
                                </div>
                            {/each}
                        </div>
                        <select
                            id="music-select-{scenario.id}"
                            onchange={(e) =>
                                addTrackToScenario(
                                    scenario,
                                    "music",
                                    e.currentTarget.value,
                                )}
                            class="w-full bg-[var(--ui-dark)] border-2 border-dashed border-[var(--ui-light)] rounded-xl px-4 py-2 text-[11px] font-bold text-[var(--text-dim)] outline-none cursor-pointer hover:border-[var(--music-color)]/30 transition-colors"
                        >
                            <option value="">+ Adicionar Música</option>
                            {#each tracks as track}
                                <option value={track.id}>{track.name}</option>
                            {/each}
                        </select>
                    </div>

                    <!-- Ambient Column -->
                    <div class="space-y-4">
                        <label
                            for="ambient-select-{scenario.id}"
                            class="text-[10px] font-black uppercase tracking-widest text-[var(--ambient-color)] opacity-70"
                            >Ambiência</label
                        >
                        <div class="space-y-2 max-h-48 overflow-y-auto pr-2">
                            {#each scenario.ambientIds as aid}
                                <div
                                    class="flex items-center justify-between bg-[var(--ui-dark)] p-3 rounded-xl border border-[var(--ui-light)]"
                                >
                                    <span
                                        class="text-xs font-bold truncate pr-2"
                                        >{tracks.find((t) => t.id === aid)
                                            ?.name || "Desconhecido"}</span
                                    >
                                    <button
                                        onclick={() =>
                                            removeTrackFromScenario(
                                                scenario,
                                                "ambient",
                                                aid,
                                            )}
                                        class="text-red-400/50 hover:text-red-400 transition-colors"
                                        title="Remover trilha"
                                        ><svg
                                            class="w-4 h-4"
                                            fill="currentColor"
                                            viewBox="0 0 24 24"
                                            ><path
                                                d="M19 6.41L17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z"
                                            ></path></svg
                                        ></button
                                    >
                                </div>
                            {/each}
                        </div>
                        <select
                            id="ambient-select-{scenario.id}"
                            onchange={(e) =>
                                addTrackToScenario(
                                    scenario,
                                    "ambient",
                                    e.currentTarget.value,
                                )}
                            class="w-full bg-[var(--ui-dark)] border-2 border-dashed border-[var(--ui-light)] rounded-xl px-4 py-2 text-[11px] font-bold text-[var(--text-dim)] outline-none cursor-pointer hover:border-[var(--ambient-color)]/30 transition-colors"
                        >
                            <option value="">+ Adicionar Ambiência</option>
                            {#each tracks as track}
                                <option value={track.id}>{track.name}</option>
                            {/each}
                        </select>
                    </div>

                    <!-- SFX Column -->
                    <div class="space-y-4">
                        <label
                            for="sfx-select-{scenario.id}"
                            class="text-[10px] font-black uppercase tracking-widest text-[var(--sfx-color)] opacity-70"
                            >Efeitos (SFX)</label
                        >
                        <div class="space-y-2 max-h-48 overflow-y-auto pr-2">
                            {#each scenario.sfxIds as sid}
                                <div
                                    class="flex items-center justify-between bg-[var(--ui-dark)] p-3 rounded-xl border border-[var(--ui-light)]"
                                >
                                    <span
                                        class="text-xs font-bold truncate pr-2"
                                        >{tracks.find((t) => t.id === sid)
                                            ?.name || "Desconhecido"}</span
                                    >
                                    <button
                                        onclick={() =>
                                            removeTrackFromScenario(
                                                scenario,
                                                "sfx",
                                                sid,
                                            )}
                                        class="text-red-400/50 hover:text-red-400 transition-colors"
                                        title="Remover trilha"
                                        ><svg
                                            class="w-4 h-4"
                                            fill="currentColor"
                                            viewBox="0 0 24 24"
                                            ><path
                                                d="M19 6.41L17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z"
                                            ></path></svg
                                        ></button
                                    >
                                </div>
                            {/each}
                        </div>
                        <select
                            id="sfx-select-{scenario.id}"
                            onchange={(e) =>
                                addTrackToScenario(
                                    scenario,
                                    "sfx",
                                    e.currentTarget.value,
                                )}
                            class="w-full bg-[var(--ui-dark)] border-2 border-dashed border-[var(--ui-light)] rounded-xl px-4 py-2 text-[11px] font-bold text-[var(--text-dim)] outline-none cursor-pointer hover:border-[var(--sfx-color)]/30 transition-colors"
                        >
                            <option value="">+ Adicionar SFX</option>
                            {#each tracks as track}
                                <option value={track.id}>{track.name}</option>
                            {/each}
                        </select>
                    </div>
                </div>
            </div>
        {/each}

        {#if scenarios.length === 0}
            <div
                class="py-40 flex flex-col items-center justify-center border-2 border-dashed border-[var(--ui-light)] rounded-3xl opacity-20"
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
                    Crie o seu primeiro cenário
                </p>
            </div>
        {/if}
    </section>
</div>
