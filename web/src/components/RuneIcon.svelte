<script lang="ts">
  import { runeIconUrl } from '../lib/ddragon';

  interface Props {
    icon?: string;
    label: string;
    size?: 'xs' | 'sm' | 'md' | 'lg';
    accent?: string;
    keystone?: boolean;
  }

  let { icon, label, size = 'sm', accent = '#c8aa6e', keystone = false }: Props = $props();
  let imgFailed = $state(false);

  $effect(() => {
    void icon;
    imgFailed = false;
  });

  const sizeClass = $derived(
    size === 'xs'
      ? 'h-6 w-6 text-[9px]'
      : size === 'md'
        ? 'h-9 w-9 text-xs'
        : size === 'lg'
          ? 'h-12 w-12 text-sm'
          : 'h-7 w-7 text-[10px]'
  );
</script>

<div
  title={label}
  style={keystone ? `box-shadow: 0 0 18px ${accent}44; border-color: ${accent};` : ''}
  class="relative flex shrink-0 items-center justify-center overflow-hidden rounded-full bg-[#0d121d] {sizeClass} {keystone
    ? 'border-2 p-0.5'
    : 'border border-white/15 p-0.5'}"
>
  {#if icon && !imgFailed}
    <img
      src={runeIconUrl(icon)}
      alt={label}
      loading="lazy"
      decoding="async"
      onerror={() => (imgFailed = true)}
      class="h-full w-full object-contain"
    />
  {:else}
    <span class="font-bold text-slate-300">{label.slice(0, 2).toUpperCase()}</span>
  {/if}
</div>
