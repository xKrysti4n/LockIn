<script lang="ts">
  import { championIconUrl } from '../lib/ddragon';
  import type { ChampionInfo } from '../lib/types';

  interface Props {
    champion?: ChampionInfo;
    version: string;
    size?: 'xs' | 'sm' | 'md' | 'lg' | 'full';
    dimmed?: boolean;
    banned?: boolean;
    ring?: 'none' | 'gold' | 'crimson' | 'hextech';
    class?: string;
  }

  let {
    champion,
    version,
    size = 'md',
    dimmed = false,
    banned = false,
    ring = 'none',
    class: extraClass = '',
  }: Props = $props();

  let imgFailed = $state(false);

  $effect(() => {
    // Reset error state whenever champion key changes
    void champion?.key;
    imgFailed = false;
  });

  const sizeClass = $derived(
    size === 'xs'
      ? 'h-7 w-7 text-[10px]'
      : size === 'sm'
        ? 'h-10 w-10 text-xs'
        : size === 'md'
          ? 'h-12 w-12 text-sm'
          : size === 'lg'
            ? 'h-16 w-16 text-base'
            : 'aspect-square w-full text-sm'
  );

  const ringClass = $derived(
    ring === 'gold'
      ? 'ring-2 ring-[#c8aa6e] shadow-[0_0_16px_rgba(200,170,110,0.35)]'
      : ring === 'crimson'
        ? 'ring-2 ring-[#e84057] shadow-[0_0_16px_rgba(232,64,87,0.35)]'
        : ring === 'hextech'
          ? 'ring-2 ring-[#0ac8b9] shadow-[0_0_14px_rgba(10,200,185,0.3)]'
          : 'ring-1 ring-white/10'
  );

  const initials = $derived(
    champion?.name ? champion.name.slice(0, 2).toUpperCase() : '?'
  );
</script>

<div
  class="relative overflow-hidden rounded-xl bg-[#151b29] select-none {sizeClass} {ringClass} {extraClass}"
>
  {#if champion && !imgFailed}
    <img
      src={championIconUrl(version, champion.key)}
      alt={champion.name}
      loading="lazy"
      decoding="async"
      onerror={() => (imgFailed = true)}
      class="h-full w-full object-cover transition-opacity duration-150 {dimmed ? 'opacity-30 grayscale' : ''}"
    />
  {:else}
    <div
      class="flex h-full w-full items-center justify-center bg-gradient-to-br from-[#1b2234] to-[#0f131d] font-bold tracking-tight text-slate-400 {dimmed ? 'opacity-40' : ''}"
    >
      {initials}
    </div>
  {/if}

  {#if banned}
    <div class="pointer-events-none absolute inset-0 flex items-center justify-center bg-black/45">
      <div class="h-0.5 w-[120%] -rotate-45 bg-[#e84057]/90 shadow-sm"></div>
    </div>
  {/if}
</div>
