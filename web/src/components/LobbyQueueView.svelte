<script lang="ts">
  import { CheckCircle2, Clock, Gamepad2, Monitor, Radio, ShieldCheck, Sparkles } from 'lucide-svelte';
  import {
    findChampion,
    findSpell,
    formatMasteryPoints,
    formatRoleFull,
    formatSecondsMMSS,
  } from '../lib/ddragon';
  import { store } from '../lib/store.svelte';
  import { wakeLock } from '../lib/wakelock.svelte';
  import ChampAvatar from './ChampAvatar.svelte';
  import InstallPwaCard from './InstallPwaCard.svelte';
  import PushSetupCard from './PushSetupCard.svelte';
  import SpellIcon from './SpellIcon.svelte';

  const app = $derived(store.appState);
  const phase = $derived(
    app ? (typeof app.phase === 'string' ? app.phase : app.phase.Other) : 'None'
  );
  const localSlot = $derived(app?.champSelect?.myTeam.find((s) => s.isLocalPlayer));
  const lockedChamp = $derived(
    localSlot ? findChampion(store.championMap, localSlot.championId) : undefined
  );
  const spell1 = $derived(localSlot ? findSpell(store.spellMap, localSlot.spell1Id) : undefined);
  const spell2 = $derived(localSlot ? findSpell(store.spellMap, localSlot.spell2Id) : undefined);
  const topMasteryPreview = $derived(
    (app?.topMastery ?? []).slice(0, 8).map((m) => ({
      entry: m,
      champ: findChampion(store.championMap, m.championId),
    }))
  );
</script>

<main class="flex flex-1 flex-col justify-between gap-5 px-4 pt-5 pb-24">
  {#if !app || !app.lcuConnected}
    <!-- Waiting for LoL client -->
    <section class="my-auto flex flex-col items-center text-center">
      <div class="relative mb-6 flex h-28 w-28 items-center justify-center">
        <div
          class="animate-pulse-ring absolute inset-0 rounded-full border border-[#c8aa6e]/35"
        ></div>
        <div
          class="flex h-20 w-20 items-center justify-center rounded-full border border-[#c8aa6e]/30 bg-[#111520] text-[#c8aa6e]"
        >
          <Monitor class="h-9 w-9" />
        </div>
      </div>

      <h1 class="text-xl font-bold text-[#f0e6d2]">Waiting for League of Legends</h1>
      <p class="mt-2 max-w-xs text-sm leading-relaxed text-slate-400">
        Connected to your PC agent. Start the League Client on Windows — LockIn will attach
        automatically.
      </p>

      <div
        class="mt-6 inline-flex items-center gap-2 rounded-full border border-white/10 bg-[#111520] px-4 py-2 text-xs text-slate-300"
      >
        <span class="h-2 w-2 animate-pulse rounded-full bg-amber-400"></span>
        Scanning for LeagueClientUx.exe…
      </div>
    </section>
  {:else if phase === 'Matchmaking'}
    <!-- Active Queue -->
    <section class="my-auto flex flex-col items-center text-center">
      <div class="relative mb-6 flex h-56 w-56 items-center justify-center">
        <div
          class="animate-pulse-ring absolute inset-2 rounded-full border-2 border-[#0ac8b9]/35"
        ></div>
        <div
          class="animate-pulse-ring absolute inset-6 rounded-full border border-[#0ac8b9]/25"
          style="animation-delay: 0.7s;"
        ></div>

        <div
          class="relative flex h-44 w-44 flex-col items-center justify-center rounded-full border border-[#0ac8b9]/45 bg-gradient-to-b from-[#121c28] to-[#0c111b] shadow-[0_0_50px_rgba(10,200,185,0.16)]"
        >
          <span class="text-[11px] font-bold tracking-[0.22em] text-[#0ac8b9] uppercase">
            In Queue
          </span>
          <span class="mt-1 font-mono text-4xl font-extrabold tracking-tight text-white tabular-nums">
            {formatSecondsMMSS(store.queueElapsedSec)}
          </span>
          {#if app.queue && app.queue.estimatedQueueTime > 0}
            <span class="mt-1 flex items-center gap-1 text-xs text-slate-400 tabular-nums">
              <Clock class="h-3 w-3" />
              Est. {formatSecondsMMSS(app.queue.estimatedQueueTime)}
            </span>
          {/if}
        </div>
      </div>

      <h1 class="text-lg font-bold text-[#f0e6d2]">Finding Match…</h1>
      <p class="mt-1 max-w-xs text-sm text-slate-400">
        You can step away from your PC. LockIn will chime &amp; vibrate the moment Ready Check pops.
      </p>

      {#if wakeLock.active}
        <div
          class="mt-4 inline-flex items-center gap-1.5 rounded-full border border-[#0ac8b9]/30 bg-[#0ac8b9]/10 px-3.5 py-1.5 text-xs font-medium text-[#7ceae1]"
        >
          <ShieldCheck class="h-3.5 w-3.5" />
          Screen kept awake while queued
        </div>
      {/if}
    </section>
  {:else if phase === 'InProgress'}
    <!-- Game Started -->
    <section class="my-auto flex flex-col items-center text-center">
      <div
        class="mb-5 flex h-16 w-16 items-center justify-center rounded-2xl border border-emerald-400/35 bg-emerald-400/12 text-emerald-300"
      >
        <Gamepad2 class="h-8 w-8" />
      </div>

      <h1 class="text-2xl font-extrabold text-[#f0e6d2]">Match Starting!</h1>
      <p class="mt-1.5 max-w-xs text-sm text-slate-400">
        Time to head back to your PC. Good luck on the Rift!
      </p>

      {#if lockedChamp}
        <div
          class="mt-6 flex w-full max-w-xs items-center gap-3.5 rounded-2xl border border-[#c8aa6e]/30 bg-[#111520] p-3.5 text-left"
        >
          <ChampAvatar champion={lockedChamp} version={store.ddragonVersion} size="lg" ring="gold" />
          <div class="min-w-0 flex-1">
            <div class="text-xs font-semibold tracking-wider text-[#c8aa6e] uppercase">
              {formatRoleFull(localSlot?.assignedPosition || '')}
            </div>
            <div class="truncate text-lg font-bold text-white">{lockedChamp.name}</div>
            <div class="mt-1.5 flex items-center gap-1.5">
              <SpellIcon spell={spell1} version={store.ddragonVersion} keyLabel="D" size="sm" />
              <SpellIcon spell={spell2} version={store.ddragonVersion} keyLabel="F" size="sm" />
            </div>
          </div>
        </div>
      {/if}
    </section>
  {:else}
    <!-- Lobby / Idle -->
    <section class="space-y-4">
      <div
        class="rounded-3xl border border-white/[0.08] bg-gradient-to-br from-[#141a29] to-[#0e121c] p-5 shadow-xl"
      >
        <div class="flex items-center justify-between">
          <div class="flex items-center gap-2 text-xs font-bold tracking-wider text-[#0ac8b9] uppercase">
            <Radio class="h-3.5 w-3.5" />
            {phase === 'Lobby' ? 'In Lobby' : phase === 'EndOfGame' ? 'Post-Game' : 'Client Ready'}
          </div>
          <span
            class="inline-flex items-center gap-1 rounded-full bg-emerald-500/15 px-2.5 py-0.5 text-[11px] font-semibold text-emerald-300"
          >
            <CheckCircle2 class="h-3 w-3" />
            Synced
          </span>
        </div>

        <h1 class="mt-3 text-xl font-bold text-[#f0e6d2]">
          {app.summonerName || 'Summoner Connected'}
        </h1>
        <p class="mt-1 text-sm text-slate-400">
          Start matchmaking on your PC and LockIn will automatically wake up for Ready Check and
          Champ Select.
        </p>
      </div>

      <!-- Top Mastery Preview -->
      {#if app.topMastery.length > 0}
        <div class="rounded-2xl border border-white/[0.07] bg-[#111520] p-4">
          <div class="mb-3 flex items-center justify-between">
            <span class="flex items-center gap-1.5 text-xs font-bold tracking-wider text-slate-300 uppercase">
              <Sparkles class="h-3.5 w-3.5 text-[#c8aa6e]" />
              Pinned Top Mastery
            </span>
            <span class="text-[11px] text-slate-500">Quick-pick in Champ Select</span>
          </div>

          <div class="no-scrollbar flex gap-2.5 overflow-x-auto pb-1">
            {#each topMasteryPreview as item (item.entry.championId)}
              <div class="flex w-14 shrink-0 flex-col items-center gap-1">
                <ChampAvatar champion={item.champ} version={store.ddragonVersion} size="md" />
                <span class="w-full truncate text-center text-[11px] font-medium text-slate-200">
                  {item.champ?.name ?? `#${item.entry.championId}`}
                </span>
                <span class="text-[10px] font-semibold text-[#c8aa6e]">
                  {formatMasteryPoints(item.entry.championPoints)}
                </span>
              </div>
            {/each}
          </div>
        </div>
      {/if}
    </section>
  {/if}

  <!-- Flash D/F Preference + Push Setup Card -->
  {#if app?.lcuConnected}
    <div class="space-y-3">
      <section
        class="flex items-center justify-between rounded-2xl border border-white/[0.08] bg-[#111520] px-4 py-3"
      >
        <div>
          <div class="text-xs font-bold tracking-wider text-slate-300 uppercase">Flash Key</div>
          <div class="text-[11px] text-slate-400">Remembered for 1-tap spell swaps</div>
        </div>

        <div class="flex rounded-xl border border-white/10 bg-[#090b10] p-1">
          <button
            type="button"
            onclick={() => store.setFlashKey('D')}
            class="min-w-12 rounded-lg px-3.5 py-1.5 text-xs font-extrabold transition {store.flashKey ===
            'D'
              ? 'bg-[#c8aa6e] text-[#090b10] shadow'
              : 'text-slate-400 hover:text-slate-200'}"
          >
            D
          </button>
          <button
            type="button"
            onclick={() => store.setFlashKey('F')}
            class="min-w-12 rounded-lg px-3.5 py-1.5 text-xs font-extrabold transition {store.flashKey ===
            'F'
              ? 'bg-[#c8aa6e] text-[#090b10] shadow'
              : 'text-slate-400 hover:text-slate-200'}"
          >
            F
          </button>
        </div>
      </section>

      <InstallPwaCard />
      <PushSetupCard />
    </div>
  {:else}
    <InstallPwaCard />
  {/if}
</main>
