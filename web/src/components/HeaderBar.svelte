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
  const isOpenCode = $derived(theme.current === 'opencode');
</script>

<header
  class="safe-top t-header sticky top-0 z-30 flex items-center justify-between px-4 pb-2.5 backdrop-blur-md"
>
  <div class="flex items-center gap-2.5">
    <div
      class="t-radius-sm flex h-8 w-8 items-center justify-center border"
      style="border-color: var(--border-strong); background: var(--surface);"
    >
      {#if isOpenCode}
        <span class="text-xs font-extrabold tracking-tighter" style="color: var(--accent);">
          &gt;_
        </span>
      {:else}
        <svg class="h-4.5 w-4.5" viewBox="0 0 24 24" fill="none">
          <path
            d="M12 2.5L20 7.2V16.8L12 21.5L4 16.8V7.2L12 2.5Z"
            stroke="#c8aa6e"
            stroke-width="1.8"
            stroke-linejoin="round"
          />
          <path
            d="M8.5 12.2L11 14.7L15.8 9.6"
            stroke="#0ac8b9"
            stroke-width="2.1"
            stroke-linecap="round"
            stroke-linejoin="round"
          />
        </svg>
      {/if}
    </div>

    <div class="flex flex-col">
      <div class="flex items-center gap-1.5">
        <span class="text-sm font-bold tracking-tight" style="color: var(--fg-bright);">
          {isOpenCode ? 'lockin' : 'LockIn'}
        </span>
        {#if isMock}
          <span
            class="t-radius-sm px-1.5 py-0.5 text-[10px] font-bold tracking-wider uppercase"
            style="background: color-mix(in srgb, var(--info) 15%, transparent); color: var(--info);"
          >
            {isOpenCode ? '[mock]' : 'Mock'}
          </span>
        {/if}
      </div>

      <div class="flex items-center gap-1.5 text-[11px]" style="color: var(--fg-muted);">
        {#if isConnected}
          <span
            class="inline-block h-1.5 w-1.5 rounded-full"
            style="background: {lcuConnected ? 'var(--success)' : 'var(--warning)'};"
          ></span>
          <span>{lcuConnected ? 'lcu:online' : 'lcu:waiting'}</span>
        {:else if store.connectionStatus === 'connecting'}
          <span
            class="inline-block h-1.5 w-1.5 animate-pulse rounded-full"
            style="background: var(--warning);"
          ></span>
          <span>connecting...</span>
        {:else}
          <WifiOff class="h-3 w-3" style="color: var(--danger);" />
          <span style="color: var(--danger);">offline</span>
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
        title="Install LockIn PWA"
        class="t-radius-sm inline-flex h-8.5 items-center gap-1 border px-2 text-[11px] font-bold transition active:scale-95"
        style="border-color: color-mix(in srgb, var(--accent) 55%, transparent); background: color-mix(in srgb, var(--accent) 14%, transparent); color: var(--accent);"
      >
        <Download class="h-3.5 w-3.5" />
        <span>PWA</span>
      </button>
    {/if}

    {#if store.token && lcuConnected}
      <button
        type="button"
        onclick={() => store.openChat()}
        title="Chat"
        aria-label="Open chat{store.totalUnread > 0 ? ` (${store.totalUnread} unread)` : ''}"
        class="t-radius-sm relative flex h-8.5 w-8.5 items-center justify-center border transition active:scale-95"
        style={store.totalUnread > 0
          ? 'border-color: color-mix(in srgb, var(--accent) 55%, transparent); background: color-mix(in srgb, var(--accent) 14%, transparent); color: var(--accent);'
          : 'border-color: var(--border); background: var(--surface); color: var(--fg-muted);'}
      >
        <MessageSquare class="h-4 w-4" />
        {#if store.totalUnread > 0}
          <span
            class="absolute -top-1.5 -right-1.5 flex h-4 min-w-4 items-center justify-center rounded-full px-1 text-[9px] font-extrabold"
            style="background: var(--accent); color: var(--accent-fg);"
          >
            {store.totalUnread > 9 ? '9+' : store.totalUnread}
          </span>
        {/if}
      </button>
    {/if}

    <button
      type="button"
      onclick={() => theme.toggle()}
      title="Theme: {isOpenCode ? 'OpenCode (click for Hextech)' : 'Hextech (click for OpenCode)'}"
      class="t-radius-sm flex h-8.5 items-center gap-1 border px-2 text-[10px] font-bold tracking-wider uppercase transition active:scale-95"
      style="border-color: var(--border-strong); background: var(--surface); color: var(--accent);"
    >
      <Palette class="h-3.5 w-3.5" />
      <span class="hidden sm:inline">{isOpenCode ? 'OC' : 'HX'}</span>
    </button>

    {#if wakeLock.supported}
      <button
        type="button"
        onclick={() => void wakeLock.setDesired(!wakeLock.desired)}
        title={wakeLock.active ? 'Screen Wake Lock active' : 'Keep screen awake'}
        class="t-radius-sm flex h-8.5 w-8.5 items-center justify-center border transition active:scale-95"
        style={wakeLock.active
          ? 'border-color: color-mix(in srgb, var(--info) 50%, transparent); background: color-mix(in srgb, var(--info) 14%, transparent); color: var(--info);'
          : 'border-color: var(--border); background: var(--surface); color: var(--fg-muted);'}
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
      class="t-radius-sm flex h-8.5 w-8.5 items-center justify-center border transition active:scale-95"
      style={store.soundEnabled
        ? 'border-color: color-mix(in srgb, var(--accent) 40%, transparent); background: color-mix(in srgb, var(--accent) 12%, transparent); color: var(--fg-bright);'
        : 'border-color: var(--border); background: var(--surface); color: var(--fg-dim);'}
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
        class="t-radius-sm flex h-8.5 w-8.5 items-center justify-center border transition active:scale-95"
        style="border-color: var(--border); background: var(--surface); color: var(--fg-muted);"
      >
        <LogOut class="h-4 w-4" />
      </button>
    {/if}
  </div>
</header>
