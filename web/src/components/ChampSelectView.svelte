<script lang="ts">
  import {
    Ban,
    Check,
    ChevronDown,
    ChevronUp,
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
  const localSlot = $derived(cs?.myTeam.find((s) => s.isLocalPlayer));
  const localAction = $derived(cs?.localAction ?? null);
  const isBanTurn = $derived(
    Boolean(localAction && localAction.type === 'ban' && !localAction.completed)
  );
  const isPickTurn = $derived(
    Boolean(localAction && localAction.type === 'pick' && !localAction.completed)
  );
  const isMyTurnNow = $derived(
    Boolean(localAction && localAction.isInProgress && !localAction.completed)
  );
  const isFinalization = $derived(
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
    if (isFinalization) return { label: 'FINALIZATION', tone: 'emerald' as const };
    if (isBanTurn && isMyTurnNow) return { label: 'BAN A CHAMPION', tone: 'crimson' as const };
    if (isPickTurn && isMyTurnNow) return { label: 'YOUR TURN TO PICK', tone: 'gold' as const };
    if (cs?.phase === 'PLANNING') return { label: 'DECLARE INTENT', tone: 'hextech' as const };
    return { label: 'WAITING FOR TURN', tone: 'hextech' as const };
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
    <section class="border-b border-white/[0.07] bg-[#0e121c] px-4 pt-3 pb-2.5">
      <div class="flex items-center justify-between gap-2">
        <div class="flex items-center gap-2">
          <span
            class="rounded-md px-2 py-0.5 text-[11px] font-black tracking-wider uppercase {phaseBanner.tone ===
            'crimson'
              ? 'bg-[#e84057]/20 text-[#ff7386]'
              : phaseBanner.tone === 'gold'
                ? 'bg-[#c8aa6e]/20 text-[#f0e6d2]'
                : phaseBanner.tone === 'emerald'
                  ? 'bg-emerald-500/20 text-emerald-300'
                  : 'bg-[#0ac8b9]/18 text-[#6ceee3]'}"
          >
            {phaseBanner.label}
          </span>

          {#if cs.assignedPosition}
            <span
              class="rounded-md border border-white/10 bg-[#171d2c] px-2 py-0.5 text-[11px] font-bold text-slate-300"
            >
              {formatRole(cs.assignedPosition)}
            </span>
          {/if}
        </div>

        <div class="flex items-center gap-2">
          {#if !isFinalization && activeChampId > 0}
            <button
              type="button"
              onclick={() => (loadoutOpen = true)}
              class="inline-flex items-center gap-1 rounded-lg border border-[#c8aa6e]/40 bg-[#c8aa6e]/12 px-2.5 py-1 text-[11px] font-bold text-[#f0e6d2] active:scale-95"
            >
              <Sparkles class="h-3 w-3 text-[#c8aa6e]" />
              Runes
            </button>
          {/if}

          <span
            class="font-mono text-2xl font-black tabular-nums leading-none {remainingSec <= 6
              ? 'text-[#ff6479]'
              : 'text-[#f0e6d2]'}"
          >
            {cs.timer.isInfinite ? '∞' : Math.ceil(remainingSec)}
          </span>
        </div>
      </div>

      <!-- Thin animated countdown bar -->
      <div class="mt-2 h-1 w-full overflow-hidden rounded-full bg-white/[0.07]">
        <div
          class="h-full rounded-full transition-[width] duration-100 ease-linear {phaseBanner.tone ===
          'crimson'
            ? 'bg-[#e84057]'
            : phaseBanner.tone === 'gold'
              ? 'bg-[#c8aa6e]'
              : phaseBanner.tone === 'emerald'
                ? 'bg-emerald-400'
                : 'bg-[#0ac8b9]'}"
          style="width: {timerPct}%"
        ></div>
      </div>

      <!-- Compact Teams + Bans Drawer Toggle -->
      <div class="mt-2.5 flex items-center justify-between gap-2">
        <button
          type="button"
          onclick={() => (teamsExpanded = !teamsExpanded)}
          class="flex flex-1 items-center justify-between rounded-xl border border-white/[0.07] bg-[#131826] px-2.5 py-1.5 text-left transition active:scale-[0.99]"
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

          <div class="flex items-center gap-1 px-1.5 text-[10px] font-bold text-slate-500">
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
          class="flex shrink-0 items-center gap-1 rounded-xl border border-white/10 bg-[#131826] p-1 transition active:scale-95"
        >
          <SpellIcon spell={spell1} version={store.ddragonVersion} keyLabel="D" size="sm" />
          <SpellIcon spell={spell2} version={store.ddragonVersion} keyLabel="F" size="sm" />
        </button>
      </div>

      <!-- Expanded Teams & Bans Details -->
      {#if teamsExpanded}
        <div class="mt-2.5 space-y-2.5 rounded-2xl border border-white/[0.08] bg-[#0b0e16] p-3">
          <div class="grid grid-cols-2 gap-3">
            <div class="space-y-1.5">
              <div class="text-[10px] font-bold tracking-wider text-[#0ac8b9] uppercase">
                Your Team
              </div>
              {#each cs.myTeam as slot (slot.cellId)}
                <div
                  class="flex items-center gap-2 rounded-lg px-1.5 py-1 {slot.isLocalPlayer
                    ? 'bg-[#c8aa6e]/12 ring-1 ring-[#c8aa6e]/35'
                    : ''}"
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
                    <div class="truncate text-[11px] font-semibold text-slate-100">
                      {slot.isLocalPlayer ? 'You' : slot.summonerName}
                    </div>
                    <div class="truncate text-[10px] text-slate-400">
                      {formatRole(slot.assignedPosition)} · {findChampion(
                        store.championMap,
                        slot.championId || slot.championPickIntent
                      )?.name ?? (slot.isActingNow ? 'Picking…' : '—')}
                    </div>
                  </div>
                </div>
              {/each}
            </div>

            <div class="space-y-1.5">
              <div class="text-right text-[10px] font-bold tracking-wider text-[#e84057] uppercase">
                Enemy Team
              </div>
              {#each cs.theirTeam as slot (slot.cellId)}
                <div class="flex flex-row-reverse items-center gap-2 rounded-lg px-1.5 py-1">
                  <ChampAvatar
                    champion={findChampion(store.championMap, slot.championId)}
                    version={store.ddragonVersion}
                    size="xs"
                  />
                  <div class="min-w-0 flex-1 text-right">
                    <div class="truncate text-[11px] font-semibold text-slate-200">
                      {slot.summonerName}
                    </div>
                    <div class="truncate text-[10px] text-slate-400">
                      {findChampion(store.championMap, slot.championId)?.name ??
                        (slot.isActingNow ? 'Picking…' : '—')} · {formatRole(slot.assignedPosition)}
                    </div>
                  </div>
                </div>
              {/each}
            </div>
          </div>

          {#if cs.myBans.length > 0 || cs.theirBans.length > 0}
            <div class="flex items-center justify-between border-t border-white/[0.07] pt-2">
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
              <span class="text-[10px] font-bold tracking-widest text-slate-500 uppercase">
                Bans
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
      <!-- FINALIZATION VIEW: Hero + Meta Runes + Skin Carousel + Summoner Spells -->
      <main class="flex flex-1 flex-col gap-4 px-4 pt-4 pb-24">
        <!-- Hero Card with live Splash Art backdrop -->
        <div
          class="relative overflow-hidden rounded-3xl border border-[#c8aa6e]/35 bg-[#121826] p-4 shadow-xl"
        >
          {#if equippedSkin?.splashUrl}
            <img
              src={equippedSkin.splashUrl}
              alt=""
              class="pointer-events-none absolute inset-0 h-full w-full scale-105 object-cover object-top opacity-25 blur-[2px]"
            />
            <div
              class="pointer-events-none absolute inset-0 bg-gradient-to-r from-[#090b10]/95 via-[#090b10]/75 to-[#090b10]/45"
            ></div>
          {/if}

          <div class="relative flex items-center gap-4">
            <ChampAvatar
              champion={activeChampion}
              version={store.ddragonVersion}
              size="lg"
              ring="gold"
            />
            <div class="min-w-0 flex-1">
              <div class="flex items-center gap-1.5 text-xs font-bold tracking-wider text-emerald-300 uppercase">
                <Check class="h-3.5 w-3.5" />
                Locked In · {formatRoleFull(cs.assignedPosition)}
              </div>
              <h2 class="mt-0.5 truncate text-2xl font-extrabold text-[#f0e6d2]">
                {activeChampion?.name ?? 'Champion'}
              </h2>
              <p class="truncate text-xs text-slate-300/80">
                {equippedSkin?.name ?? 'Classic'}
                {#if cs.appliedRunePageName}
                  · <span class="text-emerald-300">{cs.appliedRunePageName}</span>
                {/if}
              </p>
            </div>
          </div>
        </div>

        <!-- 1-Tap Meta Runes Panel -->
        {#if activeChampId > 0}
          <RuneCardsPanel
            championId={activeChampId}
            championName={activeChampion?.name ?? 'Champion'}
            assignedPosition={cs.assignedPosition}
          />
        {/if}

        <!-- Skin Carousel -->
        <SkinCarousel
          skins={cs.availableSkins}
          selectedSkinId={localSlot?.selectedSkinId ?? 0}
        />

        <!-- Inline Summoner Spells Card -->
        <div class="rounded-3xl border border-white/[0.08] bg-[#111520] p-4">
          <div class="mb-3 flex items-center justify-between">
            <span class="text-xs font-bold tracking-wider text-slate-300 uppercase">
              Summoner Spells
            </span>
            <div class="flex rounded-lg border border-white/10 bg-[#090b10] p-0.5">
              <button
                type="button"
                onclick={() => store.setFlashKey('D')}
                class="rounded-md px-2.5 py-1 text-[11px] font-extrabold {store.flashKey === 'D'
                  ? 'bg-[#c8aa6e] text-[#090b10]'
                  : 'text-slate-400'}"
              >
                Flash D
              </button>
              <button
                type="button"
                onclick={() => store.setFlashKey('F')}
                class="rounded-md px-2.5 py-1 text-[11px] font-extrabold {store.flashKey === 'F'
                  ? 'bg-[#c8aa6e] text-[#090b10]'
                  : 'text-slate-400'}"
              >
                Flash F
              </button>
            </div>
          </div>

          <div class="mb-3 grid grid-cols-2 gap-2.5">
            <button
              type="button"
              onclick={() => (spellsOpen = true)}
              class="flex items-center gap-2.5 rounded-2xl border border-white/10 bg-[#0b0e16] p-2.5 text-left active:scale-98"
            >
              <SpellIcon spell={spell1} version={store.ddragonVersion} keyLabel="D" size="md" />
              <div class="min-w-0">
                <div class="text-[10px] font-bold text-slate-500 uppercase">Key D</div>
                <div class="truncate text-sm font-bold text-white">{spell1?.name ?? '—'}</div>
              </div>
            </button>

            <button
              type="button"
              onclick={() => (spellsOpen = true)}
              class="flex items-center gap-2.5 rounded-2xl border border-white/10 bg-[#0b0e16] p-2.5 text-left active:scale-98"
            >
              <SpellIcon spell={spell2} version={store.ddragonVersion} keyLabel="F" size="md" />
              <div class="min-w-0">
                <div class="text-[10px] font-bold text-slate-500 uppercase">Key F</div>
                <div class="truncate text-sm font-bold text-white">{spell2?.name ?? '—'}</div>
              </div>
            </button>
          </div>

          <div class="grid grid-cols-5 gap-2">
            {#each (store.catalog?.spells ?? []).slice(0, 10) as sp (sp.id)}
              <button
                type="button"
                onclick={() => store.pickSecondarySpell(sp.id)}
                class="flex flex-col items-center gap-1 rounded-xl border p-1.5 transition active:scale-95 {sp.id ===
                  localSlot?.spell1Id || sp.id === localSlot?.spell2Id
                  ? 'border-[#0ac8b9]/50 bg-[#0ac8b9]/12'
                  : 'border-white/[0.06] bg-[#0b0e16]'}"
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
                <span class="w-full truncate text-center text-[10px] text-slate-300">{sp.name}</span>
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
              <span class="flex items-center gap-1 text-[11px] font-bold tracking-wider text-[#c8aa6e] uppercase">
                <Sparkles class="h-3 w-3" />
                Top Mastery
              </span>
              <span class="text-[10px] text-slate-500">1-tap hover</span>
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
                  <span class="w-full truncate text-center text-[11px] font-semibold text-slate-200">
                    {item.champ.name}
                  </span>
                  <span class="text-[9px] font-bold text-[#c8aa6e]/90">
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
              class="pointer-events-none absolute top-1/2 left-3.5 h-4 w-4 -translate-y-1/2 text-slate-500"
            />
            <input
              type="search"
              bind:value={searchQuery}
              placeholder={isBanTurn ? 'Search champion to ban…' : 'Search champion…'}
              class="w-full rounded-xl border border-white/10 bg-[#111520] py-2.5 pr-9 pl-10 text-sm text-white placeholder:text-slate-500 focus:border-[#c8aa6e] focus:outline-none"
            />
            {#if searchQuery}
              <button
                type="button"
                onclick={() => (searchQuery = '')}
                aria-label="Clear search"
                class="absolute top-1/2 right-2.5 flex h-6 w-6 -translate-y-1/2 items-center justify-center rounded-full bg-white/10 text-slate-300"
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
                class="shrink-0 rounded-lg border px-2.5 py-1 text-xs font-semibold transition {roleFilter ===
                tag
                  ? 'border-[#c8aa6e]/60 bg-[#c8aa6e]/15 text-[#f0e6d2]'
                  : 'border-white/[0.08] bg-[#111520] text-slate-400'}"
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
                  class="pointer-events-none absolute top-1 right-1 rounded bg-black/80 px-1 py-0.5 text-[8px] font-black text-slate-300 uppercase"
                >
                  Taken
                </span>
              {/if}
              <span
                class="w-full truncate text-[11px] font-medium {selectedLocalChampId === champ.id
                  ? 'font-bold text-[#f0e6d2]'
                  : 'text-slate-300'}"
              >
                {champ.name}
              </span>
            </button>
          {/each}
        </div>
      </main>

      <!-- Sticky One-Handed Lock-In / Ban Action Bar -->
      <div
        class="safe-bottom fixed inset-x-0 bottom-0 z-30 border-t border-white/10 bg-[#0c1019]/95 px-4 pt-3 backdrop-blur-lg"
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
            class="flex h-13 flex-1 items-center justify-center gap-2 rounded-2xl text-sm font-black tracking-[0.12em] uppercase transition active:scale-[0.98] disabled:opacity-40 {isBanTurn
              ? 'bg-gradient-to-r from-[#e84057] to-[#c92a42] text-white shadow-[0_8px_24px_rgba(232,64,87,0.32)]'
              : 'bg-gradient-to-r from-[#c8aa6e] to-[#a98648] text-[#090b10] shadow-[0_8px_24px_rgba(200,170,110,0.28)]'}"
          >
            {#if isBanTurn}
              <Ban class="h-4.5 w-4.5 stroke-[2.5]" />
              {hoveredChampion ? `Ban ${hoveredChampion.name}` : 'Select Ban'}
            {:else if isMyTurnNow}
              <Lock class="h-4.5 w-4.5 stroke-[2.5]" />
              {hoveredChampion ? `Lock In ${hoveredChampion.name}` : 'Select Champion'}
            {:else}
              {hoveredChampion ? `Hovering ${hoveredChampion.name}…` : 'Waiting for your turn…'}
            {/if}
          </button>
        </div>
      </div>
    {/if}

    <!-- Early Runes & Skins Sheet (for Pick phase before Finalization) -->
    {#if loadoutOpen && activeChampId > 0}
      <div class="fixed inset-0 z-50 flex flex-col justify-end bg-black/75 backdrop-blur-xs">
        <button
          type="button"
          aria-label="Close runes and skins"
          onclick={() => (loadoutOpen = false)}
          class="flex-1 cursor-default"
        ></button>

        <div
          class="safe-bottom max-h-[82dvh] space-y-4 overflow-y-auto rounded-t-3xl border-t border-white/12 bg-[#0c1019] px-4 pt-4 shadow-2xl"
        >
          <div class="flex items-center justify-between">
            <div>
              <h2 class="text-base font-bold text-[#f0e6d2]">
                {activeChampion?.name ?? 'Champion'} Loadout
              </h2>
              <p class="text-xs text-slate-400">Import meta runes &amp; pick a skin</p>
            </div>
            <button
              type="button"
              onclick={() => (loadoutOpen = false)}
              class="flex h-9 w-9 items-center justify-center rounded-xl border border-white/10 bg-[#181f30] text-slate-300"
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
      onclose={() => (spellsOpen = false)}
    />
  </div>
{/if}
