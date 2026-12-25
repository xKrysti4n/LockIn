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

<main class="flex flex-1 flex-col items-center justify-center gap-4 px-5 py-8">
  <div class="t-surface t-radius-lg w-full max-w-sm p-6">
    <div
      class="t-radius-md mx-auto mb-4 flex h-12 w-12 items-center justify-center border"
      style="border-color: color-mix(in srgb, var(--accent) 40%, transparent); background: color-mix(in srgb, var(--accent) 10%, transparent); color: var(--accent);"
    >
      <QrCode class="h-6 w-6" />
    </div>

    <h1 class="text-center text-lg font-bold" style="color: var(--fg-bright);">
      Pair with LockIn PC
    </h1>
    <p class="mt-2 text-center text-xs leading-relaxed" style="color: var(--fg-muted);">
      Scan the QR code in the LockIn System Tray panel on your PC to connect automatically.
    </p>

    {#if store.connectionStatus === 'unauthorized'}
      <div
        class="t-radius-sm mt-4 border px-3 py-2 text-center text-xs font-medium"
        style="border-color: var(--danger); background: color-mix(in srgb, var(--danger) 12%, transparent); color: var(--danger);"
      >
        Session token rejected. Scan the latest QR code on your PC.
      </div>
    {/if}

    <form onsubmit={submit} class="mt-5 space-y-3">
      <label class="block">
        <span
          class="mb-1.5 block text-[11px] font-bold tracking-wider uppercase"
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
          class="mb-1.5 block text-[11px] font-bold tracking-wider uppercase"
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
            placeholder="Paste 32-char token"
            autocomplete="off"
            autocapitalize="off"
            spellcheck="false"
            class="t-input w-full py-2.5 pr-3 pl-9 text-xs"
          />
        </div>
      </label>

      <button
        type="submit"
        disabled={!tokenInput.trim() || (isHostedStatic && !agentUrlInput.trim())}
        class="t-radius-md t-btn-accent w-full py-3 text-xs font-extrabold tracking-widest uppercase transition active:scale-[0.98] disabled:opacity-40"
      >
        Connect to Agent
      </button>
    </form>
  </div>

  <div class="w-full max-w-sm">
    <InstallPwaCard />
  </div>
</main>
