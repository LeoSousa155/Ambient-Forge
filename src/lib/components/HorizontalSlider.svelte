<script lang="ts">
    interface Props {
        label?: string;
        value: number;
        color: string;
        onchange: (val: number) => void;
    }
    let { label, value = $bindable(), color, onchange }: Props = $props();

    let sliderTrack: HTMLDivElement;

    function handleInteraction(e: MouseEvent | TouchEvent) {
        if (!sliderTrack) return;

        const rect = sliderTrack.getBoundingClientRect();
        const clientX =
            "touches" in e
                ? (e as TouchEvent).touches[0].clientX
                : (e as MouseEvent).clientX;
        const offsetX = clientX - rect.left;

        let newValue = offsetX / rect.width;
        newValue = Math.max(0, Math.min(1, newValue));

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

<div class="flex flex-col gap-3 w-full group">
    {#if label}
        <div class="flex justify-between items-center">
            <span
                class="text-[10px] uppercase font-black tracking-widest text-[var(--text-dim)]"
                >{label}</span
            >
            <span class="text-[10px] font-bold text-white/50"
                >{Math.round(value * 100)}%</span
            >
        </div>
    {/if}

    <div
        bind:this={sliderTrack}
        onmousedown={startDrag}
        ontouchstart={startDrag}
        role="slider"
        aria-valuenow={value * 100}
        aria-valuemin="0"
        aria-valuemax="100"
        tabindex="0"
        class="relative h-4 bg-[var(--ui-mid)] border border-[var(--ui-light)] rounded-full cursor-pointer select-none"
    >
        <!-- Filling Layer -->
        <div
            class="absolute left-0 h-full rounded-full"
            style="width: {value *
                100}%; background: linear-gradient(to right, {color}44, {color}); box-shadow: 0 0 10px {color}22;"
        ></div>

        <!-- Handle -->
        <div
            class="absolute top-1/2 -translate-y-1/2 w-2 h-6 bg-white rounded-sm shadow-xl cursor-grab active:cursor-grabbing"
            style="left: calc({value *
                100}% - 4px); border-right: 2px solid {color}cc;"
        ></div>
    </div>
</div>
