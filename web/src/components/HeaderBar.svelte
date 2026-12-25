<script lang="ts">
  import { Download, LogOut, Sun, SunDim, Volume2, VolumeX, Wifi, WifiOff } from 'lucide-svelte';
  import { pwaInstall } from '../lib/pwa.svelte';
  import { store } from '../lib/store.svelte';
  import { wakeLock } from '../lib/wakelock.svelte';

  const isConnected = $derived(store.connectionStatus === 'connected');
  const lcuConnected = $derived(store.appState?.lcuConnected ?? false);
  const isMock = $derived(store.appState?.mode === 'mock');
</script>

<header
  class="safe-top sticky top-0 z-30 flex items-center justify-between border-b border-white/[0.07] bg-[#090b10]/90 px-4 pb-2.5 backdrop-blur-md"
>
  <div class="flex items-center gap-2.5">
    <div
      class="flex h-8 w-8 items-center justify-center rounded-lg border border-[#c8aa6e]/35 bg-[#121826] shadow-inner"
    >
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
    </div>

    <div class="flex flex-col">
      <div class="flex items-center gap-1.5">
        <span class="text-sm font-bold tracking-wide text-[#f0e6d2]">LockIn</span>
        {#if isMock}
          <span
            class="rounded bg-[#0ac8b9]/15 px-1.5 py-0.5 text-[10px] font-bold tracking-wider text-[#0ac8b9] uppercase"
          >
            Mock
          </span>
        {/if}
      </div>

      <div class="flex items-center gap-1.5 text-[11px] text-slate-400">
        {#if isConnected}
          <span
            class="inline-block h-1.5 w-1.5 rounded-full {lcuConnected
              ? 'bg-emerald-400 shadow-[0_0_8px_#34d399]'
              : 'bg-amber-400'}"
          ></span>
          <span>{lcuConnected ? 'LoL Connected' : 'Waiting for LoL'}</span>
        {:else if store.connectionStatus === 'connecting'}
          <span class="inline-block h-1.5 w-1.5 animate-pulse rounded-full bg-amber-400"></span>
          <span>Connecting…</span>
        {:else}
          <WifiOff class="h-3 w-3 text-[#e84057]" />
          <span class="text-[#e84057]">Offline</span>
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
        title="Zainstaluj aplikację LockIn (PWA)"
        class="inline-flex h-9 items-center gap-1 rounded-xl border border-[#c8aa6e]/50 bg-[#c8aa6e]/15 px-2.5 text-[11px] font-extrabold text-[#f0e6d2] transition active:scale-95"
      >
        <Download class="h-3.5 w-3.5 text-[#c8aa6e]" />
        <span>PWA</span>
      </button>
    {/if}

    {#if wakeLock.supported}
      <button
        type="button"
        onclick={() => void wakeLock.setDesired(!wakeLock.desired)}
        title={wakeLock.active ? 'Screen Wake Lock active' : 'Keep screen awake'}
        class="flex h-9 w-9 items-center justify-center rounded-xl border transition active:scale-95 {wakeLock.active
          ? 'border-[#0ac8b9]/40 bg-[#0ac8b9]/15 text-[#0ac8b9]'
          : 'border-white/10 bg-[#111520] text-slate-400'}"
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
      class="flex h-9 w-9 items-center justify-center rounded-xl border transition active:scale-95 {store.soundEnabled
        ? 'border-[#c8aa6e]/35 bg-[#c8aa6e]/12 text-[#f0e6d2]'
        : 'border-white/10 bg-[#111520] text-slate-500'}"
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
        class="flex h-9 w-9 items-center justify-center rounded-xl border border-white/10 bg-[#111520] text-slate-400 transition hover:text-slate-200 active:scale-95"
      >
        <LogOut class="h-4 w-4" />
      </button>
    {:else if isConnected}
      <div class="flex h-9 w-9 items-center justify-center text-emerald-400">
        <Wifi class="h-4 w-4" />
      </div>
    {/if}
  </div>
</header>
