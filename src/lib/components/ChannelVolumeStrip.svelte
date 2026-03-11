<script lang="ts">
    interface Props {
        label: string;
        value: number;
        color: string;
        cap?: number; // Visual limit from master
        onchange: (val: number) => void;
    }
    let {
        label,
        value = $bindable(),
        color,
        cap = 1.0,
        onchange,
    }: Props = $props();

    let sliderTrack: HTMLDivElement;

    function handleInteraction(e: MouseEvent | TouchEvent) {
        if (!sliderTrack) return;

        const rect = sliderTrack.getBoundingClientRect();
        const clientY = "touches" in e ? e.touches[0].clientY : e.clientY;
        const offsetY = clientY - rect.top;

        // Calculate 0..1 from bottom (volume is usually 0 at bottom, 1 at top)
        let newValue = 1 - offsetY / rect.height;
        newValue = Math.max(0, Math.min(1.0, newValue));

        value = newValue;
        onchange(value);
    }

    let isDragging = false;

    function startDrag(e: MouseEvent | TouchEvent) {
        isDragging = true;
        document.body.classList.add("dragging");
        handleInteraction(e);

        window.addEventListener("mousemove", onMouseMove);
        window.addEventListener("mouseup", onMouseUp);
        window.addEventListener("touchmove", onMouseMove);
        window.addEventListener("touchend", onMouseUp);
    }

    function onMouseMove(e: MouseEvent | TouchEvent) {
        if (isDragging) handleInteraction(e);
    }

    function onMouseUp() {
        isDragging = false;
        document.body.classList.remove("dragging");
        window.removeEventListener("mousemove", onMouseMove);
        window.removeEventListener("mouseup", onMouseUp);
        window.removeEventListener("touchmove", onMouseMove);
        window.removeEventListener("touchend", onMouseUp);
    }
</script>

<div class="flex flex-col items-center gap-6 h-full py-4 group">
    <!-- Value Indicator -->
    <span
        class="text-[10px] font-black text-[var(--text-dim)] group-hover:text-[var(--text-main)] transition-colors"
        >{Math.round(value * 100)}%</span
    >

    <!-- Slider Track -->
    <div
        bind:this={sliderTrack}
        onmousedown={startDrag}
        ontouchstart={startDrag}
        role="slider"
        aria-valuenow={value * 100}
        aria-valuemin="0"
        aria-valuemax="100"
        aria-label="{label} volume"
        tabindex="0"
        title="Arraste para ajustar o volume de {label}"
        class="relative w-8 bg-[var(--ui-mid)] border border-[var(--ui-light)] rounded-2xl flex-1 cursor-pointer overflow-visible select-none hover:border-[var(--text-dim)]/50"
    >
        <!-- Background/Base layer -->
        <div class="absolute inset-0 bg-[var(--ui-dark)]/20 rounded-2xl"></div>

        <!-- Effective Volume Layer (Clamped by Master) -->
        <div
            class="absolute bottom-0 w-full rounded-2xl shadow-inner transition-all duration-300 z-10"
            style="height: {Math.min(value, cap) *
                100}%; background: linear-gradient(to top, color-mix(in srgb, {color}, transparent 20%), {color}); box-shadow: 0 0 20px color-mix(in srgb, {color}, transparent 60%);"
        ></div>

        <!-- Cap Indicator (Dashed line) -->
        {#if cap < 1.0}
            <div 
                class="absolute left-0 right-0 h-px border-b border-dashed border-[var(--text-main)]/60 z-20 pointer-events-none"
                style="bottom: {cap * 100}%"
            ></div>
        {/if}

        <!-- The Handle (The Fader Cap) -->
        <div
            class="absolute w-[calc(100%+8px)] -left-1 h-6 bg-[var(--text-main)] rounded-md shadow-2xl flex flex-col items-center justify-center gap-0.5 cursor-grab active:cursor-grabbing hover:scale-110 z-10 transition-transform duration-75"
            style="bottom: calc({value *
                100}% - 12px); border-bottom: 3px solid {color};"
        >
            <!-- Fader Lines -->
            <div class="w-4 h-0.5 bg-[var(--ui-dark)]/40 rounded-full"></div>
            <div class="w-4 h-0.5 bg-[var(--ui-dark)]/40 rounded-full"></div>
            <div class="w-4 h-0.5 bg-[var(--ui-dark)]/40 rounded-full"></div>
        </div>
    </div>

    <!-- Label -->
    <span
        class="text-[10px] uppercase font-bold tracking-[0.2em] text-[var(--text-dim)]"
        >{label}</span
    >
</div>

<style>
    /* Prevent selection during drag */
    :global(body.dragging) {
        cursor: grabbing !important;
        user-select: none;
    }
</style>
