<script lang="ts">
  import { Check, Lock, Palette } from 'lucide-svelte';
  import { store } from '../lib/store.svelte';
  import type { SkinInfo } from '../lib/types';

  interface Props {
    skins: SkinInfo[];
    selectedSkinId: number;
  }

  let { skins, selectedSkinId }: Props = $props();
  let ownedOnly = $state(false);

  const visibleSkins = $derived(ownedOnly ? skins.filter((s) => s.owned) : skins);
  const ownedCount = $derived(skins.filter((s) => s.owned).length);

  function handleSelect(skin: SkinInfo) {
    if (!skin.owned) {
      store.showToast(`${skin.name} is not owned`, 'info');
      return;
    }
    store.selectSkin(skin.id);
  }
</script>

{#if skins.length > 0}
  <section class="rounded-3xl border border-white/[0.08] bg-[#111520] p-4">
    <div class="mb-3 flex items-center justify-between gap-2">
      <div class="flex items-center gap-1.5">
        <Palette class="h-4 w-4 text-[#0ac8b9]" />
        <span class="text-xs font-bold tracking-wider text-[#f0e6d2] uppercase">Skins</span>
        <span class="text-[11px] font-semibold text-slate-500">({ownedCount} owned)</span>
      </div>

      {#if skins.length > ownedCount}
        <button
          type="button"
          onclick={() => (ownedOnly = !ownedOnly)}
          class="rounded-lg border px-2.5 py-1 text-[10px] font-bold transition {ownedOnly
            ? 'border-[#0ac8b9]/50 bg-[#0ac8b9]/15 text-[#6ceee3]'
            : 'border-white/10 bg-[#090b10] text-slate-400'}"
        >
          {ownedOnly ? 'Owned Only' : 'All Skins'}
        </button>
      {/if}
    </div>

    <div class="no-scrollbar -mx-1 flex snap-x snap-mandatory gap-2.5 overflow-x-auto px-1 pb-1">
      {#each visibleSkins as skin (skin.id)}
        <button
          type="button"
          onclick={() => handleSelect(skin)}
          class="group relative w-44 shrink-0 snap-start overflow-hidden rounded-2xl border text-left transition active:scale-[0.97] {skin.id ===
          selectedSkinId
            ? 'border-[#c8aa6e] ring-2 ring-[#c8aa6e]/50'
            : skin.owned
              ? 'border-white/10'
              : 'border-white/[0.06] opacity-60'}"
        >
          <div class="relative aspect-[16/10] w-full bg-[#090b10]">
            {#if skin.splashUrl}
              <img
                src={skin.splashUrl}
                alt={skin.name}
                loading="lazy"
                decoding="async"
                class="h-full w-full object-cover object-top transition duration-200 {skin.owned
                  ? 'group-hover:scale-105'
                  : 'grayscale'}"
              />
            {/if}
            <div
              class="absolute inset-0 bg-gradient-to-t from-[#090b10] via-[#090b10]/20 to-transparent"
            ></div>

            {#if skin.id === selectedSkinId}
              <span
                class="absolute top-2 right-2 inline-flex items-center gap-1 rounded-full bg-[#c8aa6e] px-2 py-0.5 text-[9px] font-black tracking-wider text-[#090b10] uppercase shadow"
              >
                <Check class="h-2.5 w-2.5 stroke-[3]" />
                Equipped
              </span>
            {:else if !skin.owned}
              <span
                class="absolute top-2 right-2 inline-flex h-6 w-6 items-center justify-center rounded-full bg-black/70 text-slate-300"
              >
                <Lock class="h-3 w-3" />
              </span>
            {/if}

            <div class="absolute inset-x-2.5 bottom-2">
              <div class="truncate text-xs font-bold text-white drop-shadow">{skin.name}</div>
            </div>
          </div>
        </button>
      {/each}
    </div>
  </section>
{/if}
