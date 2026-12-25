<script lang="ts">
  import { Check, X } from 'lucide-svelte';
  import { store } from '../lib/store.svelte';

  const rc = $derived(store.appState?.readyCheck);
  const remaining = $derived(store.readyCheckRemainingSec);
  const maxTimer = $derived(rc?.maxTimer || 12);
  const progress = $derived(Math.max(0, Math.min(1, remaining / maxTimer)));
  const response = $derived(rc?.playerResponse ?? 'None');
</script>

<main class="safe-bottom flex flex-1 flex-col justify-between px-4 pt-6 pb-8">
  <div class="t-surface t-radius-md flex flex-1 flex-col justify-between p-5">
    <div class="flex items-center justify-between border-b pb-3" style="border-color: var(--border);">
      <div class="flex items-center gap-2">
        <span
          class="h-2 w-2 rounded-full"
          style="background: {response === 'Accepted'
            ? 'var(--success)'
            : response === 'Declined'
              ? 'var(--danger)'
              : 'var(--fg-bright)'};"
        ></span>
        <span
          class="font-mono-num text-[11px] font-medium tracking-[0.08em] uppercase"
          style="color: var(--fg-bright);"
        >
          Match Found
        </span>
      </div>
      <span class="font-mono-num text-[11px]" style="color: var(--fg-dim);">READY CHECK</span>
    </div>

    <div class="py-8">
      {#if response === 'Accepted'}
        <div class="flex items-center gap-3">
          <div
            class="t-radius-sm flex h-11 w-11 items-center justify-center border"
            style="border-color: var(--success); color: var(--success);"
          >
            <Check class="h-6 w-6" />
          </div>
          <div>
            <div class="text-2xl font-medium tracking-tight" style="color: var(--fg-bright);">
              Accepted
            </div>
            <div class="text-xs" style="color: var(--fg-muted);">Waiting for other players...</div>
          </div>
        </div>
      {:else if response === 'Declined'}
        <div class="flex items-center gap-3">
          <div
            class="t-radius-sm flex h-11 w-11 items-center justify-center border"
            style="border-color: var(--danger); color: var(--danger);"
          >
            <X class="h-6 w-6" />
          </div>
          <div class="text-2xl font-medium tracking-tight" style="color: var(--danger);">
            Declined
          </div>
        </div>
      {:else}
        <div
          class="font-mono-num text-7xl font-normal tracking-tighter"
          style="color: {remaining <= 3.5 ? 'var(--danger)' : 'var(--fg-bright)'};"
        >
          {Math.ceil(remaining)}s
        </div>
        <p class="mt-2 text-sm" style="color: var(--fg-muted);">
          Accept before the timer expires.
        </p>
        <div class="mt-6 h-1 w-full overflow-hidden" style="background: var(--border);">
          <div
            class="h-full transition-[width] duration-100 ease-linear"
            style="width: {progress * 100}%; background: {remaining <= 3.5 ? 'var(--danger)' : 'var(--fg-bright)'};"
          ></div>
        </div>
      {/if}
    </div>

    <div class="space-y-2.5">
      <button
        type="button"
        disabled={response !== 'None' || store.busyAction}
        onclick={() => store.acceptReadyCheck()}
        class="t-btn-accent t-radius-sm flex h-14 w-full items-center justify-center gap-2 text-sm font-semibold transition active:scale-[0.98] disabled:opacity-40"
      >
        <Check class="h-4.5 w-4.5 stroke-[2.4]" />
        {response === 'Accepted' ? 'Accepted' : 'Accept Match'}
      </button>

      <button
        type="button"
        disabled={response !== 'None' || store.busyAction}
        onclick={() => store.declineReadyCheck()}
        class="t-surface-2 t-radius-sm flex h-11 w-full items-center justify-center gap-2 text-xs font-medium transition active:scale-[0.98] disabled:opacity-35"
        style="color: var(--fg-muted);"
      >
        <X class="h-3.5 w-3.5" />
        Decline
      </button>
    </div>
  </div>
</main>
