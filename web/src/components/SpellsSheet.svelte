<script lang="ts">
  import { ArrowLeftRight, X } from 'lucide-svelte';
  import { findSpell } from '../lib/ddragon';
  import { store } from '../lib/store.svelte';
  import SpellIcon from './SpellIcon.svelte';

  interface Props {
    open: boolean;
    spell1Id: number;
    spell2Id: number;
    isAram?: boolean;
    onclose: () => void;
  }

  let { open, spell1Id, spell2Id, isAram = false, onclose }: Props = $props();

  let activeSlot = $state<'D' | 'F'>('F');

  $effect(() => {
    if (open) {
      activeSlot = store.flashKey === 'D' ? 'F' : 'D';
    }
  });

  const spell1 = $derived(findSpell(store.spellMap, spell1Id));
  const spell2 = $derived(findSpell(store.spellMap, spell2Id));
  const ARAM_SPELL_ORDER = [4, 32, 13, 21, 7, 3, 6, 14, 1];
  const spells = $derived.by(() => {
    const all = store.catalog?.spells ?? [];
    if (!isAram) return all.filter((s) => s.id !== 32 && s.id !== 13);
    return all
      .filter((s) => ARAM_SPELL_ORDER.includes(s.id))
      .sort((a, b) => ARAM_SPELL_ORDER.indexOf(a.id) - ARAM_SPELL_ORDER.indexOf(b.id));
  });

  function selectSpell(id: number) {
    if (activeSlot === 'D') {
      if (id === spell2Id) {
        store.setSpells(spell2Id, spell1Id);
      } else {
        store.setSpells(id, spell2Id);
      }
    } else {
      if (id === spell1Id) {
        store.setSpells(spell2Id, spell1Id);
      } else {
        store.setSpells(spell1Id, id);
      }
    }
  }

  function swapSlots() {
    store.setSpells(spell2Id, spell1Id);
  }
</script>

{#if open}
  <div class="fixed inset-0 z-50 flex flex-col justify-end bg-black/75 backdrop-blur-xs">
    <button
      type="button"
      aria-label="Close summoner spells"
      onclick={onclose}
      class="flex-1 cursor-default"
    ></button>

    <div
      class="t-sheet animate-sheet-up safe-bottom rounded-t-3xl px-4 pt-2.5"
    >
      <div class="mx-auto mb-3 h-1 w-10 rounded-full bg-white/20"></div>
      <div class="mb-3.5 flex items-center justify-between">
        <div>
          <h2 class="text-base font-extrabold tracking-tight" style="color: var(--fg-bright);">
            Summoner Spells
          </h2>
          <p class="text-[11px]" style="color: var(--fg-muted);">Tap a slot or pick a spell</p>
        </div>
        <button
          type="button"
          onclick={onclose}
          class="t-surface-2 t-radius-sm flex h-8.5 w-8.5 items-center justify-center"
          style="color: var(--fg-muted);"
        >
          <X class="h-4 w-4" />
        </button>
      </div>

      <!-- Flash D / F Preference -->
      <div
        class="t-radius-md mb-3.5 flex items-center justify-between border px-3 py-2"
        style="border-color: var(--border); background: var(--bg);"
      >
        <span class="text-[11px] font-bold tracking-wider uppercase" style="color: var(--fg);">
          Flash Key
        </span>
        <div
          class="t-radius-sm flex border p-0.5"
          style="border-color: var(--border); background: var(--surface);"
        >
          <button
            type="button"
            onclick={() => store.setFlashKey('D')}
            class="t-radius-sm px-2.5 py-1 text-[11px] font-extrabold transition"
            style={store.flashKey === 'D'
              ? 'background: var(--accent); color: var(--accent-fg);'
              : 'color: var(--fg-muted);'}
          >
            Flash D
          </button>
          <button
            type="button"
            onclick={() => store.setFlashKey('F')}
            class="t-radius-sm px-2.5 py-1 text-[11px] font-extrabold transition"
            style={store.flashKey === 'F'
              ? 'background: var(--accent); color: var(--accent-fg);'
              : 'color: var(--fg-muted);'}
          >
            Flash F
          </button>
        </div>
      </div>

      <!-- Current D & F Slots + Swap -->
      <div class="mb-3.5 flex items-center justify-center gap-2.5">
        <button
          type="button"
          onclick={() => (activeSlot = 'D')}
          class="t-radius-md flex flex-1 items-center gap-2.5 border p-2.5 transition"
          style={activeSlot === 'D'
            ? 'border-color: var(--accent); background: color-mix(in srgb, var(--accent) 10%, var(--bg));'
            : 'border-color: var(--border); background: var(--bg);'}
        >
          <SpellIcon
            spell={spell1}
            version={store.ddragonVersion}
            keyLabel="D"
            size="md"
            active={activeSlot === 'D'}
          />
          <div class="min-w-0 text-left">
            <div class="text-[10px] font-bold uppercase" style="color: var(--fg-dim);">Slot D</div>
            <div class="truncate text-xs font-bold" style="color: var(--fg-bright);">
              {spell1?.name ?? 'Spell 1'}
            </div>
          </div>
        </button>

        <button
          type="button"
          onclick={swapSlots}
          title="Swap D and F"
          class="t-surface-2 t-radius-sm flex h-10 w-10 shrink-0 items-center justify-center transition active:scale-90"
          style="color: var(--accent);"
        >
          <ArrowLeftRight class="h-4 w-4" />
        </button>

        <button
          type="button"
          onclick={() => (activeSlot = 'F')}
          class="t-radius-md flex flex-1 items-center gap-2.5 border p-2.5 transition"
          style={activeSlot === 'F'
            ? 'border-color: var(--accent); background: color-mix(in srgb, var(--accent) 10%, var(--bg));'
            : 'border-color: var(--border); background: var(--bg);'}
        >
          <SpellIcon
            spell={spell2}
            version={store.ddragonVersion}
            keyLabel="F"
            size="md"
            active={activeSlot === 'F'}
          />
          <div class="min-w-0 text-left">
            <div class="text-[10px] font-bold uppercase" style="color: var(--fg-dim);">Slot F</div>
            <div class="truncate text-xs font-bold" style="color: var(--fg-bright);">
              {spell2?.name ?? 'Spell 2'}
            </div>
          </div>
        </button>
      </div>

      <!-- Available Spells Grid -->
      <div class="grid grid-cols-5 gap-1.5 pb-2">
        {#each spells as sp (sp.id)}
          <button
            type="button"
            onclick={() => selectSpell(sp.id)}
            class="t-radius-sm flex flex-col items-center gap-1 border p-1.5 transition active:scale-95"
            style={sp.id === spell1Id || sp.id === spell2Id
              ? 'border-color: var(--info); background: color-mix(in srgb, var(--info) 12%, var(--bg));'
              : 'border-color: var(--border); background: var(--bg);'}
          >
            <SpellIcon
              spell={sp}
              version={store.ddragonVersion}
              keyLabel={sp.id === spell1Id ? 'D' : sp.id === spell2Id ? 'F' : undefined}
              size="md"
            />
            <span class="w-full truncate text-center text-[10px] font-medium" style="color: var(--fg);">
              {sp.name}
            </span>
          </button>
        {/each}
      </div>
    </div>
  </div>
{/if}
