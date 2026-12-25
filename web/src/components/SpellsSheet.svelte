<script lang="ts">
  import { ArrowLeftRight, X } from 'lucide-svelte';
  import { findSpell } from '../lib/ddragon';
  import { store } from '../lib/store.svelte';
  import SpellIcon from './SpellIcon.svelte';

  interface Props {
    open: boolean;
    spell1Id: number;
    spell2Id: number;
    onclose: () => void;
  }

  let { open, spell1Id, spell2Id, onclose }: Props = $props();

  let activeSlot = $state<'D' | 'F'>('F');

  // Default focused slot to the non-Flash slot based on preference
  $effect(() => {
    if (open) {
      activeSlot = store.flashKey === 'D' ? 'F' : 'D';
    }
  });

  const spell1 = $derived(findSpell(store.spellMap, spell1Id));
  const spell2 = $derived(findSpell(store.spellMap, spell2Id));
  const spells = $derived(store.catalog?.spells ?? []);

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
  <div class="fixed inset-0 z-50 flex flex-col justify-end bg-black/70 backdrop-blur-xs">
    <button
      type="button"
      aria-label="Close summoner spells"
      onclick={onclose}
      class="flex-1 cursor-default"
    ></button>

    <div
      class="safe-bottom rounded-t-3xl border-t border-white/12 bg-[#111520] px-4 pt-4 shadow-2xl"
    >
      <div class="mb-4 flex items-center justify-between">
        <div>
          <h2 class="text-base font-bold text-[#f0e6d2]">Summoner Spells</h2>
          <p class="text-xs text-slate-400">Tap a slot or pick a spell below</p>
        </div>
        <button
          type="button"
          onclick={onclose}
          class="flex h-9 w-9 items-center justify-center rounded-xl border border-white/10 bg-[#181f30] text-slate-300"
        >
          <X class="h-4 w-4" />
        </button>
      </div>

      <!-- Flash D / F Preference -->
      <div
        class="mb-4 flex items-center justify-between rounded-2xl border border-white/[0.08] bg-[#0b0e16] px-3.5 py-2.5"
      >
        <span class="text-xs font-bold tracking-wider text-slate-300 uppercase">
          Flash Preference
        </span>
        <div class="flex rounded-lg border border-white/10 bg-[#111520] p-0.5">
          <button
            type="button"
            onclick={() => store.setFlashKey('D')}
            class="rounded-md px-3 py-1 text-xs font-extrabold transition {store.flashKey === 'D'
              ? 'bg-[#c8aa6e] text-[#090b10]'
              : 'text-slate-400'}"
          >
            Flash on D
          </button>
          <button
            type="button"
            onclick={() => store.setFlashKey('F')}
            class="rounded-md px-3 py-1 text-xs font-extrabold transition {store.flashKey === 'F'
              ? 'bg-[#c8aa6e] text-[#090b10]'
              : 'text-slate-400'}"
          >
            Flash on F
          </button>
        </div>
      </div>

      <!-- Current D & F Slots + Swap -->
      <div class="mb-4 flex items-center justify-center gap-3">
        <button
          type="button"
          onclick={() => (activeSlot = 'D')}
          class="flex flex-1 items-center gap-2.5 rounded-2xl border p-2.5 transition {activeSlot ===
          'D'
            ? 'border-[#c8aa6e] bg-[#c8aa6e]/12'
            : 'border-white/10 bg-[#0b0e16]'}"
        >
          <SpellIcon
            spell={spell1}
            version={store.ddragonVersion}
            keyLabel="D"
            size="md"
            active={activeSlot === 'D'}
          />
          <div class="min-w-0 text-left">
            <div class="text-[10px] font-bold tracking-wider text-slate-400 uppercase">Slot D</div>
            <div class="truncate text-sm font-bold text-white">{spell1?.name ?? 'Spell 1'}</div>
          </div>
        </button>

        <button
          type="button"
          onclick={swapSlots}
          title="Swap D and F"
          class="flex h-11 w-11 shrink-0 items-center justify-center rounded-xl border border-white/12 bg-[#181f30] text-[#f0e6d2] transition active:scale-90"
        >
          <ArrowLeftRight class="h-4 w-4" />
        </button>

        <button
          type="button"
          onclick={() => (activeSlot = 'F')}
          class="flex flex-1 items-center gap-2.5 rounded-2xl border p-2.5 transition {activeSlot ===
          'F'
            ? 'border-[#c8aa6e] bg-[#c8aa6e]/12'
            : 'border-white/10 bg-[#0b0e16]'}"
        >
          <SpellIcon
            spell={spell2}
            version={store.ddragonVersion}
            keyLabel="F"
            size="md"
            active={activeSlot === 'F'}
          />
          <div class="min-w-0 text-left">
            <div class="text-[10px] font-bold tracking-wider text-slate-400 uppercase">Slot F</div>
            <div class="truncate text-sm font-bold text-white">{spell2?.name ?? 'Spell 2'}</div>
          </div>
        </button>
      </div>

      <!-- Available Spells Grid -->
      <div class="grid grid-cols-5 gap-2 pb-2">
        {#each spells as sp (sp.id)}
          <button
            type="button"
            onclick={() => selectSpell(sp.id)}
            class="flex flex-col items-center gap-1 rounded-xl border p-2 transition active:scale-95 {sp.id === spell1Id || sp.id === spell2Id
              ? 'border-[#0ac8b9]/50 bg-[#0ac8b9]/12'
              : 'border-white/[0.07] bg-[#0b0e16]'}"
          >
            <SpellIcon
              spell={sp}
              version={store.ddragonVersion}
              keyLabel={sp.id === spell1Id ? 'D' : sp.id === spell2Id ? 'F' : undefined}
              size="md"
            />
            <span class="w-full truncate text-center text-[10px] font-semibold text-slate-200">
              {sp.name}
            </span>
          </button>
        {/each}
      </div>
    </div>
  </div>
{/if}
