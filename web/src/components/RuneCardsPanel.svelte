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
  import RoleIcon from './RoleIcon.svelte';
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

  const isAramMode = $derived(assignedPosition?.toLowerCase() === 'aram');

  $effect(() => {
    const pos = assignedPosition?.toLowerCase();
    if (pos === 'aram') {
      selectedRole = 'aram';
    } else if (pos && roles.some((r) => r.key === pos)) {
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

<section class="t-surface t-radius-lg p-3.5">
  <div class="mb-3 flex items-center justify-between gap-2">
    <div class="flex items-center gap-1.5">
      <Sparkles class="h-3.5 w-3.5" style="color: var(--accent);" />
      <span
        class="text-[11px] font-bold tracking-wider uppercase"
        style="color: var(--fg-bright);"
      >
        Meta Runes
      </span>
    </div>

    {#if isAramMode}
      <span
        class="t-radius-sm font-mono-num border px-2 py-0.5 text-[10px] font-medium uppercase"
        style="border-color: var(--border); color: var(--fg-muted);"
      >
        ARAM
      </span>
    {:else}
      <div
        class="t-radius-sm flex border p-0.5"
        style="border-color: var(--border); background: var(--bg);"
      >
        {#each roles as r (r.key)}
          <button
            type="button"
            onclick={() => (selectedRole = r.key)}
            title={r.label}
            aria-label={r.label}
            class="t-radius-sm flex h-6 w-7 items-center justify-center transition"
            style={selectedRole === r.key
              ? 'background: var(--accent); color: var(--accent-fg);'
              : 'color: var(--fg-muted);'}
          >
            <RoleIcon role={r.key} class="h-3.5 w-3.5" />
          </button>
        {/each}
      </div>
    {/if}
  </div>

  {#if loading}
    <div class="space-y-2.5">
      <div class="t-radius-md h-32 animate-pulse" style="background: var(--surface-2);"></div>
    </div>
  {:else if builds.length === 0}
    <div
      class="t-radius-md border p-4 text-center text-xs"
      style="border-color: var(--border); background: var(--bg); color: var(--fg-muted);"
    >
      Select a champion to load meta rune pages.
    </div>
  {:else}
    <div class="space-y-2.5">
      {#each builds as build (build.id)}
        <div
          class="t-radius-md border p-3 transition"
          style={store.lastAppliedBuildId === build.id
            ? 'border-color: var(--success); background: color-mix(in srgb, var(--success) 7%, var(--bg));'
            : 'border-color: var(--border); background: var(--bg);'}
        >
          <!-- Header -->
          <div class="flex items-center justify-between gap-2">
            <div class="flex items-center gap-2">
              <span class="text-xs font-bold" style="color: var(--fg-bright);">{build.label}</span>
              <span
                class="t-radius-sm px-1.5 py-0.5 text-[10px] font-bold"
                style="background: var(--surface-2); color: var(--fg-muted);"
              >
                {build.source}
              </span>
            </div>

            <div class="flex items-center gap-2 text-[11px] tabular-nums">
              {#if build.winRate !== null}
                <span
                  class="font-extrabold"
                  style="color: {build.winRate >= 50 ? 'var(--success)' : 'var(--warning)'};"
                >
                  {build.winRate.toFixed(1)}% WR
                </span>
              {/if}
              {#if build.matches !== null}
                <span style="color: var(--fg-dim);">{formatMatchCount(build.matches)}</span>
              {/if}
            </div>
          </div>

          <!-- Keystone + Trees + Shards -->
          <div class="mt-3 flex items-center gap-3">
            <div class="flex flex-col items-center gap-1">
              <RuneIcon
                icon={findRune(store.runeMap, build.selectedPerkIds[0])?.icon}
                label={findRune(store.runeMap, build.selectedPerkIds[0])?.name ?? 'Keystone'}
                size="lg"
                accent={runeTreeAccent(build.primaryStyleId)}
                keystone
              />
              <span
                class="max-w-16 truncate text-[9px] font-bold"
                style="color: var(--fg-muted);"
              >
                {findRune(store.runeMap, build.selectedPerkIds[0])?.name ?? 'Keystone'}
              </span>
            </div>

            <div class="min-w-0 flex-1 space-y-2">
              <div class="flex items-center gap-1.5">
                <RuneIcon
                  icon={findRuneTree(store.runeTreeMap, build.primaryStyleId)?.icon}
                  label={findRuneTree(store.runeTreeMap, build.primaryStyleId)?.name ?? 'Primary'}
                  size="xs"
                />
                <div class="h-3 w-px" style="background: var(--border-strong);"></div>
                {#each build.selectedPerkIds.slice(1, 4) as perkId, idx (`p-${build.id}-${idx}`)}
                  <RuneIcon
                    icon={findRune(store.runeMap, perkId)?.icon}
                    label={findRune(store.runeMap, perkId)?.name ?? `#${perkId}`}
                    size="sm"
                  />
                {/each}
              </div>

              <div class="flex flex-wrap items-center gap-1.5">
                <RuneIcon
                  icon={findRuneTree(store.runeTreeMap, build.subStyleId)?.icon}
                  label={findRuneTree(store.runeTreeMap, build.subStyleId)?.name ?? 'Secondary'}
                  size="xs"
                />
                <div class="h-3 w-px" style="background: var(--border-strong);"></div>
                {#each build.selectedPerkIds.slice(4, 6) as perkId, idx (`s-${build.id}-${idx}`)}
                  <RuneIcon
                    icon={findRune(store.runeMap, perkId)?.icon}
                    label={findRune(store.runeMap, perkId)?.name ?? `#${perkId}`}
                    size="sm"
                  />
                {/each}
                <div class="h-3 w-px" style="background: var(--border-strong);"></div>
                {#each build.selectedPerkIds.slice(6, 9) as shardId, idx (`sh-${build.id}-${idx}`)}
                  <span
                    class="t-radius-sm border px-1.5 py-0.5 text-[9px] font-bold"
                    style="border-color: var(--border); background: var(--surface); color: var(--fg-muted);"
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
            class="t-radius-sm mt-3 flex h-10.5 w-full items-center justify-center gap-2 text-[11px] font-extrabold tracking-[0.12em] uppercase transition active:scale-[0.98] disabled:opacity-50 {store.lastAppliedBuildId ===
              build.id && appliedPageName
              ? 'border'
              : 't-btn-accent'}"
            style={store.lastAppliedBuildId === build.id && appliedPageName
              ? 'border-color: var(--success); background: color-mix(in srgb, var(--success) 16%, transparent); color: var(--success);'
              : ''}
          >
            {#if store.lastAppliedBuildId === build.id && appliedPageName}
              <Check class="h-4 w-4 stroke-[3]" />
              Applied ({appliedPageName})
            {:else}
              <Download class="h-3.5 w-3.5 stroke-[2.5]" />
              1-Tap Import Runes
            {/if}
          </button>
        </div>
      {/each}
    </div>
  {/if}
</section>
