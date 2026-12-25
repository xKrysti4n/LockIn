<script lang="ts">
  import {
    ArrowLeftRight,
    Ban,
    Check,
    ChevronDown,
    ChevronUp,
    Dices,
    Lock,
    Search,
    Sparkles,
    Swords,
    X,
  } from 'lucide-svelte';
  import {
    findChampion,
    findSpell,
    formatMasteryPoints,
    formatRole,
    formatRoleFull,
  } from '../lib/ddragon';
  import { store } from '../lib/store.svelte';
  import ChampAvatar from './ChampAvatar.svelte';
  import RoleIcon from './RoleIcon.svelte';
  import RuneCardsPanel from './RuneCardsPanel.svelte';
  import SkinCarousel from './SkinCarousel.svelte';
  import SpellIcon from './SpellIcon.svelte';
  import SpellsSheet from './SpellsSheet.svelte';

  let searchQuery = $state('');
  let roleFilter = $state<string>('All');
  let teamsExpanded = $state(false);
  let spellsOpen = $state(false);
  let loadoutOpen = $state(false);
  let selectedLocalChampId = $state<number>(0);

  const cs = $derived(store.appState?.champSelect);
  const isAram = $derived(Boolean(cs?.benchEnabled));
  const localSlot = $derived(cs?.myTeam.find((s) => s.isLocalPlayer));
  const localAction = $derived(cs?.localAction ?? null);
  const tradeByCell = $derived(new Map((cs?.trades ?? []).map((t) => [t.cellId, t])));
  const incomingTrade = $derived(
    (cs?.trades ?? []).find((t) => t.state === 'RECEIVED') ?? null
  );
  const incomingTradeSlot = $derived(
    incomingTrade ? (cs?.myTeam.find((s) => s.cellId === incomingTrade.cellId) ?? null) : null
  );
  const ARAM_SPELL_ORDER = [4, 32, 13, 21, 7, 3, 6, 14, 1];
  const quickSpells = $derived.by(() => {
    const all = store.catalog?.spells ?? [];
    if (isAram) {
      return all
        .filter((s) => ARAM_SPELL_ORDER.includes(s.id))
        .sort((a, b) => ARAM_SPELL_ORDER.indexOf(a.id) - ARAM_SPELL_ORDER.indexOf(b.id));
    }
    return all.filter((s) => s.id !== 32 && s.id !== 13).slice(0, 10);
  });
  const isBanTurn = $derived(
    !isAram && Boolean(localAction && localAction.type === 'ban' && !localAction.completed)
  );
  const isPickTurn = $derived(
    !isAram && Boolean(localAction && localAction.type === 'pick' && !localAction.completed)
  );
  const isMyTurnNow = $derived(
    !isAram && Boolean(localAction && localAction.isInProgress && !localAction.completed)
  );
  const isFinalization = $derived(
    isAram ||
      cs?.phase === 'FINALIZATION' ||
      cs?.phase === 'GAME_STARTING' ||
      (!isBanTurn && !isPickTurn && Boolean(localSlot?.hasLockedIn))
  );

  $effect(() => {
    if (localAction && localAction.championId > 0) {
      selectedLocalChampId = localAction.championId;
    } else if (isFinalization && localSlot && localSlot.championId > 0) {
      selectedLocalChampId = localSlot.championId;
    }
  });

  let lastActionId = $state<number | null>(null);
  $effect(() => {
    const id = localAction?.id ?? null;
    if (id !== lastActionId) {
      lastActionId = id;
      selectedLocalChampId = localAction?.championId ?? 0;
      searchQuery = '';
      loadoutOpen = false;
    }
  });

  const remainingSec = $derived(store.champSelectRemainingSec);
  const totalSec = $derived(Math.max(1, (cs?.timer.totalTimeInPhase || 30_000) / 1000));
  const timerPct = $derived(Math.max(0, Math.min(100, (remainingSec / totalSec) * 100)));

  const bannedSet = $derived.by(() => {
    const set = new Set<number>();
    if (!cs) return set;
    for (const id of cs.myBans) if (id > 0) set.add(id);
    for (const id of cs.theirBans) if (id > 0) set.add(id);
    return set;
  });

  const pickedSet = $derived.by(() => {
    const set = new Set<number>();
    if (!cs) return set;
    for (const slot of [...cs.myTeam, ...cs.theirTeam]) {
      if (slot.championId > 0 && !slot.isLocalPlayer) {
        set.add(slot.championId);
      }
    }
    return set;
  });

  const pickableSet = $derived.by(() => {
    if (!cs || cs.pickableChampionIds.length === 0) return null;
    return new Set(cs.pickableChampionIds);
  });

  const tags = ['All', 'Fighter', 'Mage', 'Assassin', 'Marksman', 'Support', 'Tank'];

  const filteredChampions = $derived.by(() => {
    const all = store.catalog?.champions ?? [];
    const q = searchQuery.trim().toLowerCase();
    return all.filter((c) => {
      if (!isBanTurn && pickableSet && !pickableSet.has(c.id)) {
        return false;
      }
      if (roleFilter !== 'All' && !c.tags.includes(roleFilter)) {
        return false;
      }
      if (q && !c.name.toLowerCase().includes(q) && !c.key.toLowerCase().includes(q)) {
        return false;
      }
      return true;
    });
  });

  const topMasteryChamps = $derived.by(() => {
    const mastery = store.appState?.topMastery ?? [];
    return mastery
      .map((m) => ({ entry: m, champ: findChampion(store.championMap, m.championId) }))
      .filter((x): x is { entry: (typeof mastery)[number]; champ: NonNullable<typeof x.champ> } =>
        Boolean(x.champ)
      );
  });

  const hoveredChampion = $derived(findChampion(store.championMap, selectedLocalChampId));
  const activeChampId = $derived(
    localSlot && localSlot.championId > 0
      ? localSlot.championId
      : !isBanTurn
        ? selectedLocalChampId
        : 0
  );
  const activeChampion = $derived(findChampion(store.championMap, activeChampId));
  const equippedSkin = $derived(
    cs?.availableSkins.find((s) => s.id === localSlot?.selectedSkinId) ??
      cs?.availableSkins[0] ??
      null
  );
  const spell1 = $derived(localSlot ? findSpell(store.spellMap, localSlot.spell1Id) : undefined);
  const spell2 = $derived(localSlot ? findSpell(store.spellMap, localSlot.spell2Id) : undefined);

  const phaseBanner = $derived.by(() => {
    if (isAram) return { label: 'ARAM · HOWLING ABYSS', colorVar: 'var(--info)' };
    if (isFinalization) return { label: 'FINALIZATION', colorVar: 'var(--success)' };
    if (isBanTurn && isMyTurnNow) return { label: 'BAN A CHAMPION', colorVar: 'var(--danger)' };
    if (isPickTurn && isMyTurnNow) return { label: 'YOUR TURN TO PICK', colorVar: 'var(--accent)' };
    if (cs?.phase === 'PLANNING') return { label: 'DECLARE INTENT', colorVar: 'var(--info)' };
    return { label: 'WAITING FOR TURN', colorVar: 'var(--info)' };
  });

  function isUnavailable(champId: number): boolean {
    if (bannedSet.has(champId)) return true;
    if (!isBanTurn && pickedSet.has(champId)) return true;
    return false;
  }

  function handleSelectChamp(champId: number) {
    if (isUnavailable(champId)) return;
    selectedLocalChampId = champId;
    store.hoverChampion(champId);
  }

  function handleLockIn() {
    if (selectedLocalChampId <= 0 || !isMyTurnNow) return;
    store.lockChampion(selectedLocalChampId);
  }
</script>

{#if cs}
  <div class="flex flex-1 flex-col">
    <!-- Phase & Timer Strip -->
    <section
      class="border-b px-4 pt-3 pb-2.5"
      style="border-color: var(--border); background: var(--surface);"
    >
      <div class="flex items-center justify-between gap-2">
        <div class="flex items-center gap-1.5">
          <span
            class="t-radius-sm px-2 py-0.5 text-[11px] font-extrabold tracking-wider uppercase"
            style="background: color-mix(in srgb, {phaseBanner.colorVar} 16%, transparent); color: {phaseBanner.colorVar};"
          >
            {phaseBanner.label}
          </span>

          {#if cs.assignedPosition}
            <span
              class="t-radius-sm inline-flex items-center gap-1 border px-1.5 py-0.5 text-[11px] font-bold"
              style="border-color: var(--border-strong); background: var(--bg); color: var(--fg);"
              title={formatRoleFull(cs.assignedPosition)}
            >
              <RoleIcon role={cs.assignedPosition} class="h-3.5 w-3.5" />
            </span>
          {/if}
        </div>

        <div class="flex items-center gap-2">
          {#if !isFinalization && activeChampId > 0}
            <button
              type="button"
              onclick={() => (loadoutOpen = true)}
              class="t-radius-sm inline-flex items-center gap-1 border px-2 py-1 text-[11px] font-bold active:scale-95"
              style="border-color: color-mix(in srgb, var(--accent) 45%, transparent); background: color-mix(in srgb, var(--accent) 12%, transparent); color: var(--accent);"
            >
              <Sparkles class="h-3 w-3" />
              Runes
            </button>
          {/if}

          <span
            class="text-2xl font-black leading-none tabular-nums"
            style="color: {remainingSec <= 6 ? 'var(--danger)' : 'var(--fg-bright)'};"
          >
            {cs.timer.isInfinite ? '∞' : Math.ceil(remainingSec)}
          </span>
        </div>
      </div>

      <!-- Thin animated countdown bar -->
      <div class="mt-2 h-1 w-full overflow-hidden" style="background: var(--border);">
        <div
          class="h-full transition-[width] duration-100 ease-linear"
          style="width: {timerPct}%; background: {phaseBanner.colorVar};"
        ></div>
      </div>

      <!-- Compact Teams + Bans Drawer Toggle -->
      <div class="mt-2.5 flex items-center justify-between gap-2">
        <button
          type="button"
          onclick={() => (teamsExpanded = !teamsExpanded)}
          class="t-radius-md flex flex-1 items-center justify-between border px-2 py-1.5 text-left transition active:scale-[0.99]"
          style="border-color: var(--border); background: var(--bg);"
        >
          <div class="flex items-center gap-1">
            {#each cs.myTeam as slot (slot.cellId)}
              <ChampAvatar
                champion={findChampion(
                  store.championMap,
                  slot.championId || slot.championPickIntent
                )}
                version={store.ddragonVersion}
                size="xs"
                dimmed={!slot.hasLockedIn && slot.championId === 0}
                ring={slot.isLocalPlayer ? 'gold' : slot.isActingNow ? 'hextech' : 'none'}
              />
            {/each}
          </div>

          <div
            class="flex items-center gap-1 px-1.5 text-[10px] font-bold"
            style="color: var(--fg-dim);"
          >
            <Swords class="h-3 w-3" />
            {#if teamsExpanded}
              <ChevronUp class="h-3.5 w-3.5" />
            {:else}
              <ChevronDown class="h-3.5 w-3.5" />
            {/if}
          </div>

          <div class="flex items-center gap-1">
            {#each cs.theirTeam as slot (slot.cellId)}
              <ChampAvatar
                champion={findChampion(store.championMap, slot.championId)}
                version={store.ddragonVersion}
                size="xs"
                ring={slot.isActingNow ? 'crimson' : 'none'}
              />
            {/each}
          </div>
        </button>

        <!-- Quick Summoner Spells button -->
        <button
          type="button"
          onclick={() => (spellsOpen = true)}
          title="Change Summoner Spells"
          class="t-radius-md flex shrink-0 items-center gap-1 border p-1 transition active:scale-95"
          style="border-color: var(--border-strong); background: var(--bg);"
        >
          <SpellIcon spell={spell1} version={store.ddragonVersion} keyLabel="D" size="sm" />
          <SpellIcon spell={spell2} version={store.ddragonVersion} keyLabel="F" size="sm" />
        </button>
      </div>

      <!-- Expanded Teams & Bans Details -->
      {#if teamsExpanded}
        <div
          class="t-radius-md mt-2.5 space-y-2.5 border p-3"
          style="border-color: var(--border); background: var(--bg);"
        >
          <div class="grid {cs.theirTeam.length > 0 ? 'grid-cols-2' : 'grid-cols-1'} gap-3">
            <div class="space-y-1.5">
              <div
                class="text-[10px] font-bold tracking-wider uppercase"
                style="color: var(--info);"
              >
                Ally Team
              </div>
              {#each cs.myTeam as slot (slot.cellId)}
                <div
                  class="t-radius-sm flex items-center gap-2 px-1.5 py-1"
                  style={slot.isLocalPlayer
                    ? 'background: color-mix(in srgb, var(--accent) 12%, transparent); box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--accent) 40%, transparent);'
                    : ''}
                >
                  <ChampAvatar
                    champion={findChampion(
                      store.championMap,
                      slot.championId || slot.championPickIntent
                    )}
                    version={store.ddragonVersion}
                    size="xs"
                    dimmed={!slot.hasLockedIn && slot.championId === 0}
                  />
                  <div class="min-w-0 flex-1">
                    <div class="truncate text-[11px] font-semibold" style="color: var(--fg-bright);">
                      {slot.isLocalPlayer ? 'You' : slot.summonerName}
                    </div>
                    <div class="truncate text-[10px]" style="color: var(--fg-muted);">
                      {#if slot.assignedPosition}{formatRole(slot.assignedPosition)} · {/if}{findChampion(
                        store.championMap,
                        slot.championId || slot.championPickIntent
                      )?.name ?? (slot.isActingNow ? 'picking...' : '-')}
                    </div>
                  </div>
                  {#if !slot.isLocalPlayer && tradeByCell.get(slot.cellId)?.state === 'AVAILABLE'}
                    <button
                      type="button"
                      onclick={() => {
                        const t = tradeByCell.get(slot.cellId);
                        if (t) {
                          store.requestTrade(
                            t.id,
                            findChampion(store.championMap, slot.championId)?.name ?? 'ally'
                          );
                        }
                      }}
                      title="Request champion swap"
                      class="t-surface-2 t-radius-sm inline-flex shrink-0 items-center gap-1 px-2 py-1 text-[10px] font-bold active:scale-95"
                      style="color: var(--accent);"
                    >
                      <ArrowLeftRight class="h-3 w-3" />
                      Swap
                    </button>
                  {:else if !slot.isLocalPlayer && tradeByCell.get(slot.cellId)?.state === 'SENT'}
                    <button
                      type="button"
                      onclick={() => {
                        const t = tradeByCell.get(slot.cellId);
                        if (t) store.declineTrade(t.id);
                      }}
                      class="t-surface-2 t-radius-sm shrink-0 px-2 py-1 text-[10px] font-bold"
                      style="color: var(--fg-muted);"
                    >
                      Cancel
                    </button>
                  {/if}
                </div>
              {/each}
            </div>

            {#if cs.theirTeam.length > 0}
              <div class="space-y-1.5">
                <div
                  class="text-right text-[10px] font-bold tracking-wider uppercase"
                  style="color: var(--danger);"
                >
                  Enemy Team
                </div>
                {#each cs.theirTeam as slot (slot.cellId)}
                  <div class="flex flex-row-reverse items-center gap-2 px-1.5 py-1">
                    <ChampAvatar
                      champion={findChampion(store.championMap, slot.championId)}
                      version={store.ddragonVersion}
                      size="xs"
                    />
                    <div class="min-w-0 flex-1 text-right">
                      <div class="truncate text-[11px] font-semibold" style="color: var(--fg);">
                        {slot.summonerName}
                      </div>
                      <div class="truncate text-[10px]" style="color: var(--fg-muted);">
                        {findChampion(store.championMap, slot.championId)?.name ??
                          (slot.isActingNow ? 'picking...' : '-')} · {formatRole(slot.assignedPosition)}
                      </div>
                    </div>
                  </div>
                {/each}
              </div>
            {/if}
          </div>

          {#if cs.myBans.length > 0 || cs.theirBans.length > 0}
            <div
              class="flex items-center justify-between border-t pt-2"
              style="border-color: var(--border);"
            >
              <div class="flex items-center gap-1">
                {#each cs.myBans as id, i (`mb-${id}-${i}`)}
                  <ChampAvatar
                    champion={findChampion(store.championMap, id)}
                    version={store.ddragonVersion}
                    size="xs"
                    banned
                  />
                {/each}
              </div>
              <span
                class="text-[10px] font-bold tracking-widest uppercase"
                style="color: var(--fg-dim);"
              >
                bans
              </span>
              <div class="flex items-center gap-1">
                {#each cs.theirBans as id, i (`tb-${id}-${i}`)}
                  <ChampAvatar
                    champion={findChampion(store.championMap, id)}
                    version={store.ddragonVersion}
                    size="xs"
                    banned
                  />
                {/each}
              </div>
            </div>
          {/if}
        </div>
      {/if}
    </section>

    {#if isFinalization}
      <!-- FINALIZATION / ARAM VIEW -->
      <main class="flex flex-1 flex-col gap-3.5 px-4 pt-4 pb-24">
        {#if incomingTrade}
          <!-- Incoming Champion Swap Request -->
          <div
            class="t-radius-md flex items-center justify-between gap-2.5 border px-3 py-2.5"
            style="border-color: var(--accent); background: color-mix(in srgb, var(--accent) 12%, var(--surface));"
          >
            <div class="flex min-w-0 items-center gap-2.5">
              <ChampAvatar
                champion={findChampion(store.championMap, incomingTradeSlot?.championId ?? 0)}
                version={store.ddragonVersion}
                size="sm"
                ring="gold"
              />
              <div class="min-w-0">
                <div
                  class="text-[10px] font-bold tracking-wider uppercase"
                  style="color: var(--accent);"
                >
                  Swap Request
                </div>
                <div class="truncate text-xs font-semibold" style="color: var(--fg-bright);">
                  {incomingTradeSlot?.summonerName ?? 'Ally'} · {findChampion(
                    store.championMap,
                    incomingTradeSlot?.championId ?? 0
                  )?.name ?? 'Champion'}
                </div>
              </div>
            </div>
            <div class="flex shrink-0 items-center gap-1.5">
              <button
                type="button"
                onclick={() => store.declineTrade(incomingTrade.id)}
                class="t-surface-2 t-radius-sm flex h-8.5 w-8.5 items-center justify-center active:scale-95"
                style="color: var(--danger);"
              >
                <X class="h-4 w-4" />
              </button>
              <button
                type="button"
                onclick={() => store.acceptTrade(incomingTrade.id)}
                class="t-btn-accent t-radius-sm inline-flex h-8.5 items-center gap-1 px-2.5 text-[11px] font-extrabold uppercase active:scale-95"
              >
                <Check class="h-3.5 w-3.5" />
                Swap
              </button>
            </div>
          </div>
        {/if}

        {#if isAram}
          <!-- ARAM Bench & Reroll Card -->
          <div
            class="t-surface t-radius-lg p-3.5"
            style="border-color: color-mix(in srgb, var(--info) 40%, transparent);"
          >
            <div class="mb-2.5 flex items-center justify-between gap-2">
              <div>
                <div
                  class="text-[11px] font-bold tracking-wider uppercase"
                  style="color: var(--info);"
                >
                  ARAM Bench
                </div>
                <div class="text-[10px]" style="color: var(--fg-muted);">
                  Tap a champion to swap · or reroll
                </div>
              </div>

              <button
                type="button"
                disabled={cs.rerollsRemaining <= 0 || store.busyAction}
                onclick={() => store.rerollChampion()}
                class="t-btn-accent t-radius-sm inline-flex items-center gap-1.5 px-3 py-1.5 text-[11px] font-extrabold uppercase transition active:scale-95 disabled:opacity-35"
              >
                <Dices class="h-3.5 w-3.5" />
                Reroll ({cs.rerollsRemaining})
              </button>
            </div>

            {#if cs.benchChampions.length > 0}
              <div class="flex gap-2 overflow-x-auto pb-1">
                {#each cs.benchChampions as cid, idx (`bench-${cid}-${idx}`)}
                  <button
                    type="button"
                    disabled={store.busyAction}
                    onclick={() =>
                      store.swapBenchChampion(
                        cid,
                        findChampion(store.championMap, cid)?.name ?? 'Champion'
                      )}
                    class="t-radius-md flex w-16 shrink-0 flex-col items-center gap-1 border p-1.5 transition active:scale-95 disabled:opacity-45"
                    style="border-color: var(--border); background: var(--bg);"
                  >
                    <ChampAvatar
                      champion={findChampion(store.championMap, cid)}
                      version={store.ddragonVersion}
                      size="sm"
                    />
                    <span
                      class="w-full truncate text-center text-[10px] font-semibold"
                      style="color: var(--fg);"
                    >
                      {findChampion(store.championMap, cid)?.name ?? `#${cid}`}
                    </span>
                  </button>
                {/each}
              </div>
            {:else}
              <div
                class="t-radius-sm border py-3 text-center text-[11px]"
                style="border-color: var(--border); background: var(--bg); color: var(--fg-dim);"
              >
                Bench is empty — reroll to add champions
              </div>
            {/if}
          </div>
        {/if}

        <!-- Hero Card with live Splash Art backdrop -->
        <div
          class="t-surface t-radius-lg relative overflow-hidden p-3.5"
          style="border-color: color-mix(in srgb, var(--accent) 45%, transparent);"
        >
          {#if equippedSkin?.splashUrl}
            <img
              src={equippedSkin.splashUrl}
              alt=""
              class="pointer-events-none absolute inset-0 h-full w-full scale-105 object-cover object-top opacity-25 blur-[2px]"
            />
            <div
              class="pointer-events-none absolute inset-0 bg-gradient-to-r from-[#0a0a0a]/95 via-[#0a0a0a]/75 to-[#0a0a0a]/45"
            ></div>
          {/if}

          <div class="relative flex items-center gap-3.5">
            <ChampAvatar
              champion={activeChampion}
              version={store.ddragonVersion}
              size="lg"
              ring="gold"
            />
            <div class="min-w-0 flex-1">
              <div
                class="flex items-center gap-1.5 text-[11px] font-bold tracking-wider uppercase"
                style="color: var(--success);"
              >
                <Check class="h-3.5 w-3.5" />
                {isAram ? 'ARAM Champion' : `Locked In · ${formatRoleFull(cs.assignedPosition)}`}
              </div>
              <h2 class="mt-0.5 truncate text-xl font-extrabold" style="color: var(--fg-bright);">
                {activeChampion?.name ?? 'Champion'}
              </h2>
              <p class="truncate text-[11px]" style="color: var(--fg-muted);">
                {equippedSkin?.name ?? 'Classic'}
                {#if cs.appliedRunePageName}
                  · <span style="color: var(--success);">{cs.appliedRunePageName}</span>
                {/if}
              </p>
            </div>
          </div>
        </div>

        {#if activeChampId > 0}
          <RuneCardsPanel
            championId={activeChampId}
            championName={activeChampion?.name ?? 'Champion'}
            assignedPosition={isAram ? 'aram' : cs.assignedPosition}
          />
        {/if}

        <SkinCarousel
          skins={cs.availableSkins}
          selectedSkinId={localSlot?.selectedSkinId ?? 0}
        />

        <!-- Inline Summoner Spells Card -->
        <div class="t-surface t-radius-lg p-3.5">
          <div class="mb-3 flex items-center justify-between">
            <span
              class="text-[11px] font-bold tracking-wider uppercase"
              style="color: var(--fg-bright);"
            >
              Summoner Spells
            </span>
            <div
              class="t-radius-sm flex border p-0.5"
              style="border-color: var(--border); background: var(--bg);"
            >
              <button
                type="button"
                onclick={() => store.setFlashKey('D')}
                class="t-radius-sm px-2.5 py-0.5 text-[10px] font-extrabold"
                style={store.flashKey === 'D'
                  ? 'background: var(--accent); color: var(--accent-fg);'
                  : 'color: var(--fg-muted);'}
              >
                Flash D
              </button>
              <button
                type="button"
                onclick={() => store.setFlashKey('F')}
                class="t-radius-sm px-2.5 py-0.5 text-[10px] font-extrabold"
                style={store.flashKey === 'F'
                  ? 'background: var(--accent); color: var(--accent-fg);'
                  : 'color: var(--fg-muted);'}
              >
                Flash F
              </button>
            </div>
          </div>

          <div class="mb-3 grid grid-cols-2 gap-2">
            <button
              type="button"
              onclick={() => (spellsOpen = true)}
              class="t-radius-md flex items-center gap-2.5 border p-2 text-left active:scale-98"
              style="border-color: var(--border); background: var(--bg);"
            >
              <SpellIcon spell={spell1} version={store.ddragonVersion} keyLabel="D" size="md" />
              <div class="min-w-0">
                <div class="text-[10px] font-bold uppercase" style="color: var(--fg-dim);">
                  Key D
                </div>
                <div class="truncate text-xs font-bold" style="color: var(--fg-bright);">
                  {spell1?.name ?? '-'}
                </div>
              </div>
            </button>

            <button
              type="button"
              onclick={() => (spellsOpen = true)}
              class="t-radius-md flex items-center gap-2.5 border p-2 text-left active:scale-98"
              style="border-color: var(--border); background: var(--bg);"
            >
              <SpellIcon spell={spell2} version={store.ddragonVersion} keyLabel="F" size="md" />
              <div class="min-w-0">
                <div class="text-[10px] font-bold uppercase" style="color: var(--fg-dim);">
                  Key F
                </div>
                <div class="truncate text-xs font-bold" style="color: var(--fg-bright);">
                  {spell2?.name ?? '-'}
                </div>
              </div>
            </button>
          </div>

          <div class="grid grid-cols-5 gap-1.5">
            {#each quickSpells as sp (sp.id)}
              <button
                type="button"
                onclick={() => store.pickSecondarySpell(sp.id)}
                class="t-radius-sm flex flex-col items-center gap-1 border p-1.5 transition active:scale-95"
                style={sp.id === localSlot?.spell1Id || sp.id === localSlot?.spell2Id
                  ? 'border-color: var(--info); background: color-mix(in srgb, var(--info) 12%, var(--bg));'
                  : 'border-color: var(--border); background: var(--bg);'}
              >
                <SpellIcon
                  spell={sp}
                  version={store.ddragonVersion}
                  keyLabel={sp.id === localSlot?.spell1Id
                    ? 'D'
                    : sp.id === localSlot?.spell2Id
                      ? 'F'
                      : undefined}
                  size="sm"
                />
                <span class="w-full truncate text-center text-[10px]" style="color: var(--fg);">
                  {sp.name}
                </span>
              </button>
            {/each}
          </div>
        </div>
      </main>
    {:else}
      <!-- BAN / PICK / PLANNING CHAMPION SELECTOR -->
      <main class="flex flex-1 flex-col gap-3 px-4 pt-3 pb-32">
        {#if topMasteryChamps.length > 0 && !searchQuery.trim() && !isBanTurn}
          <div>
            <div class="mb-2 flex items-center justify-between">
              <span
                class="flex items-center gap-1 text-[11px] font-bold tracking-wider uppercase"
                style="color: var(--accent);"
              >
                <Sparkles class="h-3 w-3" />
                Top Mastery
              </span>
              <span class="text-[10px]" style="color: var(--fg-dim);">1-tap hover</span>
            </div>

            <div class="no-scrollbar -mx-4 flex gap-2.5 overflow-x-auto px-4 pb-1">
              {#each topMasteryChamps.slice(0, 10) as item (item.champ.id)}
                <button
                  type="button"
                  disabled={isUnavailable(item.champ.id)}
                  onclick={() => handleSelectChamp(item.champ.id)}
                  class="flex w-15 shrink-0 flex-col items-center gap-1 transition active:scale-95 disabled:opacity-40"
                >
                  <ChampAvatar
                    champion={item.champ}
                    version={store.ddragonVersion}
                    size="md"
                    dimmed={isUnavailable(item.champ.id)}
                    banned={bannedSet.has(item.champ.id)}
                    ring={selectedLocalChampId === item.champ.id ? 'gold' : 'none'}
                  />
                  <span
                    class="w-full truncate text-center text-[10px] font-semibold"
                    style="color: var(--fg);"
                  >
                    {item.champ.name}
                  </span>
                  <span class="text-[9px] font-bold" style="color: var(--accent);">
                    {formatMasteryPoints(item.entry.championPoints)}
                  </span>
                </button>
              {/each}
            </div>
          </div>
        {/if}

        <!-- Search + Class Filter -->
        <div class="space-y-2">
          <div class="relative">
            <Search
              class="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2"
              style="color: var(--fg-dim);"
            />
            <input
              type="search"
              bind:value={searchQuery}
              placeholder={isBanTurn ? 'search champion to ban...' : 'search champion...'}
              class="t-input w-full py-2.5 pr-9 pl-9.5 text-xs"
            />
            {#if searchQuery}
              <button
                type="button"
                onclick={() => (searchQuery = '')}
                aria-label="Clear search"
                class="t-radius-sm absolute top-1/2 right-2.5 flex h-6 w-6 -translate-y-1/2 items-center justify-center"
                style="background: var(--surface-2); color: var(--fg-muted);"
              >
                <X class="h-3.5 w-3.5" />
              </button>
            {/if}
          </div>

          <div class="no-scrollbar -mx-4 flex gap-1.5 overflow-x-auto px-4">
            {#each tags as tag (tag)}
              <button
                type="button"
                onclick={() => (roleFilter = tag)}
                class="t-radius-sm shrink-0 border px-2.5 py-1 text-[11px] font-bold transition"
                style={roleFilter === tag
                  ? 'border-color: var(--accent); background: color-mix(in srgb, var(--accent) 16%, transparent); color: var(--accent);'
                  : 'border-color: var(--border); background: var(--surface); color: var(--fg-muted);'}
              >
                {tag}
              </button>
            {/each}
          </div>
        </div>

        <!-- Champion Grid -->
        <div class="grid grid-cols-4 gap-2.5 sm:grid-cols-5">
          {#each filteredChampions as champ (champ.id)}
            <button
              type="button"
              disabled={isUnavailable(champ.id)}
              onclick={() => handleSelectChamp(champ.id)}
              class="group relative flex flex-col items-center gap-1 text-center transition active:scale-95 disabled:opacity-45"
            >
              <ChampAvatar
                champion={champ}
                version={store.ddragonVersion}
                size="full"
                dimmed={isUnavailable(champ.id)}
                banned={bannedSet.has(champ.id)}
                ring={selectedLocalChampId === champ.id
                  ? isBanTurn
                    ? 'crimson'
                    : 'gold'
                  : 'none'}
              />
              {#if !isBanTurn && pickedSet.has(champ.id)}
                <span
                  class="t-radius-sm pointer-events-none absolute top-1 right-1 bg-black/85 px-1 py-0.5 text-[8px] font-extrabold uppercase"
                  style="color: var(--fg-muted);"
                >
                  Taken
                </span>
              {/if}
              <span
                class="w-full truncate text-[10px] font-medium"
                style="color: {selectedLocalChampId === champ.id
                  ? 'var(--accent)'
                  : 'var(--fg)'};"
              >
                {champ.name}
              </span>
            </button>
          {/each}
        </div>
      </main>

      <!-- Sticky One-Handed Lock-In / Ban Action Bar -->
      <div
        class="safe-bottom fixed inset-x-0 bottom-0 z-30 border-t px-4 pt-3 backdrop-blur-lg"
        style="border-color: var(--border); background: var(--surface-header);"
      >
        <div class="mx-auto flex max-w-lg items-center gap-3">
          <ChampAvatar
            champion={hoveredChampion}
            version={store.ddragonVersion}
            size="md"
            ring={hoveredChampion ? (isBanTurn ? 'crimson' : 'gold') : 'none'}
          />

          <button
            type="button"
            disabled={!hoveredChampion || !isMyTurnNow || store.busyAction}
            onclick={handleLockIn}
            class="t-radius-md flex h-12.5 flex-1 items-center justify-center gap-2 text-xs font-extrabold tracking-[0.14em] uppercase transition active:scale-[0.98] disabled:opacity-40 {isBanTurn
              ? 't-btn-danger'
              : 't-btn-accent'}"
          >
            {#if isBanTurn}
              <Ban class="h-4 w-4 stroke-[2.5]" />
              {hoveredChampion ? `Ban ${hoveredChampion.name}` : 'Select Ban'}
            {:else if isMyTurnNow}
              <Lock class="h-4 w-4 stroke-[2.5]" />
              {hoveredChampion ? `Lock In ${hoveredChampion.name}` : 'Select Champion'}
            {:else}
              {hoveredChampion ? `Hovering ${hoveredChampion.name}...` : 'Waiting for turn...'}
            {/if}
          </button>
        </div>
      </div>
    {/if}

    <!-- Early Runes & Skins Sheet -->
    {#if loadoutOpen && activeChampId > 0}
      <div class="fixed inset-0 z-50 flex flex-col justify-end bg-black/75 backdrop-blur-xs">
        <button
          type="button"
          aria-label="Close runes and skins"
          onclick={() => (loadoutOpen = false)}
          class="flex-1 cursor-default"
        ></button>

        <div
          class="safe-bottom t-radius-lg max-h-[82dvh] space-y-3.5 overflow-y-auto border-t px-4 pt-4 shadow-2xl"
          style="border-color: var(--border-strong); background: var(--bg);"
        >
          <div class="flex items-center justify-between">
            <div>
              <h2 class="text-sm font-bold" style="color: var(--fg-bright);">
                {activeChampion?.name ?? 'Champion'} Loadout
              </h2>
              <p class="text-[11px]" style="color: var(--fg-muted);">
                Import meta runes &amp; pick a skin
              </p>
            </div>
            <button
              type="button"
              onclick={() => (loadoutOpen = false)}
              class="t-surface-2 t-radius-sm flex h-8.5 w-8.5 items-center justify-center"
              style="color: var(--fg-muted);"
            >
              <X class="h-4 w-4" />
            </button>
          </div>

          <RuneCardsPanel
            championId={activeChampId}
            championName={activeChampion?.name ?? 'Champion'}
            assignedPosition={cs.assignedPosition}
          />

          <SkinCarousel
            skins={cs.availableSkins}
            selectedSkinId={localSlot?.selectedSkinId ?? 0}
          />
        </div>
      </div>
    {/if}

    <SpellsSheet
      open={spellsOpen}
      spell1Id={localSlot?.spell1Id ?? 4}
      spell2Id={localSlot?.spell2Id ?? 14}
      {isAram}
      onclose={() => (spellsOpen = false)}
    />
  </div>
{/if}
