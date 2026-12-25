<script lang="ts">
  import { Download, PlusSquare, Share, ShieldAlert, Smartphone } from 'lucide-svelte';
  import { pwaInstall } from '../lib/pwa.svelte';
</script>

{#if !pwaInstall.isStandalone}
  <section
    class="rounded-2xl border p-4 {pwaInstall.canPromptInstall
      ? 'border-[#c8aa6e]/45 bg-gradient-to-br from-[#171d2c] to-[#111520]'
      : 'border-white/[0.08] bg-[#111520]'}"
  >
    <div class="flex items-start justify-between gap-3">
      <div class="flex items-start gap-2.5">
        <div
          class="mt-0.5 flex h-9 w-9 shrink-0 items-center justify-center rounded-xl border {pwaInstall.isSecure
            ? 'border-[#c8aa6e]/35 bg-[#c8aa6e]/12 text-[#f0e6d2]'
            : 'border-amber-400/35 bg-amber-400/10 text-amber-300'}"
        >
          {#if !pwaInstall.isSecure}
            <ShieldAlert class="h-4.5 w-4.5" />
          {:else}
            <Smartphone class="h-4.5 w-4.5" />
          {/if}
        </div>

        <div class="min-w-0">
          <div class="text-xs font-bold tracking-wider text-[#f0e6d2] uppercase">
            Aplikacja na telefon (PWA)
          </div>

          {#if pwaInstall.canPromptInstall}
            <p class="mt-0.5 text-[11px] leading-relaxed text-slate-300">
              Zainstaluj LockIn na ekranie głównym, aby działał na pełnym ekranie jak natywna
              aplikacja.
            </p>
          {:else if !pwaInstall.isSecure}
            <p class="mt-0.5 text-[11px] leading-relaxed text-slate-400">
              Instalacja PWA na Androidzie i iOS wymaga <strong class="text-slate-200">HTTPS</strong>
              (po zwykłym <code class="rounded bg-white/10 px-1 text-[10px]">http://192.168…</code>
              przeglądarka blokuje Service Worker). Uruchom agenta z flagą:
              <code class="mt-1 block rounded-lg bg-[#090b10] px-2 py-1 font-mono text-[10px] text-[#0ac8b9]">
                lockin-agent.exe --tunnel
              </code>
              (zero konta, automatyczny HTTPS) i zeskanuj nowy kod QR.
            </p>
          {:else if pwaInstall.isIos}
            <div class="mt-1 space-y-1 text-[11px] leading-relaxed text-slate-300">
              <p class="flex items-center gap-1.5">
                <Share class="h-3.5 w-3.5 shrink-0 text-[#0ac8b9]" />
                <span>1. Kliknij <strong>Udostępnij</strong> na pasku Safari</span>
              </p>
              <p class="flex items-center gap-1.5">
                <PlusSquare class="h-3.5 w-3.5 shrink-0 text-[#c8aa6e]" />
                <span>2. Wybierz <strong>Dodaj do ekranu początkowego</strong></span>
              </p>
            </div>
          {:else}
            <p class="mt-0.5 text-[11px] leading-relaxed text-slate-400">
              Otwórz menu przeglądarki (<strong class="text-slate-200">⋮</strong>) i wybierz
              <strong class="text-slate-200">Zainstaluj aplikację</strong> lub
              <strong class="text-slate-200">Dodaj do ekranu głównego</strong>.
            </p>
          {/if}
        </div>
      </div>

      {#if pwaInstall.canPromptInstall}
        <button
          type="button"
          disabled={pwaInstall.installing}
          onclick={() => void pwaInstall.promptInstall()}
          class="inline-flex shrink-0 items-center gap-1.5 rounded-xl bg-gradient-to-r from-[#c8aa6e] to-[#a98648] px-3.5 py-2 text-xs font-black text-[#090b10] shadow-md shadow-[#c8aa6e]/20 transition active:scale-95 disabled:opacity-50"
        >
          <Download class="h-3.5 w-3.5 stroke-[2.5]" />
          Zainstaluj
        </button>
      {/if}
    </div>
  </section>
{/if}
