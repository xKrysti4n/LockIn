<script lang="ts">
  import { Check, X } from 'lucide-svelte';
  import { store } from '../lib/store.svelte';

  const rc = $derived(store.appState?.readyCheck);
  const remaining = $derived(store.readyCheckRemainingSec);
  const maxTimer = $derived(rc?.maxTimer || 12);
  const progress = $derived(Math.max(0, Math.min(1, remaining / maxTimer)));
  const response = $derived(rc?.playerResponse ?? 'None');

  const radius = 92;
  const circumference = 2 * Math.PI * radius;
  const dashOffset = $derived(circumference * (1 - progress));
</script>

<main class="safe-bottom flex flex-1 flex-col items-center justify-between px-5 pt-6 pb-8">
  <div class="text-center">
    <div
      class="t-radius-pill inline-flex items-center gap-2 border px-3 py-1 text-[11px] font-bold tracking-[0.18em] uppercase"
      style="border-color: color-mix(in srgb, var(--accent) 45%, transparent); background: color-mix(in srgb, var(--accent) 12%, transparent); color: var(--accent);"
    >
      <span
        class="h-1.5 w-1.5 animate-ping rounded-full"
        style="background: var(--accent);"
      ></span>
      match_found
    </div>
    <h1 class="mt-3 text-2xl font-extrabold tracking-tight" style="color: var(--fg-bright);">
      Ready Check
    </h1>
  </div>

  <!-- Circular Countdown Ring -->
  <div class="relative my-4 flex h-56 w-56 items-center justify-center">
    <svg class="h-full w-full -rotate-90" viewBox="0 0 210 210">
      <circle
        cx="105"
        cy="105"
        r={radius}
        stroke="var(--border)"
        stroke-width="8"
        fill="none"
      />
      <circle
        cx="105"
        cy="105"
        r={radius}
        stroke={response === 'Accepted'
          ? 'var(--success)'
          : response === 'Declined'
            ? 'var(--danger)'
            : remaining <= 3.5
              ? 'var(--danger)'
              : 'var(--accent)'}
        stroke-width="8"
        stroke-linecap="butt"
        fill="none"
        stroke-dasharray={circumference}
        stroke-dashoffset={dashOffset}
        class="transition-[stroke-dashoffset] duration-100 ease-linear"
      />
    </svg>

    <div class="absolute inset-0 flex flex-col items-center justify-center text-center">
      {#if response === 'Accepted'}
        <div
          class="t-radius-md flex h-12 w-12 items-center justify-center border"
          style="border-color: var(--success); background: color-mix(in srgb, var(--success) 15%, transparent); color: var(--success);"
        >
          <Check class="h-7 w-7 stroke-[2.8]" />
        </div>
        <span
          class="mt-2 text-xs font-extrabold tracking-widest uppercase"
          style="color: var(--success);"
        >
          Accepted
        </span>
        <span class="mt-0.5 text-[11px]" style="color: var(--fg-muted);">
          waiting for players...
        </span>
      {:else if response === 'Declined'}
        <div
          class="t-radius-md flex h-12 w-12 items-center justify-center border"
          style="border-color: var(--danger); background: color-mix(in srgb, var(--danger) 15%, transparent); color: var(--danger);"
        >
          <X class="h-7 w-7 stroke-[2.8]" />
        </div>
        <span
          class="mt-2 text-xs font-extrabold tracking-widest uppercase"
          style="color: var(--danger);"
        >
          Declined
        </span>
      {:else}
        <span
          class="text-5xl font-black tracking-tight tabular-nums"
          style="color: {remaining <= 3.5 ? 'var(--danger)' : 'var(--fg-bright)'};"
        >
          {Math.ceil(remaining)}
        </span>
        <span
          class="mt-1 text-[11px] font-semibold tracking-widest uppercase"
          style="color: var(--fg-muted);"
        >
          sec left
        </span>
      {/if}
    </div>
  </div>

  <!-- One-Handed Thumb Action Zone -->
  <div class="w-full max-w-sm space-y-2.5">
    <button
      type="button"
      disabled={response !== 'None' || store.busyAction}
      onclick={() => store.acceptReadyCheck()}
      class="t-radius-md t-btn-success flex h-15 w-full items-center justify-center gap-2.5 text-base font-extrabold tracking-[0.14em] uppercase transition active:scale-[0.98] disabled:opacity-45"
    >
      <Check class="h-5 w-5 stroke-[3]" />
      {response === 'Accepted' ? 'Accepted' : 'Accept Match'}
    </button>

    <button
      type="button"
      disabled={response !== 'None' || store.busyAction}
      onclick={() => store.declineReadyCheck()}
      class="t-radius-md flex h-12 w-full items-center justify-center gap-2 border text-xs font-bold tracking-[0.14em] uppercase transition active:scale-[0.98] disabled:opacity-35"
      style="border-color: color-mix(in srgb, var(--danger) 45%, transparent); background: color-mix(in srgb, var(--danger) 10%, transparent); color: var(--danger);"
    >
      <X class="h-4 w-4 stroke-[2.5]" />
      Decline
    </button>
  </div>
</main>
