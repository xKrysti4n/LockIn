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
  const ringColor = $derived(
    response === 'Accepted'
      ? 'var(--success)'
      : response === 'Declined'
        ? 'var(--danger)'
        : remaining <= 3.5
          ? 'var(--danger)'
          : 'var(--accent)'
  );
</script>

<main class="safe-bottom flex flex-1 flex-col items-center justify-between px-5 pt-8 pb-8">
  <div class="text-center">
    <div
      class="inline-flex items-center gap-2 rounded-full border px-3.5 py-1.5 text-xs font-bold tracking-wide"
      style="border-color: color-mix(in srgb, {ringColor} 45%, transparent); background: color-mix(in srgb, {ringColor} 12%, transparent); color: {ringColor};"
    >
      <span
        class="h-2 w-2 animate-ping rounded-full"
        style="background: {ringColor};"
      ></span>
      Match Found
    </div>
    <h1 class="mt-3 text-3xl font-extrabold tracking-tight" style="color: var(--fg-bright);">
      Ready Check
    </h1>
    <p class="mt-1 text-xs" style="color: var(--fg-muted);">
      Tap Accept before the countdown ends
    </p>
  </div>

  <!-- Glowing Circular Countdown Ring -->
  <div class="relative my-4 flex h-60 w-60 items-center justify-center">
    <div
      class="pointer-events-none absolute inset-4 rounded-full opacity-25 blur-2xl transition-colors duration-300"
      style="background: {ringColor};"
    ></div>

    <svg class="relative h-full w-full -rotate-90" viewBox="0 0 210 210">
      <circle
        cx="105"
        cy="105"
        r={radius}
        stroke="rgba(255,255,255,0.08)"
        stroke-width="9"
        fill="none"
      />
      <circle
        cx="105"
        cy="105"
        r={radius}
        stroke={ringColor}
        stroke-width="9"
        stroke-linecap="round"
        fill="none"
        stroke-dasharray={circumference}
        stroke-dashoffset={dashOffset}
        style="filter: drop-shadow(0 0 10px {ringColor});"
        class="transition-[stroke-dashoffset] duration-100 ease-linear"
      />
    </svg>

    <div class="absolute inset-0 flex flex-col items-center justify-center text-center">
      {#if response === 'Accepted'}
        <div
          class="flex h-14 w-14 items-center justify-center rounded-2xl border"
          style="border-color: color-mix(in srgb, var(--success) 50%, transparent); background: color-mix(in srgb, var(--success) 16%, transparent); color: var(--success);"
        >
          <Check class="h-8 w-8 stroke-[2.8]" />
        </div>
        <span class="mt-2.5 text-sm font-extrabold" style="color: var(--success);">
          Accepted
        </span>
        <span class="mt-0.5 text-xs" style="color: var(--fg-muted);">
          Waiting for players...
        </span>
      {:else if response === 'Declined'}
        <div
          class="flex h-14 w-14 items-center justify-center rounded-2xl border"
          style="border-color: color-mix(in srgb, var(--danger) 50%, transparent); background: color-mix(in srgb, var(--danger) 16%, transparent); color: var(--danger);"
        >
          <X class="h-8 w-8 stroke-[2.8]" />
        </div>
        <span class="mt-2.5 text-sm font-extrabold" style="color: var(--danger);">
          Declined
        </span>
      {:else}
        <span
          class="font-mono-num text-6xl font-extrabold tracking-tight"
          style="color: {remaining <= 3.5 ? 'var(--danger)' : 'var(--fg-bright)'};"
        >
          {Math.ceil(remaining)}
        </span>
        <span class="mt-1 text-xs font-semibold" style="color: var(--fg-muted);">
          seconds left
        </span>
      {/if}
    </div>
  </div>

  <!-- One-Handed Thumb Action Zone -->
  <div class="w-full max-w-sm space-y-3">
    <button
      type="button"
      disabled={response !== 'None' || store.busyAction}
      onclick={() => store.acceptReadyCheck()}
      class="t-btn-success flex h-15 w-full items-center justify-center gap-2.5 rounded-2xl text-base font-extrabold tracking-wide transition active:scale-[0.98] disabled:opacity-45"
    >
      <Check class="h-5 w-5 stroke-[3]" />
      {response === 'Accepted' ? 'Match Accepted' : 'Accept Match'}
    </button>

    <button
      type="button"
      disabled={response !== 'None' || store.busyAction}
      onclick={() => store.declineReadyCheck()}
      class="flex h-12 w-full items-center justify-center gap-2 rounded-2xl border text-xs font-bold tracking-wide transition active:scale-[0.98] disabled:opacity-35"
      style="border-color: color-mix(in srgb, var(--danger) 40%, transparent); background: color-mix(in srgb, var(--danger) 10%, transparent); color: var(--danger);"
    >
      <X class="h-4 w-4 stroke-[2.5]" />
      Decline
    </button>
  </div>
</main>
