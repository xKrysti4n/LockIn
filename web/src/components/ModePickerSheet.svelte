<script lang="ts">
  import { Check, Swords, Users, X } from 'lucide-svelte';
  import { store } from '../lib/store.svelte';

  interface Props {
    open: boolean;
    activeQueueId?: number;
    onclose: () => void;
  }

  let { open, activeQueueId = 0, onclose }: Props = $props();

  const queues = $derived(store.appState?.availableQueues ?? []);

  function pickMode(queueId: number) {
    store.createLobby(queueId);
    onclose();
  }
</script>

{#if open}
  <div class="fixed inset-0 z-50 flex flex-col justify-end bg-black/75 backdrop-blur-xs">
    <button
      type="button"
      aria-label="Close game modes"
      onclick={onclose}
      class="flex-1 cursor-default"
    ></button>

    <div
      class="safe-bottom t-radius-lg max-h-[80dvh] overflow-y-auto border-t px-4 pt-4 shadow-2xl"
      style="border-color: var(--border-strong); background: var(--surface);"
    >
      <div class="mb-3.5 flex items-center justify-between">
        <div>
          <h2 class="text-sm font-bold tracking-wider uppercase" style="color: var(--fg-bright);">
            select_game_mode
          </h2>
          <p class="text-[11px]" style="color: var(--fg-muted);">
            Create or switch your League lobby
          </p>
        </div>
        <button
          type="button"
          onclick={onclose}
          class="t-surface-2 t-radius-sm flex h-8.5 w-8.5 items-center justify-center"
          style="color: var(--fg-muted);"
        >
          <X class="h-4 w-4" />
        </button>
      </div>

      <div class="grid grid-cols-2 gap-2 pb-2">
        {#each queues as q (q.id)}
          <button
            type="button"
            onclick={() => pickMode(q.id)}
            class="t-radius-md flex flex-col justify-between gap-2 border p-3 text-left transition active:scale-[0.98]"
            style={q.id === activeQueueId
              ? 'border-color: var(--accent); background: color-mix(in srgb, var(--accent) 10%, var(--bg));'
              : 'border-color: var(--border); background: var(--bg);'}
          >
            <div class="flex items-start justify-between gap-1">
              <span class="text-xs font-bold" style="color: var(--fg-bright);">{q.name}</span>
              {#if q.id === activeQueueId}
                <Check class="h-3.5 w-3.5 shrink-0" style="color: var(--accent);" />
              {:else}
                <Swords class="h-3.5 w-3.5 shrink-0" style="color: var(--fg-dim);" />
              {/if}
            </div>

            <div class="flex items-center justify-between text-[10px]" style="color: var(--fg-muted);">
              <span class="truncate">{q.mapName}</span>
              <span class="inline-flex shrink-0 items-center gap-0.5">
                <Users class="h-2.5 w-2.5" />
                {q.maxPartySize}
              </span>
            </div>
          </button>
        {/each}
      </div>
    </div>
  </div>
{/if}
