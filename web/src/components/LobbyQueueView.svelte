<script lang="ts">
  import {
    CheckCircle2,
    Clock,
    Crown,
    Gamepad2,
    LogOut,
    Monitor,
    Play,
    ShieldCheck,
    Sparkles,
    Swords,
    UserPlus,
    Users,
    X,
  } from 'lucide-svelte';
  import {
    findChampion,
    findSpell,
    formatMasteryPoints,
    formatRole,
    formatRoleFull,
    formatSecondsMMSS,
  } from '../lib/ddragon';
  import { store } from '../lib/store.svelte';
  import { theme } from '../lib/theme.svelte';
  import { wakeLock } from '../lib/wakelock.svelte';
  import ChampAvatar from './ChampAvatar.svelte';
  import FriendsSheet from './FriendsSheet.svelte';
  import InstallPwaCard from './InstallPwaCard.svelte';
  import ModePickerSheet from './ModePickerSheet.svelte';
  import PushSetupCard from './PushSetupCard.svelte';
  import SpellIcon from './SpellIcon.svelte';

  let friendsOpen = $state(false);
  let modePickerOpen = $state(false);
  let editingRoleSlot = $state<1 | 2>(1);

  const app = $derived(store.appState);
  const phase = $derived(
    app ? (typeof app.phase === 'string' ? app.phase : app.phase.Other) : 'None'
  );
  const lobby = $derived(app?.lobby ?? null);
  const localLobbyMember = $derived(lobby?.members.find((m) => m.isLocal) ?? null);
  const onlineFriendsCount = $derived(
    (app?.friends ?? []).filter((f) => f.availability !== 'offline').length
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

  const roleChoices = [
    { id: 'TOP', label: 'TOP' },
    { id: 'JUNGLE', label: 'JGL' },
    { id: 'MIDDLE', label: 'MID' },
    { id: 'BOTTOM', label: 'BOT' },
    { id: 'UTILITY', label: 'SUP' },
    { id: 'FILL', label: 'FILL' },
  ];

  function pickRole(roleId: string) {
    const cur1 = localLobbyMember?.firstPosition || 'MIDDLE';
    const cur2 = localLobbyMember?.secondPosition || 'TOP';
    if (editingRoleSlot === 1) {
      const next2 = roleId === 'FILL' ? 'UNSELECTED' : cur2 === roleId ? cur1 : cur2;
      store.setPositions(roleId, next2);
      if (roleId !== 'FILL') editingRoleSlot = 2;
    } else {
      const next1 = cur1 === roleId ? cur2 : cur1;
      store.setPositions(next1, roleId);
      editingRoleSlot = 1;
    }
  }
</script>

<main class="flex flex-1 flex-col justify-between gap-4 px-4 pt-4 pb-24">
  {#if !app || !app.lcuConnected}
    <!-- Waiting for LoL client -->
    <section class="my-auto flex flex-col items-center py-6 text-center">
      <div class="relative mb-6 flex h-28 w-28 items-center justify-center">
        <div
          class="animate-pulse-ring absolute inset-0 rounded-3xl border"
          style="border-color: color-mix(in srgb, var(--accent) 40%, transparent);"
        ></div>
        <div
          class="t-surface flex h-20 w-20 items-center justify-center rounded-3xl"
          style="color: var(--accent);"
        >
          <Monitor class="h-9 w-9" />
        </div>
      </div>

      <h1 class="text-xl font-extrabold tracking-tight" style="color: var(--fg-bright);">
        Waiting for League Client
      </h1>
      <p class="mt-2 max-w-xs text-xs leading-relaxed" style="color: var(--fg-muted);">
        Connected to your PC. Launch League of Legends on Windows and LockIn will attach
        automatically.
      </p>

      <div
        class="t-surface mt-5 inline-flex items-center gap-2 rounded-full px-4 py-2 text-xs font-medium"
        style="color: var(--fg-muted);"
      >
        <span
          class="h-2 w-2 animate-pulse rounded-full"
          style="background: var(--warning); box-shadow: 0 0 8px var(--warning);"
        ></span>
        Scanning for LeagueClientUx.exe
      </div>
    </section>
  {:else if phase === 'Matchmaking'}
    <!-- Active Queue -->
    <section class="my-auto flex flex-col items-center py-4 text-center">
      {#if lobby}
        <div
          class="t-surface mb-4 inline-flex items-center gap-2 rounded-full px-4 py-1.5 text-xs font-bold"
          style="color: var(--fg-bright);"
        >
          <Swords class="h-3.5 w-3.5" style="color: var(--accent);" />
          {lobby.queueName}
          {#if lobby.members.length > 1}
            <span style="color: var(--fg-muted);">· {lobby.members.length} players</span>
          {/if}
        </div>
      {/if}

      <div class="relative mb-6 flex h-56 w-56 items-center justify-center">
        <div
          class="pointer-events-none absolute inset-6 rounded-full opacity-25 blur-2xl"
          style="background: var(--info);"
        ></div>
        <div
          class="animate-pulse-ring absolute inset-2 rounded-full border"
          style="border-color: color-mix(in srgb, var(--info) 45%, transparent);"
        ></div>
        <div
          class="animate-pulse-ring absolute inset-7 rounded-full border"
          style="border-color: color-mix(in srgb, var(--info) 25%, transparent); animation-delay: 0.7s;"
        ></div>

        <div
          class="t-surface relative flex h-44 w-44 flex-col items-center justify-center rounded-full"
          style="border-color: color-mix(in srgb, var(--info) 50%, transparent);"
        >
          <span
            class="text-[11px] font-bold tracking-[0.14em] uppercase"
            style="color: var(--info);"
          >
            In Queue
          </span>
          <span
            class="font-mono-num mt-1 text-4xl font-extrabold tracking-tight"
            style="color: var(--fg-bright);"
          >
            {formatSecondsMMSS(store.queueElapsedSec)}
          </span>
          {#if app.queue && app.queue.estimatedQueueTime > 0}
            <span
              class="font-mono-num mt-1.5 flex items-center gap-1 text-[11px]"
              style="color: var(--fg-muted);"
            >
              <Clock class="h-3 w-3" />
              Est. {formatSecondsMMSS(app.queue.estimatedQueueTime)}
            </span>
          {/if}
        </div>
      </div>

      <h1 class="text-lg font-extrabold tracking-tight" style="color: var(--fg-bright);">
        Finding Match...
      </h1>
      <p class="mt-1 max-w-xs text-xs leading-relaxed" style="color: var(--fg-muted);">
        Feel free to step away. LockIn will alert you the instant Ready Check pops.
      </p>

      <button
        type="button"
        disabled={store.busyAction}
        onclick={() => store.cancelQueue()}
        class="mt-6 inline-flex h-12 items-center justify-center gap-2 rounded-2xl border px-7 text-xs font-bold tracking-wide transition active:scale-95 disabled:opacity-45"
        style="border-color: color-mix(in srgb, var(--danger) 45%, transparent); background: color-mix(in srgb, var(--danger) 12%, transparent); color: var(--danger);"
      >
        <X class="h-4 w-4" />
        Cancel Queue
      </button>

      {#if wakeLock.active}
        <div
          class="mt-4 inline-flex items-center gap-1.5 rounded-full border px-3.5 py-1 text-[11px] font-semibold"
          style="border-color: color-mix(in srgb, var(--info) 35%, transparent); background: color-mix(in srgb, var(--info) 10%, transparent); color: var(--info);"
        >
          <ShieldCheck class="h-3.5 w-3.5" />
          Screen Wake Lock Active
        </div>
      {/if}
    </section>
  {:else if phase === 'InProgress'}
    <!-- Game Started -->
    <section class="my-auto flex flex-col items-center py-6 text-center">
      <div
        class="mb-4 flex h-16 w-16 items-center justify-center rounded-3xl border"
        style="border-color: color-mix(in srgb, var(--success) 45%, transparent); background: color-mix(in srgb, var(--success) 14%, transparent); color: var(--success);"
      >
        <Gamepad2 class="h-8 w-8" />
      </div>

      <h1 class="text-2xl font-extrabold tracking-tight" style="color: var(--fg-bright);">
        Match Starting
      </h1>
      <p class="mt-1 max-w-xs text-xs" style="color: var(--fg-muted);">
        Head back to your PC. Good luck on the Rift!
      </p>

      {#if lockedChamp}
        <div
          class="t-surface mt-5 flex w-full max-w-xs items-center gap-3.5 rounded-3xl p-4 text-left"
          style="border-color: color-mix(in srgb, var(--accent) 40%, transparent);"
        >
          <ChampAvatar champion={lockedChamp} version={store.ddragonVersion} size="lg" ring="gold" />
          <div class="min-w-0 flex-1">
            <div class="text-xs font-bold" style="color: var(--accent);">
              {formatRoleFull(localSlot?.assignedPosition || '')}
            </div>
            <div class="truncate text-lg font-extrabold" style="color: var(--fg-bright);">
              {lockedChamp.name}
            </div>
            <div class="mt-2 flex items-center gap-1.5">
              <SpellIcon spell={spell1} version={store.ddragonVersion} keyLabel="D" size="sm" />
              <SpellIcon spell={spell2} version={store.ddragonVersion} keyLabel="F" size="sm" />
            </div>
          </div>
        </div>
      {/if}
    </section>
  {:else}
    <!-- Play / Active Lobby Manager -->
    <section class="space-y-3.5">
      {#if lobby}
        <!-- ACTIVE LOBBY CARD -->
        <div class="t-surface space-y-4 rounded-3xl p-4">
          <div class="flex items-start justify-between gap-2">
            <div>
              <div class="flex items-center gap-1.5 text-xs font-semibold" style="color: var(--info);">
                <Swords class="h-3.5 w-3.5" />
                Active Lobby · {lobby.members.length}/{lobby.maxPartySize}
              </div>
              <h1 class="mt-0.5 text-xl font-extrabold tracking-tight" style="color: var(--fg-bright);">
                {lobby.queueName}
              </h1>
            </div>

            <div class="flex items-center gap-1.5">
              <button
                type="button"
                onclick={() => (modePickerOpen = true)}
                class="t-surface-2 rounded-xl px-3 py-2 text-xs font-bold transition active:scale-95"
                style="color: var(--accent);"
              >
                Switch
              </button>
              <button
                type="button"
                onclick={() => store.leaveLobby()}
                title="Leave lobby"
                class="t-surface-2 flex h-8.5 w-8.5 items-center justify-center rounded-xl transition active:scale-95"
                style="color: var(--danger);"
              >
                <LogOut class="h-4 w-4" />
              </button>
            </div>
          </div>

          <!-- Primary / Secondary Role Selector -->
          {#if lobby.hasRoleSelect}
            <div
              class="space-y-2.5 rounded-2xl border p-3"
              style="border-color: var(--border); background: rgba(6, 7, 11, 0.5);"
            >
              <div class="flex items-center justify-between text-xs font-semibold">
                <span style="color: var(--fg-muted);">Role Preferences</span>
                <div class="flex items-center gap-1.5">
                  <button
                    type="button"
                    onclick={() => (editingRoleSlot = 1)}
                    class="rounded-lg px-2.5 py-1 text-[11px] font-bold transition"
                    style={editingRoleSlot === 1
                      ? 'background: var(--accent); color: var(--accent-fg);'
                      : 'background: var(--surface-2); color: var(--fg-muted);'}
                  >
                    1st: {formatRole(localLobbyMember?.firstPosition || 'MIDDLE')}
                  </button>
                  {#if localLobbyMember?.firstPosition !== 'FILL'}
                    <button
                      type="button"
                      onclick={() => (editingRoleSlot = 2)}
                      class="rounded-lg px-2.5 py-1 text-[11px] font-bold transition"
                      style={editingRoleSlot === 2
                        ? 'background: var(--info); color: #05070e;'
                        : 'background: var(--surface-2); color: var(--fg-muted);'}
                    >
                      2nd: {formatRole(localLobbyMember?.secondPosition || 'TOP')}
                    </button>
                  {/if}
                </div>
              </div>

              <div class="grid grid-cols-6 gap-1.5">
                {#each roleChoices as role (role.id)}
                  <button
                    type="button"
                    onclick={() => pickRole(role.id)}
                    class="rounded-xl border py-2 text-[11px] font-extrabold transition active:scale-95"
                    style={role.id === localLobbyMember?.firstPosition
                      ? 'border-color: var(--accent); background: color-mix(in srgb, var(--accent) 18%, transparent); color: var(--accent);'
                      : role.id === localLobbyMember?.secondPosition
                        ? 'border-color: var(--info); background: color-mix(in srgb, var(--info) 16%, transparent); color: var(--info);'
                        : 'border-color: var(--border); background: var(--surface-2); color: var(--fg-muted);'}
                  >
                    {role.label}
                  </button>
                {/each}
              </div>
            </div>
          {/if}

          <!-- Party Members & Pending Invites -->
          <div class="space-y-2">
            <div class="flex items-center justify-between">
              <span
                class="flex items-center gap-1.5 text-xs font-semibold"
                style="color: var(--fg-muted);"
              >
                <Users class="h-3.5 w-3.5" />
                Party
              </span>
              <button
                type="button"
                onclick={() => (friendsOpen = true)}
                class="inline-flex items-center gap-1.5 rounded-xl border px-3 py-1.5 text-xs font-bold transition active:scale-95"
                style="border-color: color-mix(in srgb, var(--info) 40%, transparent); background: color-mix(in srgb, var(--info) 12%, transparent); color: var(--info);"
              >
                <UserPlus class="h-3.5 w-3.5" />
                Invite ({onlineFriendsCount} online)
              </button>
            </div>

            {#each lobby.members as m (m.summonerId)}
              <div
                class="flex items-center justify-between rounded-2xl border px-3.5 py-2.5"
                style="border-color: var(--border); background: rgba(6, 7, 11, 0.45);"
              >
                <div class="flex min-w-0 items-center gap-2.5">
                  {#if m.isLeader}
                    <Crown class="h-4 w-4 shrink-0" style="color: var(--accent);" />
                  {:else}
                    <CheckCircle2 class="h-4 w-4 shrink-0" style="color: var(--success);" />
                  {/if}
                  <span class="truncate text-sm font-semibold" style="color: var(--fg-bright);">
                    {m.summonerName}
                    {#if m.isLocal}
                      <span class="text-xs font-normal" style="color: var(--fg-dim);"> (you)</span>
                    {/if}
                  </span>
                </div>

                {#if lobby.hasRoleSelect && m.firstPosition !== 'UNSELECTED'}
                  <span
                    class="rounded-lg px-2 py-0.5 text-[11px] font-bold"
                    style="background: var(--surface-2); color: var(--fg-muted);"
                  >
                    {formatRole(m.firstPosition)}{m.firstPosition !== 'FILL' &&
                    m.secondPosition !== 'UNSELECTED'
                      ? ` / ${formatRole(m.secondPosition)}`
                      : ''}
                  </span>
                {/if}
              </div>
            {/each}

            {#each lobby.invitations.filter((i) => i.state === 'Pending') as inv (inv.invitationId || inv.toSummonerId)}
              <div
                class="flex items-center justify-between rounded-2xl border border-dashed px-3.5 py-2"
                style="border-color: var(--border-strong); background: rgba(6, 7, 11, 0.3);"
              >
                <span class="truncate text-xs font-medium" style="color: var(--fg-muted);">
                  {inv.toSummonerName}
                </span>
                <span class="text-[11px] font-bold" style="color: var(--accent);">
                  Invited...
                </span>
              </div>
            {/each}
          </div>

          <!-- Primary FIND MATCH CTA -->
          <button
            type="button"
            disabled={!lobby.isLeader || !lobby.canStartActivity || store.busyAction}
            onclick={() => store.startQueue()}
            class="t-btn-accent flex h-14 w-full items-center justify-center gap-2 rounded-2xl text-sm font-extrabold tracking-wide transition active:scale-[0.98] disabled:opacity-45"
          >
            <Play class="h-4.5 w-4.5 fill-current" />
            {lobby.isLeader ? 'Find Match' : 'Waiting for Party Leader...'}
          </button>
        </div>
      {:else}
        <!-- NO LOBBY YET — PLAY / CHOOSE GAME MODE GRID -->
        <div class="t-surface space-y-3.5 rounded-3xl p-4">
          <div class="flex items-center justify-between">
            <div>
              <div class="text-xs font-semibold" style="color: var(--info);">
                Start Playing
              </div>
              <h1 class="mt-0.5 text-lg font-extrabold tracking-tight" style="color: var(--fg-bright);">
                {app.summonerName || 'Summoner Ready'}
              </h1>
            </div>
            <span
              class="inline-flex items-center gap-1 rounded-full px-2.5 py-1 text-[11px] font-bold"
              style="background: color-mix(in srgb, var(--success) 14%, transparent); color: var(--success);"
            >
              <CheckCircle2 class="h-3.5 w-3.5" />
              Synced
            </span>
          </div>

          <div class="grid grid-cols-2 gap-2.5">
            {#each app.availableQueues.slice(0, 6) as q (q.id)}
              <button
                type="button"
                disabled={store.busyAction}
                onclick={() => store.createLobby(q.id)}
                class="t-surface-2 flex flex-col justify-between gap-2.5 rounded-2xl p-3.5 text-left transition active:scale-[0.97] disabled:opacity-50"
              >
                <div class="flex items-center justify-between">
                  <span class="text-sm font-bold" style="color: var(--fg-bright);">{q.shortName}</span>
                  <Swords class="h-4 w-4" style="color: var(--accent);" />
                </div>
                <div class="flex items-center justify-between text-[11px]" style="color: var(--fg-muted);">
                  <span class="truncate">{q.mapName}</span>
                  <span class="font-semibold">1–{q.maxPartySize}</span>
                </div>
              </button>
            {/each}
          </div>
        </div>
      {/if}

      <!-- Top Mastery Preview -->
      {#if app.topMastery.length > 0}
        <div class="t-surface rounded-3xl p-4">
          <div class="mb-3 flex items-center justify-between">
            <span
              class="flex items-center gap-1.5 text-xs font-bold"
              style="color: var(--fg-bright);"
            >
              <Sparkles class="h-4 w-4" style="color: var(--accent);" />
              Top Mastery
            </span>
            <span class="text-[11px]" style="color: var(--fg-dim);">Quick-pick bar</span>
          </div>

          <div class="no-scrollbar flex gap-3 overflow-x-auto pb-1">
            {#each topMasteryPreview as item (item.entry.championId)}
              <div class="flex w-14 shrink-0 flex-col items-center gap-1">
                <ChampAvatar champion={item.champ} version={store.ddragonVersion} size="md" />
                <span
                  class="w-full truncate text-center text-[11px] font-semibold"
                  style="color: var(--fg);"
                >
                  {item.champ?.name ?? `#${item.entry.championId}`}
                </span>
                <span class="font-mono-num text-[10px] font-bold" style="color: var(--accent);">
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
      <section class="t-surface flex items-center justify-between rounded-2xl px-4 py-3">
        <div>
          <div class="text-xs font-bold" style="color: var(--fg-bright);">Flash Key</div>
          <div class="text-[11px]" style="color: var(--fg-muted);">Remembered for 1-tap spells</div>
        </div>

        <div
          class="flex rounded-xl border p-0.5"
          style="border-color: var(--border); background: rgba(6, 7, 11, 0.55);"
        >
          <button
            type="button"
            onclick={() => store.setFlashKey('D')}
            class="min-w-10 rounded-lg px-3 py-1.5 text-xs font-extrabold transition"
            style={store.flashKey === 'D'
              ? 'background: var(--accent); color: var(--accent-fg);'
              : 'color: var(--fg-muted);'}
          >
            D
          </button>
          <button
            type="button"
            onclick={() => store.setFlashKey('F')}
            class="min-w-10 rounded-lg px-3 py-1.5 text-xs font-extrabold transition"
            style={store.flashKey === 'F'
              ? 'background: var(--accent); color: var(--accent-fg);'
              : 'color: var(--fg-muted);'}
          >
            F
          </button>
        </div>
      </section>
    {/if}

    <section class="t-surface flex items-center justify-between rounded-2xl px-4 py-3">
      <div>
        <div class="text-xs font-bold" style="color: var(--fg-bright);">Appearance</div>
        <div class="text-[11px]" style="color: var(--fg-muted);">Obsidian Glass / Hextech Gold</div>
      </div>

      <div
        class="flex rounded-xl border p-0.5"
        style="border-color: var(--border); background: rgba(6, 7, 11, 0.55);"
      >
        <button
          type="button"
          onclick={() => theme.set('obsidian')}
          class="rounded-lg px-3 py-1.5 text-xs font-bold transition"
          style={theme.current === 'obsidian'
            ? 'background: var(--accent); color: var(--accent-fg);'
            : 'color: var(--fg-muted);'}
        >
          Obsidian
        </button>
        <button
          type="button"
          onclick={() => theme.set('hextech')}
          class="rounded-lg px-3 py-1.5 text-xs font-bold transition"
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

<FriendsSheet open={friendsOpen} onclose={() => (friendsOpen = false)} />
<ModePickerSheet
  open={modePickerOpen}
  activeQueueId={lobby?.queueId ?? 0}
  onclose={() => (modePickerOpen = false)}
/>
