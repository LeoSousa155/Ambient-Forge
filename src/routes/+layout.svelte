<script>
  import "../app.css";
  import Header from "$lib/components/Header.svelte";
  let { children } = $props();
</script>

<div
  class="flex flex-col h-screen w-screen overflow-hidden bg-[var(--ui-dark)] text-white"
>
  <Header />
  <main class="flex-1 overflow-y-auto custom-scrollbar">
    {@render children()}
  </main>
</div>
