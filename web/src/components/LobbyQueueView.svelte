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
    UserPlus,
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
  import RoleIcon from './RoleIcon.svelte';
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
  {#if store.connectionStatus !== 'connected'}
    <!-- Not connected to PC agent -->
    <section class="t-surface t-radius-md my-auto p-6">
      <div
        class="t-surface-2 t-radius-sm mb-4 flex h-10 w-10 items-center justify-center"
        style="color: var(--danger);"
      >
        <Monitor class="h-5 w-5" />
      </div>

      <h1 class="text-xl font-medium tracking-tight" style="color: var(--fg-bright);">
        {store.connectionStatus === 'connecting' ? 'Connecting to PC...' : 'Disconnected from PC'}
      </h1>
      <p class="mt-2 text-xs leading-relaxed" style="color: var(--fg-muted);">
        {#if store.connectionStatus === 'connecting'}
          Opening live bridge to LockIn on Windows...
        {:else}
          Could not reach your PC agent. If LockIn restarted, scan the latest QR code in the
          Windows System Tray panel.
        {/if}
      </p>

      <div
        class="font-mono-num mt-5 inline-flex items-center gap-2 border px-2.5 py-1 text-[11px]"
        style="border-color: var(--border); color: var(--fg-muted);"
      >
        <span
          class="h-1.5 w-1.5 animate-pulse rounded-full"
          style="background: {store.connectionStatus === 'connecting' ? 'var(--warning)' : 'var(--danger)'};"
        ></span>
        {store.connectionStatus === 'connecting' ? 'reconnecting...' : 'retrying websocket...'}
      </div>
    </section>
  {:else if !app || !app.lcuConnected}
    <!-- Waiting for LoL client -->
    <section class="t-surface t-radius-md my-auto p-6">
      <div
        class="t-surface-2 t-radius-sm mb-4 flex h-10 w-10 items-center justify-center"
        style="color: var(--fg-bright);"
      >
        <Monitor class="h-5 w-5" />
      </div>

      <h1 class="text-xl font-medium tracking-tight" style="color: var(--fg-bright);">
        Waiting for League Client
      </h1>
      <p class="mt-2 text-xs leading-relaxed" style="color: var(--fg-muted);">
        Connected to your PC. Launch League of Legends on Windows and LockIn attaches automatically.
      </p>

      <div
        class="font-mono-num mt-5 inline-flex items-center gap-2 border px-2.5 py-1 text-[11px]"
        style="border-color: var(--border); color: var(--fg-muted);"
      >
        <span
          class="h-1.5 w-1.5 animate-pulse rounded-full"
          style="background: var(--warning);"
        ></span>
        scanning LeagueClientUx.exe
      </div>
    </section>
  {:else if phase === 'Matchmaking'}
    <!-- Active Queue -->
    <section class="t-surface t-radius-md my-auto flex flex-col gap-6 p-5">
      <div class="flex items-center justify-between border-b pb-3" style="border-color: var(--border);">
        <span class="font-mono-num text-[11px] uppercase tracking-[0.08em]" style="color: var(--fg-muted);">
          In Queue
        </span>
        {#if lobby}
          <span class="text-xs font-medium" style="color: var(--fg-bright);">
            {lobby.queueName}
          </span>
        {/if}
      </div>

      <div class="py-4">
        <div
          class="font-mono-num text-6xl font-normal tracking-tighter"
          style="color: var(--fg-bright);"
        >
          {formatSecondsMMSS(store.queueElapsedSec)}
        </div>
        <div class="mt-2 flex items-center gap-3 text-xs" style="color: var(--fg-muted);">
          {#if app.queue && app.queue.estimatedQueueTime > 0}
            <span class="font-mono-num inline-flex items-center gap-1">
              <Clock class="h-3.5 w-3.5" />
              est {formatSecondsMMSS(app.queue.estimatedQueueTime)}
            </span>
          {/if}
          {#if wakeLock.active}
            <span class="inline-flex items-center gap-1" style="color: var(--success);">
              <ShieldCheck class="h-3.5 w-3.5" />
              wake lock
            </span>
          {/if}
        </div>
      </div>

      <button
        type="button"
        disabled={store.busyAction}
        onclick={() => store.cancelQueue()}
        class="t-surface-2 t-radius-sm flex h-11 w-full items-center justify-center gap-2 text-xs font-medium transition active:scale-[0.98] disabled:opacity-45"
        style="color: var(--danger);"
      >
        <X class="h-4 w-4" />
        Cancel Queue
      </button>
    </section>
  {:else if phase === 'InProgress'}
    <!-- Game Started -->
    <section class="t-surface t-radius-md my-auto p-5">
      <div class="flex items-center gap-2 text-xs font-medium" style="color: var(--success);">
        <Gamepad2 class="h-4 w-4" />
        Match Starting
      </div>
      <h1 class="mt-2 text-2xl font-medium tracking-tight" style="color: var(--fg-bright);">
        Head back to your PC.
      </h1>

      {#if lockedChamp}
        <div
          class="t-surface-2 t-radius-sm mt-4 flex items-center gap-3 p-3"
        >
          <ChampAvatar champion={lockedChamp} version={store.ddragonVersion} size="lg" ring="none" />
          <div class="min-w-0 flex-1">
            <div class="font-mono-num text-[11px] uppercase" style="color: var(--fg-muted);">
              {formatRoleFull(localSlot?.assignedPosition || '')}
            </div>
            <div class="truncate text-base font-medium" style="color: var(--fg-bright);">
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
    <!-- Play / Active Lobby Manager -->
    <section class="space-y-4">
      {#if lobby}
        <!-- ACTIVE LOBBY -->
        <div class="t-surface t-radius-md space-y-4 p-4">
          <div class="flex items-start justify-between gap-2 border-b pb-3.5" style="border-color: var(--border);">
            <div>
              <div
                class="font-mono-num text-[11px] tracking-[0.06em] uppercase"
                style="color: var(--fg-dim);"
              >
                01 / Lobby · {lobby.members.length}/{lobby.maxPartySize}
              </div>
              <h1
                class="mt-1 text-2xl font-medium tracking-tight"
                style="color: var(--fg-bright); letter-spacing: -0.03em;"
              >
                {lobby.queueName}
              </h1>
            </div>

            <div class="flex items-center gap-1.5">
              <button
                type="button"
                onclick={() => (modePickerOpen = true)}
                class="t-surface-2 t-radius-sm px-2.5 py-1.5 text-xs font-medium transition active:scale-95"
                style="color: var(--fg-bright);"
              >
                Switch
              </button>
              <button
                type="button"
                onclick={() => store.leaveLobby()}
                title="Leave lobby"
                class="t-surface-2 t-radius-sm flex h-8 w-8 items-center justify-center transition active:scale-95"
                style="color: var(--fg-muted);"
              >
                <LogOut class="h-3.5 w-3.5" />
              </button>
            </div>
          </div>

          <!-- Primary / Secondary Role Selector -->
          {#if lobby.hasRoleSelect}
            <div class="space-y-2">
              <div class="flex items-center justify-between text-xs">
                <span class="font-mono-num text-[11px] uppercase" style="color: var(--fg-dim);">
                  Roles
                </span>
                <div class="flex items-center gap-1.5">
                  <button
                    type="button"
                    onclick={() => (editingRoleSlot = 1)}
                    title="Primary: {formatRoleFull(localLobbyMember?.firstPosition || 'MIDDLE')}"
                    class="t-radius-sm font-mono-num inline-flex items-center gap-1 border px-2 py-0.5 text-[11px] font-medium transition"
                    style={editingRoleSlot === 1
                      ? 'background: var(--accent); color: var(--accent-fg); border-color: var(--accent);'
                      : 'border-color: var(--border); color: var(--fg-muted);'}
                  >
                    <span>1</span>
                    <RoleIcon role={localLobbyMember?.firstPosition || 'MIDDLE'} class="h-3.5 w-3.5" />
                  </button>
                  {#if localLobbyMember?.firstPosition !== 'FILL'}
                    <button
                      type="button"
                      onclick={() => (editingRoleSlot = 2)}
                      title="Secondary: {formatRoleFull(localLobbyMember?.secondPosition || 'TOP')}"
                      class="t-radius-sm font-mono-num inline-flex items-center gap-1 border px-2 py-0.5 text-[11px] font-medium transition"
                      style={editingRoleSlot === 2
                        ? 'background: var(--accent); color: var(--accent-fg); border-color: var(--accent);'
                        : 'border-color: var(--border); color: var(--fg-muted);'}
                    >
                      <span>2</span>
                      <RoleIcon role={localLobbyMember?.secondPosition || 'TOP'} class="h-3.5 w-3.5" />
                    </button>
                  {/if}
                </div>
              </div>

              <div class="grid grid-cols-6 gap-1">
                {#each roleChoices as role (role.id)}
                  <button
                    type="button"
                    onclick={() => pickRole(role.id)}
                    title={formatRoleFull(role.id)}
                    aria-label={formatRoleFull(role.id)}
                    class="t-radius-sm flex items-center justify-center border py-2.5 transition active:scale-95"
                    style={role.id === localLobbyMember?.firstPosition
                      ? 'background: var(--accent); color: var(--accent-fg); border-color: var(--accent);'
                      : role.id === localLobbyMember?.secondPosition
                        ? 'background: var(--surface-2); color: var(--fg-bright); border-color: var(--border-strong);'
                        : 'background: var(--bg); color: var(--fg-muted); border-color: var(--border);'}
                  >
                    <RoleIcon role={role.id} class="h-4.5 w-4.5" />
                  </button>
                {/each}
              </div>
            </div>
          {/if}

          <!-- Party Members & Pending Invites -->
          <div class="space-y-2 border-t pt-3.5" style="border-color: var(--border);">
            <div class="flex items-center justify-between">
              <span class="font-mono-num text-[11px] uppercase" style="color: var(--fg-dim);">
                Party
              </span>
              <button
                type="button"
                onclick={() => (friendsOpen = true)}
                class="t-surface-2 t-radius-sm inline-flex items-center gap-1.5 px-2.5 py-1 text-xs font-medium transition active:scale-95"
                style="color: var(--fg-bright);"
              >
                <UserPlus class="h-3.5 w-3.5" />
                Invite ({onlineFriendsCount})
              </button>
            </div>

            {#each lobby.members as m (m.summonerId)}
              <div
                class="t-radius-sm flex items-center justify-between border px-3 py-2"
                style="border-color: var(--border); background: var(--bg);"
              >
                <div class="flex min-w-0 items-center gap-2">
                  {#if m.isLeader}
                    <Crown class="h-3.5 w-3.5 shrink-0" style="color: var(--fg-bright);" />
                  {:else}
                    <CheckCircle2 class="h-3.5 w-3.5 shrink-0" style="color: var(--success);" />
                  {/if}
                  <span class="truncate text-sm font-medium" style="color: var(--fg-bright);">
                    {m.summonerName}
                    {#if m.isLocal}
                      <span class="text-xs" style="color: var(--fg-dim);"> (you)</span>
                    {/if}
                  </span>
                </div>

                {#if lobby.hasRoleSelect && m.firstPosition !== 'UNSELECTED'}
                  <span
                    class="inline-flex items-center gap-1.5"
                    style="color: var(--fg-muted);"
                    title="{formatRole(m.firstPosition)}{m.firstPosition !== 'FILL' && m.secondPosition !== 'UNSELECTED' ? ` / ${formatRole(m.secondPosition)}` : ''}"
                  >
                    <RoleIcon role={m.firstPosition} class="h-3.5 w-3.5" />
                    {#if m.firstPosition !== 'FILL' && m.secondPosition !== 'UNSELECTED'}
                      <span style="color: var(--fg-dim);">/</span>
                      <RoleIcon role={m.secondPosition} class="h-3.5 w-3.5" />
                    {/if}
                  </span>
                {/if}
              </div>
            {/each}

            {#each lobby.invitations.filter((i) => i.state === 'Pending') as inv (inv.invitationId || inv.toSummonerId)}
              <div
                class="t-radius-sm flex items-center justify-between border border-dashed px-3 py-2"
                style="border-color: var(--border-strong); background: var(--bg);"
              >
                <span class="truncate text-xs" style="color: var(--fg-muted);">
                  {inv.toSummonerName}
                </span>
                <span class="font-mono-num text-[11px]" style="color: var(--fg-dim);">
                  pending
                </span>
              </div>
            {/each}
          </div>

          <!-- Primary FIND MATCH CTA (Stark Monochrome Inverted) -->
          <button
            type="button"
            disabled={!lobby.isLeader || !lobby.canStartActivity || store.busyAction}
            onclick={() => store.startQueue()}
            class="t-btn-accent t-radius-sm flex h-12 w-full items-center justify-center gap-2 text-sm font-semibold transition active:scale-[0.98] disabled:opacity-40"
          >
            <Play class="h-4 w-4 fill-current" />
            {lobby.isLeader ? 'Find Match' : 'Waiting for Leader'}
          </button>
        </div>
      {:else}
        <!-- NO LOBBY YET — GAME MODE GRID -->
        <div class="t-surface t-radius-md space-y-3.5 p-4">
          <div class="flex items-center justify-between border-b pb-3" style="border-color: var(--border);">
            <div>
              <div class="font-mono-num text-[11px] uppercase" style="color: var(--fg-dim);">
                01 / Select Mode
              </div>
              <h1 class="mt-0.5 text-lg font-medium tracking-tight" style="color: var(--fg-bright);">
                {app.summonerName || 'Summoner Ready'}
              </h1>
            </div>
            <span class="font-mono-num text-[11px]" style="color: var(--success);">synced</span>
          </div>

          <div class="grid grid-cols-2 gap-2">
            {#each app.availableQueues.slice(0, 6) as q (q.id)}
              <button
                type="button"
                disabled={store.busyAction}
                onclick={() => store.createLobby(q.id)}
                class="t-radius-sm flex flex-col justify-between gap-2 border p-3 text-left transition active:scale-[0.98] disabled:opacity-50"
                style="border-color: var(--border); background: var(--bg);"
              >
                <span class="text-sm font-medium" style="color: var(--fg-bright);">{q.shortName}</span>
                <div class="flex items-center justify-between text-[11px]" style="color: var(--fg-dim);">
                  <span class="truncate">{q.mapName}</span>
                  <span class="font-mono-num">1-{q.maxPartySize}</span>
                </div>
              </button>
            {/each}
          </div>
        </div>
      {/if}

      <!-- Top Mastery Preview -->
      {#if app.topMastery.length > 0}
        <div class="t-surface t-radius-md p-4">
          <div class="mb-3 flex items-center justify-between">
            <span class="font-mono-num text-[11px] uppercase" style="color: var(--fg-dim);">
              02 / Top Mastery
            </span>
            <span class="font-mono-num text-[11px]" style="color: var(--fg-dim);">quick-pick</span>
          </div>

          <div class="no-scrollbar flex gap-2.5 overflow-x-auto pb-1">
            {#each topMasteryPreview as item (item.entry.championId)}
              <div class="flex w-14 shrink-0 flex-col items-center gap-1">
                <ChampAvatar champion={item.champ} version={store.ddragonVersion} size="md" />
                <span
                  class="w-full truncate text-center text-[11px]"
                  style="color: var(--fg-bright);"
                >
                  {item.champ?.name ?? `#${item.entry.championId}`}
                </span>
                <span class="font-mono-num text-[10px]" style="color: var(--fg-dim);">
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
  <div class="space-y-2">
    {#if app?.lcuConnected}
      <section class="t-surface t-radius-md flex items-center justify-between px-3.5 py-2.5">
        <div>
          <div class="text-xs font-medium" style="color: var(--fg-bright);">Flash Key</div>
          <div class="text-[11px]" style="color: var(--fg-dim);">1-tap spell swap</div>
        </div>

        <div
          class="t-radius-sm flex border p-0.5"
          style="border-color: var(--border); background: var(--bg);"
        >
          <button
            type="button"
            onclick={() => store.setFlashKey('D')}
            class="t-radius-sm font-mono-num min-w-9 px-2.5 py-1 text-xs font-medium transition"
            style={store.flashKey === 'D'
              ? 'background: var(--accent); color: var(--accent-fg);'
              : 'color: var(--fg-muted);'}
          >
            D
          </button>
          <button
            type="button"
            onclick={() => store.setFlashKey('F')}
            class="t-radius-sm font-mono-num min-w-9 px-2.5 py-1 text-xs font-medium transition"
            style={store.flashKey === 'F'
              ? 'background: var(--accent); color: var(--accent-fg);'
              : 'color: var(--fg-muted);'}
          >
            F
          </button>
        </div>
      </section>
    {/if}

    <section class="t-surface t-radius-md flex items-center justify-between px-3.5 py-2.5">
      <div>
        <div class="text-xs font-medium" style="color: var(--fg-bright);">Theme</div>
        <div class="text-[11px]" style="color: var(--fg-dim);">Monochrome Dark / Light</div>
      </div>

      <div
        class="t-radius-sm flex border p-0.5"
        style="border-color: var(--border); background: var(--bg);"
      >
        <button
          type="button"
          onclick={() => theme.set('dark')}
          class="t-radius-sm px-2.5 py-1 text-xs font-medium transition"
          style={theme.current === 'dark'
            ? 'background: var(--accent); color: var(--accent-fg);'
            : 'color: var(--fg-muted);'}
        >
          Dark
        </button>
        <button
          type="button"
          onclick={() => theme.set('light')}
          class="t-radius-sm px-2.5 py-1 text-xs font-medium transition"
          style={theme.current === 'light'
            ? 'background: var(--accent); color: var(--accent-fg);'
            : 'color: var(--fg-muted);'}
        >
          Light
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
