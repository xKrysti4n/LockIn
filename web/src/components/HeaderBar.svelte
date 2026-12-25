<script lang="ts">
  import {
    Download,
    LogOut,
    MessageSquare,
    Palette,
    Sun,
    SunDim,
    Volume2,
    VolumeX,
    WifiOff,
  } from 'lucide-svelte';
  import { pwaInstall } from '../lib/pwa.svelte';
  import { store } from '../lib/store.svelte';
  import { theme } from '../lib/theme.svelte';
  import { wakeLock } from '../lib/wakelock.svelte';

  const isConnected = $derived(store.connectionStatus === 'connected');
  const lcuConnected = $derived(store.appState?.lcuConnected ?? false);
  const isMock = $derived(store.appState?.mode === 'mock');
  const isObsidian = $derived(theme.current === 'obsidian');
</script>

<header class="safe-top t-header sticky top-0 z-30 flex items-center justify-between px-4 pb-3">
  <div class="flex items-center gap-2.5">
    <div
      class="flex h-9 w-9 items-center justify-center rounded-xl shadow-md"
      style="background: linear-gradient(135deg, var(--accent), var(--accent-2)); box-shadow: inset 0 1px 0 rgba(255,255,255,0.35), 0 6px 18px -4px color-mix(in srgb, var(--accent) 55%, transparent);"
    >
      <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none">
        <path
          d="M12 2.5L20 7.2V16.8L12 21.5L4 16.8V7.2L12 2.5Z"
          stroke="#05070e"
          stroke-width="2"
          stroke-linejoin="round"
        />
        <path
          d="M8.5 12.2L11 14.7L15.8 9.6"
          stroke="#05070e"
          stroke-width="2.4"
          stroke-linecap="round"
          stroke-linejoin="round"
        />
      </svg>
    </div>

    <div class="flex flex-col">
      <div class="flex items-center gap-1.5">
        <span class="text-[15px] font-extrabold tracking-tight" style="color: var(--fg-bright);">
          LockIn
        </span>
        {#if isMock}
          <span
            class="rounded-full px-2 py-0.5 text-[10px] font-bold"
            style="background: color-mix(in srgb, var(--info) 16%, transparent); color: var(--info);"
          >
            Mock
          </span>
        {/if}
      </div>

      <div class="flex items-center gap-1.5 text-[11px] font-medium" style="color: var(--fg-muted);">
        {#if isConnected}
          <span
            class="inline-block h-1.5 w-1.5 rounded-full"
            style="background: {lcuConnected ? 'var(--success)' : 'var(--warning)'}; box-shadow: 0 0 8px {lcuConnected ? 'var(--success)' : 'var(--warning)'};"
          ></span>
          <span>{lcuConnected ? 'League Online' : 'Waiting for LoL'}</span>
        {:else if store.connectionStatus === 'connecting'}
          <span
            class="inline-block h-1.5 w-1.5 animate-pulse rounded-full"
            style="background: var(--warning);"
          ></span>
          <span>Connecting...</span>
        {:else}
          <WifiOff class="h-3 w-3" style="color: var(--danger);" />
          <span style="color: var(--danger);">Offline</span>
        {/if}
      </div>
    </div>
  </div>

  <div class="flex items-center gap-1.5">
    {#if pwaInstall.canPromptInstall && !pwaInstall.isStandalone}
      <button
        type="button"
        disabled={pwaInstall.installing}
        onclick={() => void pwaInstall.promptInstall()}
        title="Install LockIn App"
        class="inline-flex h-9 items-center gap-1 rounded-xl border px-2.5 text-[11px] font-bold transition active:scale-95"
        style="border-color: color-mix(in srgb, var(--accent) 45%, transparent); background: color-mix(in srgb, var(--accent) 14%, transparent); color: var(--accent);"
      >
        <Download class="h-3.5 w-3.5" />
        <span>Install</span>
      </button>
    {/if}

    {#if store.token && lcuConnected}
      <button
        type="button"
        onclick={() => store.openChat()}
        title="Friend Chat"
        aria-label="Open chat{store.totalUnread > 0 ? ` (${store.totalUnread} unread)` : ''}"
        class="t-surface-2 relative flex h-9 w-9 items-center justify-center rounded-xl transition active:scale-95"
        style={store.totalUnread > 0
          ? 'border-color: color-mix(in srgb, var(--accent) 55%, transparent); color: var(--accent);'
          : 'color: var(--fg-muted);'}
      >
        <MessageSquare class="h-4 w-4" />
        {#if store.totalUnread > 0}
          <span
            class="absolute -top-1 -right-1 flex h-4.5 min-w-4.5 items-center justify-center rounded-full px-1 text-[10px] font-extrabold shadow-md"
            style="background: linear-gradient(135deg, var(--accent), var(--accent-2)); color: var(--accent-fg);"
          >
            {store.totalUnread > 9 ? '9+' : store.totalUnread}
          </span>
        {/if}
      </button>
    {/if}

    <button
      type="button"
      onclick={() => theme.toggle()}
      title="Theme: {isObsidian ? 'Obsidian Glass (tap for Hextech)' : 'Hextech Gold (tap for Obsidian)'}"
      class="t-surface-2 flex h-9 w-9 items-center justify-center rounded-xl transition active:scale-95"
      style="color: var(--accent);"
    >
      <Palette class="h-4 w-4" />
    </button>

    {#if wakeLock.supported}
      <button
        type="button"
        onclick={() => void wakeLock.setDesired(!wakeLock.desired)}
        title={wakeLock.active ? 'Screen Wake Lock active' : 'Keep screen awake'}
        class="t-surface-2 flex h-9 w-9 items-center justify-center rounded-xl transition active:scale-95"
        style={wakeLock.active
          ? 'border-color: color-mix(in srgb, var(--info) 45%, transparent); color: var(--info);'
          : 'color: var(--fg-muted);'}
      >
        {#if wakeLock.desired}
          <Sun class="h-4 w-4" />
        {:else}
          <SunDim class="h-4 w-4" />
        {/if}
      </button>
    {/if}

    <button
      type="button"
      onclick={() => store.toggleSound()}
      title={store.soundEnabled ? 'Mute sound alerts' : 'Enable sound alerts'}
      class="t-surface-2 flex h-9 w-9 items-center justify-center rounded-xl transition active:scale-95"
      style={store.soundEnabled ? 'color: var(--fg-bright);' : 'color: var(--fg-dim);'}
    >
      {#if store.soundEnabled}
        <Volume2 class="h-4 w-4" />
      {:else}
        <VolumeX class="h-4 w-4" />
      {/if}
    </button>

    {#if store.token}
      <button
        type="button"
        onclick={() => store.disconnectAndForget()}
        title="Unpair device"
        class="t-surface-2 flex h-9 w-9 items-center justify-center rounded-xl transition active:scale-95"
        style="color: var(--fg-muted);"
      >
        <LogOut class="h-4 w-4" />
      </button>
    {/if}
  </div>
</header>
