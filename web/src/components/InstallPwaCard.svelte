<script lang="ts">
  import { Download, PlusSquare, Share, ShieldAlert, Smartphone } from 'lucide-svelte';
  import { pwaInstall } from '../lib/pwa.svelte';
</script>

{#if !pwaInstall.isStandalone}
  <section
    class="t-surface t-radius-md p-3.5"
    style={pwaInstall.canPromptInstall
      ? 'border-color: color-mix(in srgb, var(--accent) 50%, transparent);'
      : ''}
  >
    <div class="flex items-start justify-between gap-3">
      <div class="flex items-start gap-2.5">
        <div
          class="t-radius-sm mt-0.5 flex h-8.5 w-8.5 shrink-0 items-center justify-center border"
          style={pwaInstall.isSecure
            ? 'border-color: color-mix(in srgb, var(--accent) 40%, transparent); background: color-mix(in srgb, var(--accent) 10%, transparent); color: var(--accent);'
            : 'border-color: color-mix(in srgb, var(--warning) 40%, transparent); background: color-mix(in srgb, var(--warning) 10%, transparent); color: var(--warning);'}
        >
          {#if !pwaInstall.isSecure}
            <ShieldAlert class="h-4 w-4" />
          {:else}
            <Smartphone class="h-4 w-4" />
          {/if}
        </div>

        <div class="min-w-0">
          <div
            class="text-[11px] font-bold tracking-wider uppercase"
            style="color: var(--fg-bright);"
          >
            Install Mobile App (PWA)
          </div>

          {#if pwaInstall.canPromptInstall}
            <p class="mt-0.5 text-[11px] leading-relaxed" style="color: var(--fg-muted);">
              Install LockIn to your Home Screen for fullscreen native-like launch.
            </p>
          {:else if !pwaInstall.isSecure}
            <p class="mt-0.5 text-[11px] leading-relaxed" style="color: var(--fg-muted);">
              PWA install requires <strong style="color: var(--fg-bright);">HTTPS</strong>. Run
              <code
                class="t-radius-sm mt-1 block px-2 py-1 text-[10px]"
                style="background: var(--bg); color: var(--info);"
              >
                lockin
              </code>
              (auto Cloudflare HTTPS tunnel) and scan the new QR code.
            </p>
          {:else if pwaInstall.isIos}
            <div class="mt-1 space-y-1 text-[11px]" style="color: var(--fg-muted);">
              <p class="flex items-center gap-1.5">
                <Share class="h-3.5 w-3.5 shrink-0" style="color: var(--info);" />
                <span>1. Tap <strong style="color: var(--fg-bright);">Share</strong> in Safari</span>
              </p>
              <p class="flex items-center gap-1.5">
                <PlusSquare class="h-3.5 w-3.5 shrink-0" style="color: var(--accent);" />
                <span>2. Tap <strong style="color: var(--fg-bright);">Add to Home Screen</strong></span>
              </p>
            </div>
          {:else}
            <p class="mt-0.5 text-[11px] leading-relaxed" style="color: var(--fg-muted);">
              Open browser menu (<strong>⋮</strong>) &rarr; <strong>Install app</strong>.
            </p>
          {/if}
        </div>
      </div>

      {#if pwaInstall.canPromptInstall}
        <button
          type="button"
          disabled={pwaInstall.installing}
          onclick={() => void pwaInstall.promptInstall()}
          class="t-radius-sm t-btn-accent inline-flex shrink-0 items-center gap-1.5 px-3 py-2 text-[11px] font-extrabold uppercase transition active:scale-95 disabled:opacity-50"
        >
          <Download class="h-3.5 w-3.5 stroke-[2.5]" />
          Install
        </button>
      {/if}
    </div>
  </section>
{/if}
