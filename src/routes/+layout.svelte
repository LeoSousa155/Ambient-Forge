<script>
  import "../app.css";
  import Header from "$lib/components/Header.svelte";
  import { settingsStore } from "$lib/stores/settingsStore.svelte";
  import { onMount } from "svelte";

  let { children } = $props();

  onMount(() => {
    settingsStore.init();
  });
</script>

<div
  class="flex flex-col h-screen w-screen overflow-hidden bg-[var(--ui-dark)] text-[var(--text-main)]"
>
  <Header />
  <main class="flex-1 overflow-y-auto custom-scrollbar">
    {@render children()}
  </main>
</div>
