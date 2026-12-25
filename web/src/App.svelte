<script lang="ts">
  import { onMount } from 'svelte';
  import ChampSelectView from './components/ChampSelectView.svelte';
  import HeaderBar from './components/HeaderBar.svelte';
  import LobbyQueueView from './components/LobbyQueueView.svelte';
  import MockToolbar from './components/MockToolbar.svelte';
  import PairScreen from './components/PairScreen.svelte';
  import ReadyCheckView from './components/ReadyCheckView.svelte';
  import { pushClient } from './lib/push.svelte';
  import { pwaInstall } from './lib/pwa.svelte';
  import { store } from './lib/store.svelte';

  onMount(() => {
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

<div class="mx-auto flex min-h-[100dvh] w-full max-w-lg flex-col bg-[#090b10]">
  <HeaderBar />

  {#if needsPairing}
    <PairScreen />
  {:else if store.appState?.lcuConnected && phase === 'ReadyCheck'}
    <ReadyCheckView />
  {:else if store.appState?.lcuConnected && phase === 'ChampSelect'}
    <ChampSelectView />
  {:else}
    <LobbyQueueView />
  {/if}

  <MockToolbar />

  {#if store.toast}
    <div
      class="pointer-events-none fixed inset-x-4 top-16 z-50 mx-auto max-w-md rounded-2xl border px-4 py-2.5 text-center text-xs font-semibold shadow-xl backdrop-blur-md {store
        .toast.kind === 'error'
        ? 'border-[#e84057]/50 bg-[#2a1017]/95 text-[#ff9aa8]'
        : store.toast.kind === 'success'
          ? 'border-emerald-400/50 bg-[#0d241c]/95 text-emerald-200'
          : 'border-[#c8aa6e]/40 bg-[#151b29]/95 text-[#f0e6d2]'}"
    >
      {store.toast.message}
    </div>
  {/if}
</div>
