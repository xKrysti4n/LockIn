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
  <div
    class="w-full max-w-sm rounded-3xl border border-white/10 bg-[#111520] p-6 shadow-2xl shadow-black/60"
  >
    <div
      class="mx-auto mb-4 flex h-14 w-14 items-center justify-center rounded-2xl border border-[#c8aa6e]/35 bg-[#c8aa6e]/10 text-[#c8aa6e]"
    >
      <QrCode class="h-7 w-7" />
    </div>

    <h1 class="text-center text-xl font-bold text-[#f0e6d2]">Pair with LockIn PC</h1>
    <p class="mt-2 text-center text-sm leading-relaxed text-slate-400">
      Scan the QR code shown by <code class="text-xs text-[#0ac8b9]">lockin-agent.exe</code> on your
      PC to connect automatically, or paste the details below.
    </p>

    {#if store.connectionStatus === 'unauthorized'}
      <div
        class="mt-4 rounded-xl border border-[#e84057]/40 bg-[#e84057]/12 px-3.5 py-2.5 text-center text-xs font-medium text-[#ff8796]"
      >
        Session token was rejected. Scan the latest QR code on your PC.
      </div>
    {/if}

    <form onsubmit={submit} class="mt-5 space-y-3">
      <label class="block">
        <span class="mb-1.5 block text-xs font-semibold tracking-wider text-slate-400 uppercase">
          Agent URL {isHostedStatic ? '' : '(Optional)'}
        </span>
        <div class="relative">
          <Globe
            class="pointer-events-none absolute top-1/2 left-3.5 h-4 w-4 -translate-y-1/2 text-slate-500"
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
            class="w-full rounded-xl border border-white/10 bg-[#090b10] py-3 pr-3.5 pl-10 font-mono text-xs text-slate-100 placeholder:text-slate-600 focus:border-[#c8aa6e] focus:outline-none"
          />
        </div>
      </label>

      <label class="block">
        <span class="mb-1.5 block text-xs font-semibold tracking-wider text-slate-400 uppercase">
          Session Token
        </span>
        <div class="relative">
          <KeyRound
            class="pointer-events-none absolute top-1/2 left-3.5 h-4 w-4 -translate-y-1/2 text-slate-500"
          />
          <input
            type="text"
            bind:value={tokenInput}
            placeholder="Paste 32-char token"
            autocomplete="off"
            autocapitalize="off"
            spellcheck="false"
            class="w-full rounded-xl border border-white/10 bg-[#090b10] py-3 pr-3.5 pl-10 font-mono text-sm text-slate-100 placeholder:text-slate-600 focus:border-[#c8aa6e] focus:outline-none"
          />
        </div>
      </label>

      <button
        type="submit"
        disabled={!tokenInput.trim() || (isHostedStatic && !agentUrlInput.trim())}
        class="w-full rounded-xl bg-gradient-to-r from-[#c8aa6e] to-[#a98648] py-3.5 text-sm font-extrabold tracking-wide text-[#090b10] uppercase shadow-lg shadow-[#c8aa6e]/20 transition active:scale-[0.98] disabled:opacity-40"
      >
        Connect to Agent
      </button>
    </form>
  </div>

  <div class="w-full max-w-sm">
    <InstallPwaCard />
  </div>
</main>
