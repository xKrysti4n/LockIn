<script lang="ts">
  import { spellIconUrl } from '../lib/ddragon';
  import type { SpellInfo } from '../lib/types';

  interface Props {
    spell?: SpellInfo;
    version: string;
    keyLabel?: 'D' | 'F';
    size?: 'sm' | 'md' | 'lg';
    active?: boolean;
  }

  let { spell, version, keyLabel, size = 'md', active = false }: Props = $props();
  let imgFailed = $state(false);

  $effect(() => {
    void spell?.key;
    imgFailed = false;
  });

  const sizeClass = $derived(
    size === 'sm' ? 'h-8 w-8' : size === 'lg' ? 'h-12 w-12' : 'h-10 w-10'
  );
</script>

<div
  class="relative shrink-0 overflow-hidden rounded-lg bg-[#151b29] {sizeClass} {active
    ? 'ring-2 ring-[#c8aa6e]'
    : 'ring-1 ring-white/15'}"
>
  {#if spell && !imgFailed}
    <img
      src={spellIconUrl(version, spell.key)}
      alt={spell.name}
      loading="lazy"
      onerror={() => (imgFailed = true)}
      class="h-full w-full object-cover"
    />
  {:else}
    <div class="flex h-full w-full items-center justify-center text-[10px] font-bold text-slate-300">
      {spell?.name?.slice(0, 2).toUpperCase() ?? 'SP'}
    </div>
  {/if}

  {#if keyLabel}
    <span
      class="absolute right-0 bottom-0 rounded-tl-md bg-[#090b10]/90 px-1 py-0.2 text-[9px] font-extrabold leading-tight text-[#f0e6d2]"
    >
      {keyLabel}
    </span>
  {/if}
</div>
