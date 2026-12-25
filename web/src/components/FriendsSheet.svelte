<script lang="ts">
  import { Check, Clock, MessageSquare, RefreshCw, Search, UserPlus, X } from 'lucide-svelte';
  import { store } from '../lib/store.svelte';

  interface Props {
    open: boolean;
    onclose: () => void;
  }

  let { open, onclose }: Props = $props();

  let query = $state('');
  let onlineOnly = $state(true);

  $effect(() => {
    if (open) {
      store.refreshFriends();
    }
  });

  const lobby = $derived(store.appState?.lobby ?? null);
  const memberIds = $derived(new Set((lobby?.members ?? []).map((m) => m.summonerId)));
  const pendingIds = $derived(
    new Set(
      (lobby?.invitations ?? [])
        .filter((i) => i.state === 'Pending')
        .map((i) => i.toSummonerId)
    )
  );

  const friends = $derived.by(() => {
    const all = store.appState?.friends ?? [];
    const q = query.trim().toLowerCase();
    return all.filter((f) => {
      if (onlineOnly && f.availability === 'offline') return false;
      if (q && !f.name.toLowerCase().includes(q)) return false;
      return true;
    });
  });

  function dotColor(avail: string): string {
    if (avail === 'chat') return 'var(--success)';
    if (avail === 'away') return 'var(--warning)';
    if (avail === 'dnd') return 'var(--info)';
    return 'var(--fg-dim)';
  }
</script>

{#if open}
  <div class="fixed inset-0 z-50 flex flex-col justify-end bg-black/75 backdrop-blur-xs">
    <button
      type="button"
      aria-label="Close friends"
      onclick={onclose}
      class="flex-1 cursor-default"
    ></button>

    <div
      class="t-sheet animate-sheet-up safe-bottom flex max-h-[82dvh] flex-col rounded-t-3xl px-4 pt-2.5"
    >
      <div class="mx-auto mb-3 h-1 w-10 rounded-full bg-white/20"></div>
      <div class="mb-3 flex items-center justify-between gap-2">
        <div>
          <h2 class="text-base font-extrabold tracking-tight" style="color: var(--fg-bright);">
            Invite Friends
          </h2>
          <p class="text-[11px]" style="color: var(--fg-muted);">
            {lobby ? lobby.queueName : 'Select a friend to invite'}
          </p>
        </div>

        <div class="flex items-center gap-1.5">
          <button
            type="button"
            onclick={() => store.refreshFriends()}
            title="Refresh friends list"
            class="t-surface-2 t-radius-sm flex h-8.5 w-8.5 items-center justify-center active:scale-95"
            style="color: var(--fg-muted);"
          >
            <RefreshCw class="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            onclick={onclose}
            class="t-surface-2 t-radius-sm flex h-8.5 w-8.5 items-center justify-center"
            style="color: var(--fg-muted);"
          >
            <X class="h-4 w-4" />
          </button>
        </div>
      </div>

      <!-- Search + Online filter -->
      <div class="mb-3 flex items-center gap-2">
        <div class="relative flex-1">
          <Search
            class="pointer-events-none absolute top-1/2 left-3 h-3.5 w-3.5 -translate-y-1/2"
            style="color: var(--fg-dim);"
          />
          <input
            type="search"
            bind:value={query}
            placeholder="search friend..."
            class="t-input w-full py-2 pr-3 pl-8.5 text-xs"
          />
        </div>

        <div
          class="t-radius-sm flex shrink-0 border p-0.5"
          style="border-color: var(--border); background: var(--bg);"
        >
          <button
            type="button"
            onclick={() => (onlineOnly = true)}
            class="t-radius-sm px-2.5 py-1 text-[10px] font-bold"
            style={onlineOnly
              ? 'background: var(--accent); color: var(--accent-fg);'
              : 'color: var(--fg-muted);'}
          >
            Online
          </button>
          <button
            type="button"
            onclick={() => (onlineOnly = false)}
            class="t-radius-sm px-2.5 py-1 text-[10px] font-bold"
            style={!onlineOnly
              ? 'background: var(--accent); color: var(--accent-fg);'
              : 'color: var(--fg-muted);'}
          >
            All
          </button>
        </div>
      </div>

      <!-- Friends List -->
      <div class="flex-1 space-y-1.5 overflow-y-auto pb-3">
        {#if friends.length === 0}
          <div
            class="t-radius-md border py-8 text-center text-xs"
            style="border-color: var(--border); background: var(--bg); color: var(--fg-muted);"
          >
            No matching friends found.
          </div>
        {:else}
          {#each friends as f (f.summonerId)}
            <div
              class="t-radius-md flex items-center justify-between gap-2.5 border px-3 py-2"
              style="border-color: var(--border); background: var(--bg);"
            >
              <div class="flex min-w-0 items-center gap-2.5">
                <span
                  class="h-2 w-2 shrink-0 rounded-full"
                  style="background: {dotColor(f.availability)};"
                ></span>
                <div class="min-w-0">
                  <div class="truncate text-xs font-semibold" style="color: var(--fg-bright);">
                    {f.name}
                  </div>
                  <div class="text-[10px]" style="color: var(--fg-muted);">{f.statusText}</div>
                </div>
              </div>

              <div class="flex shrink-0 items-center gap-1.5">
              {#if f.chatId}
                <button
                  type="button"
                  onclick={() => {
                    onclose();
                    store.openChat(f.chatId);
                  }}
                  title="Message {f.name}"
                  aria-label="Message {f.name}"
                  class="t-surface-2 t-radius-sm flex h-7.5 w-7.5 items-center justify-center transition active:scale-95"
                  style="color: var(--fg-muted);"
                >
                  <MessageSquare class="h-3.5 w-3.5" />
                </button>
              {/if}

              {#if memberIds.has(f.summonerId)}
                <span
                  class="t-radius-sm inline-flex shrink-0 items-center gap-1 px-2 py-1 text-[10px] font-bold uppercase"
                  style="background: color-mix(in srgb, var(--success) 14%, transparent); color: var(--success);"
                >
                  <Check class="h-3 w-3" />
                  In Lobby
                </span>
              {:else if pendingIds.has(f.summonerId)}
                <span
                  class="t-radius-sm inline-flex shrink-0 items-center gap-1 px-2 py-1 text-[10px] font-bold uppercase"
                  style="background: color-mix(in srgb, var(--accent) 14%, transparent); color: var(--accent);"
                >
                  <Clock class="h-3 w-3" />
                  Invited
                </span>
              {:else}
                <button
                  type="button"
                  disabled={f.availability === 'offline'}
                  onclick={() => store.inviteFriend(f.summonerId, f.name)}
                  class="t-radius-sm t-btn-accent inline-flex shrink-0 items-center gap-1 px-2.5 py-1.5 text-[10px] font-extrabold uppercase transition active:scale-95 disabled:opacity-35"
                >
                  <UserPlus class="h-3 w-3" />
                  Invite
                </button>
              {/if}
              </div>
            </div>
          {/each}
        {/if}
      </div>
    </div>
  </div>
{/if}
