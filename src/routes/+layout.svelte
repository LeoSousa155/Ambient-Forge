<script>
  import "../app.css";
  import Header from "$lib/components/Header.svelte";
  import { settingsStore } from "$lib/stores/settingsStore.svelte";
  import { onMount } from "svelte";
  import { page } from "$app/state";

  let { children } = $props();
  let isPlayerPage = $derived(page.url.pathname.startsWith('/player'));

  onMount(() => {
    settingsStore.init();
  });
</script>

<div
  class="flex flex-col h-screen w-screen overflow-hidden bg-[var(--ui-dark)] text-[var(--text-main)]"
>
  {#if !page.url.pathname.toLowerCase().match(/^\/player/)}
    <Header />
  {/if}
  <main class="flex-1 overflow-y-auto custom-scrollbar">
    {@render children()}
  </main>
</div>
