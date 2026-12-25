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

  const ringStyle = $derived(
    ring === 'gold'
      ? 'box-shadow: 0 0 0 2px var(--accent);'
      : ring === 'crimson'
        ? 'box-shadow: 0 0 0 2px var(--danger);'
        : ring === 'hextech'
          ? 'box-shadow: 0 0 0 2px var(--info);'
          : 'box-shadow: 0 0 0 1px var(--border);'
  );

  const initials = $derived(champion?.name ? champion.name.slice(0, 2).toUpperCase() : '?');
</script>

<div
  style="background: var(--surface-2); {ringStyle}"
  class="t-radius-sm relative overflow-hidden select-none {sizeClass} {extraClass}"
>
  {#if champion && !imgFailed}
    <img
      src={championIconUrl(version, champion.key)}
      alt={champion.name}
      loading="lazy"
      decoding="async"
      onerror={() => (imgFailed = true)}
      class="h-full w-full object-cover transition-opacity duration-150 {dimmed
        ? 'opacity-30 grayscale'
        : ''}"
    />
  {:else}
    <div
      class="flex h-full w-full items-center justify-center font-bold tracking-tight {dimmed
        ? 'opacity-40'
        : ''}"
      style="color: var(--fg-muted);"
    >
      {initials}
    </div>
  {/if}

  {#if banned}
    <div class="pointer-events-none absolute inset-0 flex items-center justify-center bg-black/55">
      <div
        class="h-0.5 w-[125%] -rotate-45"
        style="background: var(--danger);"
      ></div>
    </div>
  {/if}
</div>
