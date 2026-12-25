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

<main
  class="flex flex-1 flex-col items-center justify-between bg-[radial-gradient(circle_at_top,rgba(200,170,110,0.16),transparent_55%)] px-5 pt-6 pb-8 safe-bottom"
>
  <div class="text-center">
    <div
      class="inline-flex items-center gap-2 rounded-full border border-[#c8aa6e]/40 bg-[#c8aa6e]/12 px-3.5 py-1 text-xs font-extrabold tracking-[0.2em] text-[#f0e6d2] uppercase"
    >
      <span class="h-2 w-2 animate-ping rounded-full bg-[#c8aa6e]"></span>
      Match Found
    </div>
    <h1 class="mt-3 text-2xl font-extrabold tracking-tight text-white">Ready Check</h1>
  </div>

  <!-- Circular Countdown Ring -->
  <div class="relative my-4 flex h-56 w-56 items-center justify-center">
    <svg class="h-full w-full -rotate-90" viewBox="0 0 210 210">
      <circle
        cx="105"
        cy="105"
        r={radius}
        stroke="rgba(255,255,255,0.08)"
        stroke-width="10"
        fill="none"
      />
      <circle
        cx="105"
        cy="105"
        r={radius}
        stroke={response === 'Accepted'
          ? '#34d399'
          : response === 'Declined'
            ? '#e84057'
            : remaining <= 3.5
              ? '#e84057'
              : '#c8aa6e'}
        stroke-width="10"
        stroke-linecap="round"
        fill="none"
        stroke-dasharray={circumference}
        stroke-dashoffset={dashOffset}
        class="transition-[stroke-dashoffset] duration-100 ease-linear"
      />
    </svg>

    <div class="absolute inset-0 flex flex-col items-center justify-center text-center">
      {#if response === 'Accepted'}
        <div
          class="flex h-14 w-14 items-center justify-center rounded-full bg-emerald-500/20 text-emerald-300"
        >
          <Check class="h-8 w-8 stroke-[3]" />
        </div>
        <span class="mt-2 text-sm font-extrabold tracking-widest text-emerald-300 uppercase">
          Accepted
        </span>
        <span class="mt-0.5 text-xs text-slate-400">Waiting for others…</span>
      {:else if response === 'Declined'}
        <div
          class="flex h-14 w-14 items-center justify-center rounded-full bg-[#e84057]/20 text-[#ff7386]"
        >
          <X class="h-8 w-8 stroke-[3]" />
        </div>
        <span class="mt-2 text-sm font-extrabold tracking-widest text-[#ff7386] uppercase">
          Declined
        </span>
      {:else}
        <span
          class="font-mono text-5xl font-black tracking-tight tabular-nums {remaining <= 3.5
            ? 'text-[#ff6479]'
            : 'text-[#f0e6d2]'}"
        >
          {Math.ceil(remaining)}
        </span>
        <span class="mt-1 text-xs font-semibold tracking-widest text-slate-400 uppercase">
          Seconds left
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
      class="flex h-16 w-full items-center justify-center gap-2.5 rounded-2xl bg-gradient-to-r from-[#0ac8b9] via-[#1fd4a6] to-[#c8aa6e] text-lg font-black tracking-[0.15em] text-[#071014] uppercase shadow-[0_10px_35px_rgba(10,200,185,0.35)] transition active:scale-[0.97] disabled:opacity-45"
    >
      <Check class="h-6 w-6 stroke-[3]" />
      {response === 'Accepted' ? 'Accepted' : 'Accept'}
    </button>

    <button
      type="button"
      disabled={response !== 'None' || store.busyAction}
      onclick={() => store.declineReadyCheck()}
      class="flex h-12 w-full items-center justify-center gap-2 rounded-2xl border border-[#e84057]/35 bg-[#e84057]/10 text-sm font-bold tracking-[0.14em] text-[#ff8796] uppercase transition active:scale-[0.98] disabled:opacity-35"
    >
      <X class="h-4 w-4 stroke-[2.5]" />
      Decline
    </button>
  </div>
</main>
