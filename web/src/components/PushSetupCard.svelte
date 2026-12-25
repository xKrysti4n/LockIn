<script lang="ts">
  import { Bell, BellOff, BellRing, Lock, Send, Smartphone } from 'lucide-svelte';
  import { pushClient } from '../lib/push.svelte';
</script>

<section class="rounded-2xl border border-white/[0.08] bg-[#111520] p-4">
  <div class="flex items-start justify-between gap-3">
    <div class="flex items-start gap-2.5">
      <div
        class="mt-0.5 flex h-9 w-9 shrink-0 items-center justify-center rounded-xl border {pushClient.subscribed
          ? 'border-emerald-400/40 bg-emerald-500/15 text-emerald-300'
          : 'border-white/10 bg-[#0b0e16] text-[#c8aa6e]'}"
      >
        {#if pushClient.subscribed}
          <BellRing class="h-4.5 w-4.5" />
        {:else if !pushClient.isSecure}
          <Lock class="h-4 w-4 text-slate-400" />
        {:else}
          <Bell class="h-4.5 w-4.5" />
        {/if}
      </div>

      <div>
        <div class="text-xs font-bold tracking-wider text-slate-200 uppercase">
          Locked-Screen Push
        </div>
        {#if pushClient.subscribed}
          <p class="mt-0.5 text-[11px] text-emerald-300/90">
            Active — alerts fire even when your phone screen is locked.
          </p>
        {:else if !pushClient.isSecure}
          <p class="mt-0.5 text-[11px] leading-relaxed text-slate-400">
            Requires <span class="font-semibold text-slate-200">HTTPS</span> (e.g.
            <code class="rounded bg-white/10 px-1 py-0.5 text-[10px] text-[#0ac8b9]">
              tailscale serve --bg 8742
            </code>
            or Cloudflare Tunnel). On local HTTP, Wake Lock keeps the screen awake.
          </p>
        {:else if pushClient.isIos && !pushClient.isStandalone}
          <p class="mt-0.5 flex items-start gap-1 text-[11px] leading-relaxed text-amber-200/90">
            <Smartphone class="mt-0.5 h-3.5 w-3.5 shrink-0" />
            <span>
              On iPhone, tap <strong>Share → Add to Home Screen</strong> and open LockIn from the
              Home Screen to unlock iOS Push.
            </span>
          </p>
        {:else if pushClient.supported}
          <p class="mt-0.5 text-[11px] text-slate-400">
            Get Ready Check &amp; Your Turn notifications while your phone is locked.
          </p>
        {:else}
          <p class="mt-0.5 text-[11px] text-slate-500">
            Web Push is not supported in this browser.
          </p>
        {/if}
      </div>
    </div>

    {#if pushClient.supported}
      <button
        type="button"
        disabled={pushClient.busy}
        onclick={() =>
          pushClient.subscribed ? void pushClient.disable() : void pushClient.enable()}
        class="shrink-0 rounded-xl px-3 py-2 text-xs font-extrabold transition active:scale-95 disabled:opacity-45 {pushClient.subscribed
          ? 'border border-white/15 bg-[#0b0e16] text-slate-300'
          : 'bg-gradient-to-r from-[#0ac8b9] to-[#1fd4a6] text-[#071014]'}"
      >
        {#if pushClient.subscribed}
          <span class="inline-flex items-center gap-1">
            <BellOff class="h-3.5 w-3.5" />
            Off
          </span>
        {:else}
          Enable
        {/if}
      </button>
    {/if}
  </div>

  {#if pushClient.subscribed}
    <button
      type="button"
      disabled={pushClient.busy}
      onclick={() => void pushClient.sendTest()}
      class="mt-3 flex h-9 w-full items-center justify-center gap-1.5 rounded-xl border border-emerald-400/30 bg-emerald-500/10 text-xs font-bold text-emerald-200 transition active:scale-[0.98] disabled:opacity-45"
    >
      <Send class="h-3.5 w-3.5" />
      Send Test Push Notification
    </button>
  {/if}
</section>
