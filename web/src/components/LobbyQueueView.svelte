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
  import { theme } from '../lib/theme.svelte';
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

<main class="flex flex-1 flex-col justify-between gap-4 px-4 pt-4 pb-24">
  {#if !app || !app.lcuConnected}
    <!-- Waiting for LoL client -->
    <section class="my-auto flex flex-col items-center text-center">
      <div class="relative mb-5 flex h-24 w-24 items-center justify-center">
        <div
          class="animate-pulse-ring t-radius-md absolute inset-0 border"
          style="border-color: color-mix(in srgb, var(--accent) 40%, transparent);"
        ></div>
        <div
          class="t-surface t-radius-md flex h-18 w-18 items-center justify-center"
          style="color: var(--accent);"
        >
          <Monitor class="h-8 w-8" />
        </div>
      </div>

      <h1 class="text-lg font-bold" style="color: var(--fg-bright);">
        Waiting for League of Legends
      </h1>
      <p class="mt-2 max-w-xs text-xs leading-relaxed" style="color: var(--fg-muted);">
        Connected to PC agent. Start the League Client on Windows — LockIn attaches automatically.
      </p>

      <div
        class="t-surface t-radius-pill mt-5 inline-flex items-center gap-2 px-3.5 py-1.5 text-[11px]"
        style="color: var(--fg-muted);"
      >
        <span
          class="h-1.5 w-1.5 animate-pulse rounded-full"
          style="background: var(--warning);"
        ></span>
        scanning: LeagueClientUx.exe
      </div>
    </section>
  {:else if phase === 'Matchmaking'}
    <!-- Active Queue -->
    <section class="my-auto flex flex-col items-center text-center">
      <div class="relative mb-5 flex h-52 w-52 items-center justify-center">
        <div
          class="animate-pulse-ring absolute inset-2 rounded-full border"
          style="border-color: color-mix(in srgb, var(--info) 45%, transparent);"
        ></div>
        <div
          class="animate-pulse-ring absolute inset-6 rounded-full border"
          style="border-color: color-mix(in srgb, var(--info) 25%, transparent); animation-delay: 0.7s;"
        ></div>

        <div
          class="t-surface relative flex h-42 w-42 flex-col items-center justify-center rounded-full"
          style="border-color: color-mix(in srgb, var(--info) 55%, transparent);"
        >
          <span
            class="text-[10px] font-bold tracking-[0.2em] uppercase"
            style="color: var(--info);"
          >
            in_queue
          </span>
          <span
            class="mt-1 text-4xl font-extrabold tracking-tight tabular-nums"
            style="color: var(--fg-bright);"
          >
            {formatSecondsMMSS(store.queueElapsedSec)}
          </span>
          {#if app.queue && app.queue.estimatedQueueTime > 0}
            <span
              class="mt-1 flex items-center gap-1 text-[11px] tabular-nums"
              style="color: var(--fg-muted);"
            >
              <Clock class="h-3 w-3" />
              est {formatSecondsMMSS(app.queue.estimatedQueueTime)}
            </span>
          {/if}
        </div>
      </div>

      <h1 class="text-base font-bold" style="color: var(--fg-bright);">Finding Match...</h1>
      <p class="mt-1 max-w-xs text-xs leading-relaxed" style="color: var(--fg-muted);">
        Step away from your PC. LockIn alerts the instant Ready Check pops.
      </p>

      {#if wakeLock.active}
        <div
          class="t-radius-pill mt-4 inline-flex items-center gap-1.5 border px-3 py-1 text-[11px] font-semibold"
          style="border-color: color-mix(in srgb, var(--info) 35%, transparent); background: color-mix(in srgb, var(--info) 10%, transparent); color: var(--info);"
        >
          <ShieldCheck class="h-3.5 w-3.5" />
          wake_lock: active
        </div>
      {/if}
    </section>
  {:else if phase === 'InProgress'}
    <!-- Game Started -->
    <section class="my-auto flex flex-col items-center text-center">
      <div
        class="t-radius-md mb-4 flex h-14 w-14 items-center justify-center border"
        style="border-color: color-mix(in srgb, var(--success) 45%, transparent); background: color-mix(in srgb, var(--success) 12%, transparent); color: var(--success);"
      >
        <Gamepad2 class="h-7 w-7" />
      </div>

      <h1 class="text-xl font-extrabold" style="color: var(--fg-bright);">Match Starting</h1>
      <p class="mt-1 max-w-xs text-xs" style="color: var(--fg-muted);">
        Head back to your PC. Good luck on the Rift.
      </p>

      {#if lockedChamp}
        <div
          class="t-surface t-radius-lg mt-5 flex w-full max-w-xs items-center gap-3.5 p-3.5 text-left"
          style="border-color: color-mix(in srgb, var(--accent) 45%, transparent);"
        >
          <ChampAvatar champion={lockedChamp} version={store.ddragonVersion} size="lg" ring="gold" />
          <div class="min-w-0 flex-1">
            <div
              class="text-[11px] font-bold tracking-wider uppercase"
              style="color: var(--accent);"
            >
              {formatRoleFull(localSlot?.assignedPosition || '')}
            </div>
            <div class="truncate text-base font-bold" style="color: var(--fg-bright);">
              {lockedChamp.name}
            </div>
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
    <section class="space-y-3">
      <div class="t-surface t-radius-lg p-4">
        <div class="flex items-center justify-between">
          <div
            class="flex items-center gap-1.5 text-[11px] font-bold tracking-wider uppercase"
            style="color: var(--info);"
          >
            <Radio class="h-3.5 w-3.5" />
            {phase === 'Lobby' ? 'in_lobby' : phase === 'EndOfGame' ? 'post_game' : 'client_ready'}
          </div>
          <span
            class="t-radius-pill inline-flex items-center gap-1 px-2 py-0.5 text-[10px] font-bold uppercase"
            style="background: color-mix(in srgb, var(--success) 14%, transparent); color: var(--success);"
          >
            <CheckCircle2 class="h-3 w-3" />
            synced
          </span>
        </div>

        <h1 class="mt-2.5 text-lg font-bold" style="color: var(--fg-bright);">
          {app.summonerName || 'Summoner Connected'}
        </h1>
        <p class="mt-1 text-xs leading-relaxed" style="color: var(--fg-muted);">
          Start matchmaking on your PC — LockIn wakes up automatically for Ready Check and Champ
          Select.
        </p>
      </div>

      <!-- Top Mastery Preview -->
      {#if app.topMastery.length > 0}
        <div class="t-surface t-radius-lg p-3.5">
          <div class="mb-2.5 flex items-center justify-between">
            <span
              class="flex items-center gap-1.5 text-[11px] font-bold tracking-wider uppercase"
              style="color: var(--fg-bright);"
            >
              <Sparkles class="h-3.5 w-3.5" style="color: var(--accent);" />
              Top Mastery
            </span>
            <span class="text-[10px]" style="color: var(--fg-dim);">quick-pick</span>
          </div>

          <div class="no-scrollbar flex gap-2.5 overflow-x-auto pb-1">
            {#each topMasteryPreview as item (item.entry.championId)}
              <div class="flex w-14 shrink-0 flex-col items-center gap-1">
                <ChampAvatar champion={item.champ} version={store.ddragonVersion} size="md" />
                <span
                  class="w-full truncate text-center text-[10px] font-medium"
                  style="color: var(--fg);"
                >
                  {item.champ?.name ?? `#${item.entry.championId}`}
                </span>
                <span class="text-[10px] font-bold" style="color: var(--accent);">
                  {formatMasteryPoints(item.entry.championPoints)}
                </span>
              </div>
            {/each}
          </div>
        </div>
      {/if}
    </section>
  {/if}

  <!-- Preferences + PWA & Push Setup -->
  <div class="space-y-2.5">
    {#if app?.lcuConnected}
      <section class="t-surface t-radius-md flex items-center justify-between px-3.5 py-2.5">
        <div>
          <div class="text-[11px] font-bold tracking-wider uppercase" style="color: var(--fg-bright);">
            Flash Key
          </div>
          <div class="text-[10px]" style="color: var(--fg-muted);">1-tap spell swap preference</div>
        </div>

        <div
          class="t-radius-sm flex border p-0.5"
          style="border-color: var(--border); background: var(--bg);"
        >
          <button
            type="button"
            onclick={() => store.setFlashKey('D')}
            class="t-radius-sm min-w-10 px-3 py-1 text-xs font-extrabold transition"
            style={store.flashKey === 'D'
              ? 'background: var(--accent); color: var(--accent-fg);'
              : 'color: var(--fg-muted);'}
          >
            D
          </button>
          <button
            type="button"
            onclick={() => store.setFlashKey('F')}
            class="t-radius-sm min-w-10 px-3 py-1 text-xs font-extrabold transition"
            style={store.flashKey === 'F'
              ? 'background: var(--accent); color: var(--accent-fg);'
              : 'color: var(--fg-muted);'}
          >
            F
          </button>
        </div>
      </section>
    {/if}

    <!-- Theme Switcher Card (OpenCode default vs Hextech) -->
    <section class="t-surface t-radius-md flex items-center justify-between px-3.5 py-2.5">
      <div>
        <div class="text-[11px] font-bold tracking-wider uppercase" style="color: var(--fg-bright);">
          Theme
        </div>
        <div class="text-[10px]" style="color: var(--fg-muted);">OpenCode (default) / Hextech</div>
      </div>

      <div
        class="t-radius-sm flex border p-0.5"
        style="border-color: var(--border); background: var(--bg);"
      >
        <button
          type="button"
          onclick={() => theme.set('opencode')}
          class="t-radius-sm px-2.5 py-1 text-[11px] font-bold transition"
          style={theme.current === 'opencode'
            ? 'background: var(--accent); color: var(--accent-fg);'
            : 'color: var(--fg-muted);'}
        >
          OpenCode
        </button>
        <button
          type="button"
          onclick={() => theme.set('hextech')}
          class="t-radius-sm px-2.5 py-1 text-[11px] font-bold transition"
          style={theme.current === 'hextech'
            ? 'background: var(--accent); color: var(--accent-fg);'
            : 'color: var(--fg-muted);'}
        >
          Hextech
        </button>
      </div>
    </section>

    <InstallPwaCard />
    {#if app?.lcuConnected}
      <PushSetupCard />
    {/if}
  </div>
</main>
