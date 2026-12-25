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
  <div class="t-surface w-full max-w-sm rounded-3xl p-6">
    <div
      class="mx-auto mb-4 flex h-14 w-14 items-center justify-center rounded-2xl"
      style="background: linear-gradient(135deg, color-mix(in srgb, var(--accent) 22%, transparent), color-mix(in srgb, var(--info) 16%, transparent)); border: 1px solid color-mix(in srgb, var(--accent) 35%, transparent); color: var(--accent);"
    >
      <QrCode class="h-7 w-7" />
    </div>

    <h1 class="text-center text-xl font-extrabold tracking-tight" style="color: var(--fg-bright);">
      Pair with LockIn PC
    </h1>
    <p class="mt-2 text-center text-xs leading-relaxed" style="color: var(--fg-muted);">
      Scan the QR code in the LockIn System Tray panel on your PC to connect instantly.
    </p>

    {#if store.connectionStatus === 'unauthorized'}
      <div
        class="mt-4 rounded-xl border px-3.5 py-2.5 text-center text-xs font-semibold"
        style="border-color: color-mix(in srgb, var(--danger) 45%, transparent); background: color-mix(in srgb, var(--danger) 12%, transparent); color: var(--danger);"
      >
        Session token rejected. Scan the latest QR code on your PC.
      </div>
    {/if}

    <form onsubmit={submit} class="mt-5 space-y-3.5">
      <label class="block">
        <span class="mb-1.5 block text-xs font-semibold" style="color: var(--fg-muted);">
          Agent URL {isHostedStatic ? '' : '(optional)'}
        </span>
        <div class="relative">
          <Globe
            class="pointer-events-none absolute top-1/2 left-3.5 h-4 w-4 -translate-y-1/2"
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
            class="t-input w-full py-3 pr-3.5 pl-10 text-xs"
          />
        </div>
      </label>

      <label class="block">
        <span class="mb-1.5 block text-xs font-semibold" style="color: var(--fg-muted);">
          Session Token
        </span>
        <div class="relative">
          <KeyRound
            class="pointer-events-none absolute top-1/2 left-3.5 h-4 w-4 -translate-y-1/2"
            style="color: var(--fg-dim);"
          />
          <input
            type="text"
            bind:value={tokenInput}
            placeholder="Paste 32-character token"
            autocomplete="off"
            autocapitalize="off"
            spellcheck="false"
            class="t-input font-mono-num w-full py-3 pr-3.5 pl-10 text-xs"
          />
        </div>
      </label>

      <button
        type="submit"
        disabled={!tokenInput.trim() || (isHostedStatic && !agentUrlInput.trim())}
        class="t-btn-accent mt-1 w-full rounded-2xl py-3.5 text-sm font-extrabold transition active:scale-[0.98] disabled:opacity-40"
      >
        Connect to PC
      </button>
    </form>
  </div>

  <div class="w-full max-w-sm">
    <InstallPwaCard />
  </div>
</main>
