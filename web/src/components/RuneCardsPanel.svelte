<script lang="ts">
  import { Check, Download, Sparkles } from 'lucide-svelte';
  import {
    findRune,
    findRuneTree,
    findShard,
    formatMatchCount,
    runeTreeAccent,
  } from '../lib/ddragon';
  import { store } from '../lib/store.svelte';
  import type { RuneBuild } from '../lib/types';
  import RuneIcon from './RuneIcon.svelte';

  interface Props {
    championId: number;
    championName: string;
    assignedPosition: string;
  }

  let { championId, championName, assignedPosition }: Props = $props();

  const roles = [
    { key: 'top', label: 'TOP' },
    { key: 'jungle', label: 'JGL' },
    { key: 'middle', label: 'MID' },
    { key: 'bottom', label: 'BOT' },
    { key: 'utility', label: 'SUP' },
  ];

  let selectedRole = $state('middle');
  let builds = $state<RuneBuild[]>([]);
  let loading = $state(false);

  $effect(() => {
    const pos = assignedPosition?.toLowerCase();
    if (pos && roles.some((r) => r.key === pos)) {
      selectedRole = pos;
    }
  });

  $effect(() => {
    const cid = championId;
    const role = selectedRole;
    if (cid <= 0) {
      builds = [];
      return;
    }
    let cancelled = false;
    loading = true;
    void store.fetchRunes(cid, role).then((list) => {
      if (!cancelled) {
        builds = list;
        loading = false;
      }
    });
    return () => {
      cancelled = true;
    };
  });

  const appliedPageName = $derived(store.appState?.champSelect?.appliedRunePageName ?? null);
</script>

<section class="rounded-3xl border border-white/[0.08] bg-[#111520] p-4">
  <div class="mb-3 flex items-center justify-between gap-2">
    <div class="flex items-center gap-1.5">
      <Sparkles class="h-4 w-4 text-[#c8aa6e]" />
      <span class="text-xs font-bold tracking-wider text-[#f0e6d2] uppercase">Meta Runes</span>
    </div>

    <!-- Role selector pills -->
    <div class="flex rounded-lg border border-white/10 bg-[#090b10] p-0.5">
      {#each roles as r (r.key)}
        <button
          type="button"
          onclick={() => (selectedRole = r.key)}
          class="rounded-md px-2 py-0.5 text-[10px] font-extrabold transition {selectedRole === r.key
            ? 'bg-[#c8aa6e] text-[#090b10]'
            : 'text-slate-400 hover:text-slate-200'}"
        >
          {r.label}
        </button>
      {/each}
    </div>
  </div>

  {#if loading}
    <div class="space-y-2.5">
      <div class="h-32 animate-pulse rounded-2xl bg-white/[0.05]"></div>
      <div class="h-32 animate-pulse rounded-2xl bg-white/[0.04]"></div>
    </div>
  {:else if builds.length === 0}
    <div class="rounded-2xl border border-white/[0.06] bg-[#0b0e16] p-4 text-center text-xs text-slate-400">
      Select a champion to load meta rune pages.
    </div>
  {:else}
    <div class="space-y-3">
      {#each builds as build (build.id)}
        <div
          class="rounded-2xl border p-3.5 transition {store.lastAppliedBuildId === build.id
            ? 'border-emerald-400/50 bg-emerald-500/[0.06]'
            : 'border-white/[0.08] bg-[#0b0e16]'}"
        >
          <!-- Header: Label + Source + WR/PR stats -->
          <div class="flex items-center justify-between gap-2">
            <div class="flex items-center gap-2">
              <span class="text-xs font-extrabold text-white">{build.label}</span>
              <span
                class="rounded bg-white/[0.07] px-1.5 py-0.5 text-[10px] font-bold text-slate-300"
              >
                {build.source}
              </span>
            </div>

            <div class="flex items-center gap-2 text-[11px] tabular-nums">
              {#if build.winRate !== null}
                <span
                  class="font-extrabold {build.winRate >= 50
                    ? 'text-emerald-300'
                    : 'text-amber-300'}"
                >
                  {build.winRate.toFixed(1)}% WR
                </span>
              {/if}
              {#if build.matches !== null}
                <span class="text-slate-500">{formatMatchCount(build.matches)} games</span>
              {/if}
            </div>
          </div>

          <!-- Keystone + Primary + Secondary + Shards -->
          <div class="mt-3 flex items-center gap-3">
            <!-- Keystone -->
            <div class="flex flex-col items-center gap-1">
              <RuneIcon
                icon={findRune(store.runeMap, build.selectedPerkIds[0])?.icon}
                label={findRune(store.runeMap, build.selectedPerkIds[0])?.name ?? 'Keystone'}
                size="lg"
                accent={runeTreeAccent(build.primaryStyleId)}
                keystone
              />
              <span class="max-w-16 truncate text-[9px] font-bold text-slate-300">
                {findRune(store.runeMap, build.selectedPerkIds[0])?.name ?? 'Keystone'}
              </span>
            </div>

            <!-- Primary + Secondary Rows -->
            <div class="min-w-0 flex-1 space-y-2">
              <!-- Primary sub-runes -->
              <div class="flex items-center gap-1.5">
                <RuneIcon
                  icon={findRuneTree(store.runeTreeMap, build.primaryStyleId)?.icon}
                  label={findRuneTree(store.runeTreeMap, build.primaryStyleId)?.name ?? 'Primary'}
                  size="xs"
                />
                <div class="h-3 w-px bg-white/10"></div>
                {#each build.selectedPerkIds.slice(1, 4) as perkId, idx (`p-${build.id}-${idx}`)}
                  <RuneIcon
                    icon={findRune(store.runeMap, perkId)?.icon}
                    label={findRune(store.runeMap, perkId)?.name ?? `#${perkId}`}
                    size="sm"
                  />
                {/each}
              </div>

              <!-- Secondary runes + Shards -->
              <div class="flex flex-wrap items-center gap-1.5">
                <RuneIcon
                  icon={findRuneTree(store.runeTreeMap, build.subStyleId)?.icon}
                  label={findRuneTree(store.runeTreeMap, build.subStyleId)?.name ?? 'Secondary'}
                  size="xs"
                />
                <div class="h-3 w-px bg-white/10"></div>
                {#each build.selectedPerkIds.slice(4, 6) as perkId, idx (`s-${build.id}-${idx}`)}
                  <RuneIcon
                    icon={findRune(store.runeMap, perkId)?.icon}
                    label={findRune(store.runeMap, perkId)?.name ?? `#${perkId}`}
                    size="sm"
                  />
                {/each}
                <div class="h-3 w-px bg-white/10"></div>
                {#each build.selectedPerkIds.slice(6, 9) as shardId, idx (`sh-${build.id}-${idx}`)}
                  <span
                    class="rounded-md border border-white/10 bg-[#141a29] px-1.5 py-0.5 text-[9px] font-bold text-slate-300"
                  >
                    {findShard(store.shardMap, shardId)?.shortLabel ?? `#${shardId}`}
                  </span>
                {/each}
              </div>
            </div>
          </div>

          <!-- 1-Tap Import CTA -->
          <button
            type="button"
            disabled={store.busyAction}
            onclick={() => store.applyRunes(championName, build)}
            class="mt-3 flex h-11 w-full items-center justify-center gap-2 rounded-xl text-xs font-black tracking-[0.12em] uppercase transition active:scale-[0.98] disabled:opacity-50 {store.lastAppliedBuildId ===
              build.id && appliedPageName
              ? 'border border-emerald-400/45 bg-emerald-500/20 text-emerald-200'
              : 'bg-gradient-to-r from-[#c8aa6e] to-[#a98648] text-[#090b10] shadow-md shadow-[#c8aa6e]/15'}"
          >
            {#if store.lastAppliedBuildId === build.id && appliedPageName}
              <Check class="h-4 w-4 stroke-[3]" />
              Applied ({appliedPageName})
            {:else}
              <Download class="h-4 w-4 stroke-[2.5]" />
              1-Tap Import Runes
            {/if}
          </button>
        </div>
      {/each}
    </div>
  {/if}
</section>
