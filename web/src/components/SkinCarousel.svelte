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
  <section class="t-surface t-radius-lg p-3.5">
    <div class="mb-2.5 flex items-center justify-between gap-2">
      <div class="flex items-center gap-1.5">
        <Palette class="h-3.5 w-3.5" style="color: var(--info);" />
        <span
          class="text-[11px] font-bold tracking-wider uppercase"
          style="color: var(--fg-bright);"
        >
          skins
        </span>
        <span class="text-[10px] font-semibold" style="color: var(--fg-dim);">
          ({ownedCount} owned)
        </span>
      </div>

      {#if skins.length > ownedCount}
        <button
          type="button"
          onclick={() => (ownedOnly = !ownedOnly)}
          class="t-radius-sm border px-2 py-0.5 text-[10px] font-bold transition"
          style={ownedOnly
            ? 'border-color: var(--info); background: color-mix(in srgb, var(--info) 14%, transparent); color: var(--info);'
            : 'border-color: var(--border); background: var(--bg); color: var(--fg-muted);'}
        >
          {ownedOnly ? 'Owned Only' : 'All Skins'}
        </button>
      {/if}
    </div>

    <div class="no-scrollbar -mx-1 flex snap-x snap-mandatory gap-2 overflow-x-auto px-1 pb-1">
      {#each visibleSkins as skin (skin.id)}
        <button
          type="button"
          onclick={() => handleSelect(skin)}
          style={skin.id === selectedSkinId
            ? 'border-color: var(--accent); box-shadow: 0 0 0 1px var(--accent);'
            : 'border-color: var(--border);'}
          class="t-radius-md group relative w-44 shrink-0 snap-start overflow-hidden border text-left transition active:scale-[0.97] {skin.owned
            ? ''
            : 'opacity-55'}"
        >
          <div class="relative aspect-[16/10] w-full" style="background: var(--bg);">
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
              class="absolute inset-0 bg-gradient-to-t from-black/90 via-black/25 to-transparent"
            ></div>

            {#if skin.id === selectedSkinId}
              <span
                class="t-radius-sm absolute top-1.5 right-1.5 inline-flex items-center gap-1 px-1.5 py-0.5 text-[9px] font-extrabold tracking-wider uppercase"
                style="background: var(--accent); color: var(--accent-fg);"
              >
                <Check class="h-2.5 w-2.5 stroke-[3]" />
                Equipped
              </span>
            {:else if !skin.owned}
              <span
                class="t-radius-sm absolute top-1.5 right-1.5 inline-flex h-5.5 w-5.5 items-center justify-center bg-black/75 text-slate-300"
              >
                <Lock class="h-3 w-3" />
              </span>
            {/if}

            <div class="absolute inset-x-2 bottom-1.5">
              <div class="truncate text-[11px] font-bold text-white drop-shadow">{skin.name}</div>
            </div>
          </div>
        </button>
      {/each}
    </div>
  </section>
{/if}
