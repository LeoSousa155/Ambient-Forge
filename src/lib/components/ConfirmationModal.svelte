<script lang="ts">
    import { t } from "$lib/i18n.svelte";

    interface Props {
        show: boolean;
        title: string;
        message: string;
        onConfirm: () => void;
        onCancel: () => void;
    }

    let { show, title, message, onConfirm, onCancel }: Props = $props();
</script>

{#if show}
    <!-- Backdrop -->
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
        class="fixed inset-0 z-[100] flex items-center justify-center p-6 bg-black/60 backdrop-blur-sm transition-all duration-300"
        onclick={onCancel}
    >
        <!-- Modal Content -->
        <div
            class="w-full max-w-md bg-[var(--ui-mid)] border border-[var(--ui-light)] rounded-[2rem] shadow-2xl overflow-hidden transform transition-all p-10 space-y-8"
            onclick={(e) => e.stopPropagation()}
        >
            <div class="space-y-4">
                <div
                    class="w-16 h-16 bg-red-500/10 rounded-2xl flex items-center justify-center text-red-500 mb-6 mx-auto"
                >
                    <svg
                        class="w-8 h-8"
                        fill="none"
                        stroke="currentColor"
                        viewBox="0 0 24 24"
                    >
                        <path
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            stroke-width="2"
                            d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z"
                        ></path>
                    </svg>
                </div>
                <h2
                    class="text-2xl font-black text-white text-center tracking-tight"
                >
                    {title}
                </h2>
                <p
                    class="text-sm text-[var(--text-dim)] text-center leading-relaxed"
                >
                    {message}
                </p>
            </div>

            <div class="flex gap-4 pt-4">
                <button
                    onclick={onCancel}
                    class="flex-1 py-4 px-6 rounded-xl border border-[var(--ui-light)] text-xs font-black uppercase tracking-widest text-[var(--text-dim)] hover:bg-[var(--ui-light)] hover:text-white transition-all active:scale-95"
                >
                    {t.cancel}
                </button>
                <button
                    onclick={onConfirm}
                    class="flex-1 py-4 px-6 rounded-xl bg-red-500 text-xs font-black uppercase tracking-widest text-white shadow-lg shadow-red-500/20 hover:bg-red-400 transition-all active:scale-95"
                >
                    {t.remove}
                </button>
            </div>
        </div>
    </div>
{/if}
