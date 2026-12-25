<script lang="ts">
  import { Globe, KeyRound, QrCode } from 'lucide-svelte';
  import { store } from '../lib/store.svelte';
  import InstallPwaCard from './InstallPwaCard.svelte';

  let tokenInput = $state(store.token);
  let agentUrlInput = $state(store.agentUrl);

  const isHostedStatic = $derived(
    typeof window !== 'undefined' &&
      (window.location.hostname.endsWith('.github.io') ||
        window.location.hostname.endsWith('.pages.dev'))
  );

  function submit(e: SubmitEvent) {
    e.preventDefault();
    if (!tokenInput.trim()) return;
    void store.connectWithToken(tokenInput.trim(), agentUrlInput.trim());
  }
</script>

<main class="flex flex-1 flex-col items-center justify-center gap-4 px-4 py-8">
  <div class="t-surface t-radius-md w-full max-w-sm p-6">
    <div
      class="t-surface-2 t-radius-sm mb-4 flex h-10 w-10 items-center justify-center"
      style="color: var(--fg-bright);"
    >
      <QrCode class="h-5 w-5" />
    </div>

    <h1 class="text-xl font-medium tracking-tight" style="color: var(--fg-bright);">
      Pair with PC Agent
    </h1>
    <p class="mt-1.5 text-xs leading-relaxed" style="color: var(--fg-muted);">
      Scan the QR code in the LockIn Windows System Tray panel to connect automatically.
    </p>

    {#if store.connectionStatus === 'unauthorized'}
      <div
        class="t-radius-sm mt-4 border px-3 py-2 text-xs"
        style="border-color: var(--danger); color: var(--danger);"
      >
        Session token rejected. Scan the latest QR code on your PC.
      </div>
    {/if}

    <form onsubmit={submit} class="mt-5 space-y-3.5">
      <label class="block">
        <span
          class="font-mono-num mb-1.5 block text-[11px] uppercase tracking-[0.06em]"
          style="color: var(--fg-muted);"
        >
          Agent URL {isHostedStatic ? '' : '(optional)'}
        </span>
        <div class="relative">
          <Globe
            class="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2"
            style="color: var(--fg-dim);"
          />
          <input
            type="url"
            bind:value={agentUrlInput}
            placeholder={isHostedStatic
              ? 'https://your-tunnel.trycloudflare.com'
              : 'Leave blank for same host'}
            autocomplete="off"
            autocapitalize="off"
            spellcheck="false"
            class="t-input w-full py-2.5 pr-3 pl-9 text-xs"
          />
        </div>
      </label>

      <label class="block">
        <span
          class="font-mono-num mb-1.5 block text-[11px] uppercase tracking-[0.06em]"
          style="color: var(--fg-muted);"
        >
          Session Token
        </span>
        <div class="relative">
          <KeyRound
            class="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2"
            style="color: var(--fg-dim);"
          />
          <input
            type="text"
            bind:value={tokenInput}
            placeholder="Paste 32-character token"
            autocomplete="off"
            autocapitalize="off"
            spellcheck="false"
            class="t-input font-mono-num w-full py-2.5 pr-3 pl-9 text-xs"
          />
        </div>
      </label>

      <button
        type="submit"
        disabled={!tokenInput.trim() || (isHostedStatic && !agentUrlInput.trim())}
        class="t-btn-accent t-radius-sm w-full py-3 text-xs font-semibold transition active:scale-[0.98] disabled:opacity-40"
      >
        Connect
      </button>
    </form>
  </div>

  <div class="w-full max-w-sm">
    <InstallPwaCard />
  </div>
</main>
