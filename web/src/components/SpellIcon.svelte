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
  style="background: var(--surface-2); box-shadow: 0 0 0 {active
    ? '2px var(--accent)'
    : '1px var(--border-strong)'};"
  class="t-radius-sm relative shrink-0 overflow-hidden {sizeClass}"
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
    <div
      class="flex h-full w-full items-center justify-center text-[10px] font-bold"
      style="color: var(--fg-muted);"
    >
      {spell?.name?.slice(0, 2).toUpperCase() ?? 'SP'}
    </div>
  {/if}

  {#if keyLabel}
    <span
      class="absolute right-0 bottom-0 px-1 text-[9px] font-extrabold leading-tight"
      style="background: color-mix(in srgb, var(--bg) 92%, transparent); color: var(--accent);"
    >
      {keyLabel}
    </span>
  {/if}
</div>
