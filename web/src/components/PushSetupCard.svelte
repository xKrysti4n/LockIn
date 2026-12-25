<script lang="ts">
  import { Bell, BellOff, BellRing, Lock, Send, Smartphone } from 'lucide-svelte';
  import { pushClient } from '../lib/push.svelte';
</script>

<section class="t-surface t-radius-md p-3.5">
  <div class="flex items-start justify-between gap-3">
    <div class="flex items-start gap-2.5">
      <div
        class="t-radius-sm mt-0.5 flex h-8.5 w-8.5 shrink-0 items-center justify-center border"
        style={pushClient.subscribed
          ? 'border-color: color-mix(in srgb, var(--success) 45%, transparent); background: color-mix(in srgb, var(--success) 12%, transparent); color: var(--success);'
          : 'border-color: var(--border); background: var(--bg); color: var(--accent);'}
      >
        {#if pushClient.subscribed}
          <BellRing class="h-4 w-4" />
        {:else if !pushClient.isSecure}
          <Lock class="h-4 w-4" style="color: var(--fg-muted);" />
        {:else}
          <Bell class="h-4 w-4" />
        {/if}
      </div>

      <div>
        <div
          class="text-[11px] font-bold tracking-wider uppercase"
          style="color: var(--fg-bright);"
        >
          Locked-Screen Push
        </div>
        {#if pushClient.subscribed}
          <p class="mt-0.5 text-[11px]" style="color: var(--success);">
            active — alerts fire while screen is locked
          </p>
        {:else if !pushClient.isSecure}
          <p class="mt-0.5 text-[11px] leading-relaxed" style="color: var(--fg-muted);">
            Requires HTTPS (<code style="color: var(--info);">lockin</code> auto-tunnel). On LAN
            HTTP, Wake Lock keeps screen awake.
          </p>
        {:else if pushClient.isIos && !pushClient.isStandalone}
          <p class="mt-0.5 flex items-start gap-1 text-[11px]" style="color: var(--warning);">
            <Smartphone class="mt-0.5 h-3.5 w-3.5 shrink-0" />
            <span>Add LockIn to Home Screen first to enable iOS Web Push.</span>
          </p>
        {:else if pushClient.supported}
          <p class="mt-0.5 text-[11px]" style="color: var(--fg-muted);">
            Get Ready Check &amp; Your Turn notifications while locked.
          </p>
        {:else}
          <p class="mt-0.5 text-[11px]" style="color: var(--fg-dim);">
            Web Push not supported in this browser.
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
        class="t-radius-sm shrink-0 px-3 py-1.5 text-[11px] font-extrabold uppercase transition active:scale-95 disabled:opacity-45"
        style={pushClient.subscribed
          ? 'border: 1px solid var(--border-strong); background: var(--bg); color: var(--fg-muted);'
          : 'background: var(--info); color: #0a0a0a;'}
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
      class="t-radius-sm mt-3 flex h-9 w-full items-center justify-center gap-1.5 border text-[11px] font-bold uppercase transition active:scale-[0.98] disabled:opacity-45"
      style="border-color: color-mix(in srgb, var(--success) 40%, transparent); background: color-mix(in srgb, var(--success) 10%, transparent); color: var(--success);"
    >
      <Send class="h-3.5 w-3.5" />
      Send Test Push
    </button>
  {/if}
</section>
