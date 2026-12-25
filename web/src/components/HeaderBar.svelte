<script lang="ts">
  import {
    Download,
    LogOut,
    MessageSquare,
    Moon,
    Sun,
    Volume2,
    VolumeX,
    WifiOff,
  } from 'lucide-svelte';
  import { pwaInstall } from '../lib/pwa.svelte';
  import { store } from '../lib/store.svelte';
  import { theme } from '../lib/theme.svelte';

  const isConnected = $derived(store.connectionStatus === 'connected');
  const lcuConnected = $derived(store.appState?.lcuConnected ?? false);
  const isMock = $derived(store.appState?.mode === 'mock');
  const isDark = $derived(theme.current === 'dark');
</script>

<header class="safe-top t-header sticky top-0 z-30 flex h-14 items-center justify-between px-4">
  <div class="flex items-center gap-2.5">
    <!-- OpenCode-style 4:5 geometric monochrome mark -->
    <svg class="h-5 w-4 shrink-0" viewBox="0 0 16 20" fill="none">
      <rect x="1" y="1" width="14" height="18" stroke="var(--fg-bright)" stroke-width="1.6" />
      <rect x="4.5" y="6.5" width="7" height="7" fill="var(--fg-bright)" />
    </svg>

    <div class="flex items-center gap-2">
      <span
        class="font-mono-num text-[14px] font-semibold tracking-tight"
        style="color: var(--fg-bright);"
      >
        lockin
      </span>

      {#if isMock}
        <span
          class="font-mono-num border px-1.5 py-0.5 text-[10px] font-medium"
          style="border-color: var(--border); color: var(--fg-muted);"
        >
          mock
        </span>
      {/if}

      <span class="flex items-center gap-1.5 text-[11px]" style="color: var(--fg-muted);">
        {#if isConnected}
          <span
            class="inline-block h-1.5 w-1.5 rounded-full"
            style="background: {lcuConnected ? 'var(--success)' : 'var(--warning)'};"
          ></span>
          <span class="hidden sm:inline">{lcuConnected ? 'online' : 'waiting'}</span>
        {:else if store.connectionStatus === 'connecting'}
          <span
            class="inline-block h-1.5 w-1.5 animate-pulse rounded-full"
            style="background: var(--warning);"
          ></span>
        {:else}
          <WifiOff class="h-3 w-3" style="color: var(--danger);" />
        {/if}
      </span>
    </div>
  </div>

  <div class="flex items-center gap-1.5">
    {#if pwaInstall.canPromptInstall && !pwaInstall.isStandalone}
      <button
        type="button"
        disabled={pwaInstall.installing}
        onclick={() => void pwaInstall.promptInstall()}
        title="Install LockIn App"
        class="t-surface-2 t-radius-sm inline-flex h-8 items-center gap-1 px-2 text-[11px] font-medium transition active:scale-95"
        style="color: var(--fg-bright);"
      >
        <Download class="h-3.5 w-3.5" />
        <span>App</span>
      </button>
    {/if}

    {#if store.token && lcuConnected}
      <button
        type="button"
        onclick={() => store.openChat()}
        title="Friend Chat"
        aria-label="Open chat{store.totalUnread > 0 ? ` (${store.totalUnread} unread)` : ''}"
        class="t-surface-2 t-radius-sm relative inline-flex h-8 items-center gap-1.5 px-2.5 text-xs font-medium transition active:scale-95"
        style="color: var(--fg-bright);"
      >
        <MessageSquare class="h-3.5 w-3.5" />
        {#if store.totalUnread > 0}
          <span class="font-mono-num text-[11px] font-semibold">{store.totalUnread}</span>
        {/if}
      </button>
    {/if}

    <button
      type="button"
      onclick={() => theme.toggle()}
      title="Switch to {isDark ? 'Light' : 'Dark'} monochrome"
      class="t-surface-2 t-radius-sm flex h-8 w-8 items-center justify-center transition active:scale-95"
      style="color: var(--fg);"
    >
      {#if isDark}
        <Sun class="h-3.5 w-3.5" />
      {:else}
        <Moon class="h-3.5 w-3.5" />
      {/if}
    </button>

    <button
      type="button"
      onclick={() => store.toggleSound()}
      title={store.soundEnabled ? 'Mute sound alerts' : 'Enable sound alerts'}
      class="t-surface-2 t-radius-sm flex h-8 w-8 items-center justify-center transition active:scale-95"
      style="color: {store.soundEnabled ? 'var(--fg-bright)' : 'var(--fg-dim)'};"
    >
      {#if store.soundEnabled}
        <Volume2 class="h-3.5 w-3.5" />
      {:else}
        <VolumeX class="h-3.5 w-3.5" />
      {/if}
    </button>

    {#if store.token}
      <button
        type="button"
        onclick={() => store.disconnectAndForget()}
        title="Unpair device"
        class="t-surface-2 t-radius-sm flex h-8 w-8 items-center justify-center transition active:scale-95"
        style="color: var(--fg-muted);"
      >
        <LogOut class="h-3.5 w-3.5" />
      </button>
    {/if}
  </div>
</header>
