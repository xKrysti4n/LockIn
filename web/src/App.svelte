<script lang="ts">
  import { onMount } from 'svelte';
  import ChampSelectView from './components/ChampSelectView.svelte';
  import ChatSheet from './components/ChatSheet.svelte';
  import HeaderBar from './components/HeaderBar.svelte';
  import InviteBanner from './components/InviteBanner.svelte';
  import LobbyQueueView from './components/LobbyQueueView.svelte';
  import MockToolbar from './components/MockToolbar.svelte';
  import PairScreen from './components/PairScreen.svelte';
  import ReadyCheckView from './components/ReadyCheckView.svelte';
  import { pushClient } from './lib/push.svelte';
  import { pwaInstall } from './lib/pwa.svelte';
  import { store } from './lib/store.svelte';
  import { theme } from './lib/theme.svelte';

  onMount(() => {
    theme.init();
    store.init();
    pwaInstall.init();
    void pushClient.init();
  });

  const phase = $derived(
    store.appState
      ? typeof store.appState.phase === 'string'
        ? store.appState.phase
        : store.appState.phase.Other
      : 'None'
  );

  const needsPairing = $derived(!store.token || store.connectionStatus === 'unauthorized');
</script>

<div class="t-bg mx-auto flex min-h-[100dvh] w-full max-w-lg flex-col">
  <HeaderBar />

  {#if needsPairing}
    <PairScreen />
  {:else if store.appState?.lcuConnected && phase === 'ReadyCheck'}
    <ReadyCheckView />
  {:else if store.appState?.lcuConnected && phase === 'ChampSelect'}
    <ChampSelectView />
  {:else}
    <InviteBanner />
    <LobbyQueueView />
  {/if}

  {#if !needsPairing}
    <ChatSheet />
  {/if}

  <MockToolbar />

  {#if store.toast}
    <div
      class="t-radius-md pointer-events-none fixed inset-x-4 top-16 z-50 mx-auto max-w-md border px-4 py-2.5 text-center text-xs font-semibold backdrop-blur-md"
      style={store.toast.kind === 'error'
        ? 'border-color: var(--danger); background: color-mix(in srgb, var(--danger) 18%, var(--bg)); color: var(--danger);'
        : store.toast.kind === 'success'
          ? 'border-color: var(--success); background: color-mix(in srgb, var(--success) 15%, var(--bg)); color: var(--success);'
          : 'border-color: var(--accent); background: var(--surface); color: var(--fg-bright);'}
    >
      {store.toast.message}
    </div>
  {/if}
</div>
