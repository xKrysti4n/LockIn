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
      {#if lobby}
        <div
          class="t-surface t-radius-pill mb-3 inline-flex items-center gap-1.5 px-3 py-1 text-[11px] font-bold"
          style="color: var(--fg-bright);"
        >
          <Swords class="h-3 w-3" style="color: var(--accent);" />
          {lobby.queueName}
          {#if lobby.members.length > 1}
            <span style="color: var(--fg-muted);">· {lobby.members.length} players</span>
          {/if}
        </div>
      {/if}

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

      <button
        type="button"
        disabled={store.busyAction}
        onclick={() => store.cancelQueue()}
        class="t-radius-md mt-5 inline-flex h-11 items-center justify-center gap-2 border px-6 text-xs font-bold tracking-wider uppercase transition active:scale-95 disabled:opacity-45"
        style="border-color: color-mix(in srgb, var(--danger) 50%, transparent); background: color-mix(in srgb, var(--danger) 10%, transparent); color: var(--danger);"
      >
        <X class="h-4 w-4" />
        Cancel Queue
      </button>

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
    <!-- Play / Active Lobby Manager -->
    <section class="space-y-3">
      {#if lobby}
        <!-- ACTIVE LOBBY CARD -->
        <div class="t-surface t-radius-lg space-y-3.5 p-4">
          <div class="flex items-start justify-between gap-2">
            <div>
              <div
                class="flex items-center gap-1.5 text-[10px] font-bold tracking-wider uppercase"
                style="color: var(--info);"
              >
                <Swords class="h-3 w-3" />
                active_lobby · {lobby.members.length}/{lobby.maxPartySize}
              </div>
              <h1 class="mt-1 text-lg font-extrabold" style="color: var(--fg-bright);">
                {lobby.queueName}
              </h1>
            </div>

            <div class="flex items-center gap-1.5">
              <button
                type="button"
                onclick={() => (modePickerOpen = true)}
                class="t-surface-2 t-radius-sm px-2.5 py-1.5 text-[10px] font-bold uppercase transition active:scale-95"
                style="color: var(--accent);"
              >
                Switch Mode
              </button>
              <button
                type="button"
                onclick={() => store.leaveLobby()}
                title="Leave lobby"
                class="t-surface-2 t-radius-sm flex h-7.5 w-7.5 items-center justify-center transition active:scale-95"
                style="color: var(--danger);"
              >
                <LogOut class="h-3.5 w-3.5" />
              </button>
            </div>
          </div>

          <!-- Primary / Secondary Role Selector (for Draft / Ranked queues) -->
          {#if lobby.hasRoleSelect}
            <div
              class="t-radius-md space-y-2 border p-2.5"
              style="border-color: var(--border); background: var(--bg);"
            >
              <div class="flex items-center justify-between text-[10px] font-bold uppercase">
                <span style="color: var(--fg-muted);">roles</span>
                <div class="flex items-center gap-1.5">
                  <button
                    type="button"
                    onclick={() => (editingRoleSlot = 1)}
                    class="t-radius-sm px-2 py-0.5 transition"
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
                      class="t-radius-sm px-2 py-0.5 transition"
                      style={editingRoleSlot === 2
                        ? 'background: var(--info); color: #0a0a0a;'
                        : 'background: var(--surface-2); color: var(--fg-muted);'}
                    >
                      2nd: {formatRole(localLobbyMember?.secondPosition || 'TOP')}
                    </button>
                  {/if}
                </div>
              </div>

              <div class="grid grid-cols-6 gap-1">
                {#each roleChoices as role (role.id)}
                  <button
                    type="button"
                    onclick={() => pickRole(role.id)}
                    class="t-radius-sm border py-1.5 text-[10px] font-extrabold transition active:scale-95"
                    style={role.id === localLobbyMember?.firstPosition
                      ? 'border-color: var(--accent); background: color-mix(in srgb, var(--accent) 18%, transparent); color: var(--accent);'
                      : role.id === localLobbyMember?.secondPosition
                        ? 'border-color: var(--info); background: color-mix(in srgb, var(--info) 16%, transparent); color: var(--info);'
                        : 'border-color: var(--border); background: var(--surface); color: var(--fg-muted);'}
                  >
                    {role.label}
                  </button>
                {/each}
              </div>
            </div>
          {/if}

          <!-- Party Members & Pending Invites -->
          <div class="space-y-1.5">
            <div class="flex items-center justify-between">
              <span
                class="flex items-center gap-1.5 text-[10px] font-bold tracking-wider uppercase"
                style="color: var(--fg-muted);"
              >
                <Users class="h-3 w-3" />
                party_members
              </span>
              <button
                type="button"
                onclick={() => (friendsOpen = true)}
                class="t-radius-sm inline-flex items-center gap-1 border px-2.5 py-1 text-[10px] font-bold uppercase transition active:scale-95"
                style="border-color: color-mix(in srgb, var(--info) 45%, transparent); background: color-mix(in srgb, var(--info) 12%, transparent); color: var(--info);"
              >
                <UserPlus class="h-3 w-3" />
                Invite ({onlineFriendsCount} online)
              </button>
            </div>

            {#each lobby.members as m (m.summonerId)}
              <div
                class="t-radius-sm flex items-center justify-between border px-3 py-2"
                style="border-color: var(--border); background: var(--bg);"
              >
                <div class="flex min-w-0 items-center gap-2">
                  {#if m.isLeader}
                    <Crown class="h-3.5 w-3.5 shrink-0" style="color: var(--accent);" />
                  {:else}
                    <CheckCircle2 class="h-3.5 w-3.5 shrink-0" style="color: var(--success);" />
                  {/if}
                  <span class="truncate text-xs font-semibold" style="color: var(--fg-bright);">
                    {m.summonerName}
                    {#if m.isLocal}
                      <span class="text-[10px]" style="color: var(--fg-dim);">(you)</span>
                    {/if}
                  </span>
                </div>

                {#if lobby.hasRoleSelect && m.firstPosition !== 'UNSELECTED'}
                  <span class="text-[10px] font-bold" style="color: var(--fg-muted);">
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
                class="t-radius-sm flex items-center justify-between border border-dashed px-3 py-1.5"
                style="border-color: var(--border-strong); background: var(--bg);"
              >
                <span class="truncate text-xs" style="color: var(--fg-muted);">
                  {inv.toSummonerName}
                </span>
                <span class="text-[10px] font-bold uppercase" style="color: var(--accent);">
                  Pending...
                </span>
              </div>
            {/each}
          </div>

          <!-- Primary FIND MATCH CTA -->
          <button
            type="button"
            disabled={!lobby.isLeader || !lobby.canStartActivity || store.busyAction}
            onclick={() => store.startQueue()}
            class="t-radius-md t-btn-accent flex h-13 w-full items-center justify-center gap-2 text-sm font-extrabold tracking-[0.14em] uppercase transition active:scale-[0.98] disabled:opacity-45"
          >
            <Play class="h-4.5 w-4.5 fill-current" />
            {lobby.isLeader ? 'Find Match' : 'Waiting for Leader...'}
          </button>
        </div>
      {:else}
        <!-- NO LOBBY YET — PLAY / CHOOSE GAME MODE GRID -->
        <div class="t-surface t-radius-lg space-y-3 p-4">
          <div class="flex items-center justify-between">
            <div>
              <div
                class="text-[10px] font-bold tracking-wider uppercase"
                style="color: var(--info);"
              >
                select_mode
              </div>
              <h1 class="mt-0.5 text-base font-bold" style="color: var(--fg-bright);">
                {app.summonerName || 'Summoner Ready'}
              </h1>
            </div>
            <span
              class="t-radius-pill inline-flex items-center gap-1 px-2 py-0.5 text-[10px] font-bold uppercase"
              style="background: color-mix(in srgb, var(--success) 14%, transparent); color: var(--success);"
            >
              <CheckCircle2 class="h-3 w-3" />
              synced
            </span>
          </div>

          <div class="grid grid-cols-2 gap-2">
            {#each app.availableQueues.slice(0, 6) as q (q.id)}
              <button
                type="button"
                disabled={store.busyAction}
                onclick={() => store.createLobby(q.id)}
                class="t-radius-md flex flex-col justify-between gap-2 border p-3 text-left transition active:scale-[0.97] disabled:opacity-50"
                style="border-color: var(--border); background: var(--bg);"
              >
                <div class="flex items-center justify-between">
                  <span class="text-xs font-bold" style="color: var(--fg-bright);">{q.shortName}</span>
                  <Swords class="h-3.5 w-3.5" style="color: var(--accent);" />
                </div>
                <div class="flex items-center justify-between text-[10px]" style="color: var(--fg-muted);">
                  <span class="truncate">{q.mapName}</span>
                  <span>1-{q.maxPartySize}p</span>
                </div>
              </button>
            {/each}
          </div>
        </div>
      {/if}

      <!-- Top Mastery Preview -->
      {#if app.topMastery.length > 0}
        <div class="t-surface t-radius-lg p-3.5">
          <div class="mb-2.5 flex items-center justify-between">
            <span
              class="flex items-center gap-1.5 text-[11px] font-bold tracking-wider uppercase"
              style="color: var(--fg-bright);"
            >
              <Sparkles class="h-3.5 w-3.5" style="color: var(--accent);" />
              top_mastery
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
          <div
            class="text-[11px] font-bold tracking-wider uppercase"
            style="color: var(--fg-bright);"
          >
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

    <section class="t-surface t-radius-md flex items-center justify-between px-3.5 py-2.5">
      <div>
        <div
          class="text-[11px] font-bold tracking-wider uppercase"
          style="color: var(--fg-bright);"
        >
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

<FriendsSheet open={friendsOpen} onclose={() => (friendsOpen = false)} />
<ModePickerSheet
  open={modePickerOpen}
  activeQueueId={lobby?.queueId ?? 0}
  onclose={() => (modePickerOpen = false)}
/>
