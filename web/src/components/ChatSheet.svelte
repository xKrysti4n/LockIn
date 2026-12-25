<script lang="ts">
  import { ArrowLeft, MessageSquare, Search, SendHorizontal, X } from 'lucide-svelte';
  import { tick } from 'svelte';
  import { store } from '../lib/store.svelte';
  import type { FriendInfo } from '../lib/types';

  let draft = $state('');
  let query = $state('');
  let scroller: HTMLDivElement | null = $state(null);
  let inputEl: HTMLInputElement | null = $state(null);

  const chats = $derived(store.appState?.chats ?? []);
  const friends = $derived(store.appState?.friends ?? []);
  const active = $derived(
    store.activeChatId ? (chats.find((c) => c.id === store.activeChatId) ?? null) : null
  );
  const activeFriend = $derived(
    store.activeChatId ? (friends.find((f) => f.chatId === store.activeChatId) ?? null) : null
  );
  const activeName = $derived(active?.name ?? activeFriend?.name ?? 'Chat');
  const messages = $derived(active?.messages ?? []);

  const friendByChatId = $derived(new Map(friends.map((f) => [f.chatId, f])));

  // Friends you can start a new conversation with (online first, no existing conversation)
  const startable = $derived.by(() => {
    const existing = new Set(chats.map((c) => c.id));
    const q = query.trim().toLowerCase();
    return friends.filter(
      (f) =>
        f.chatId &&
        !existing.has(f.chatId) &&
        f.availability !== 'offline' &&
        (!q || f.name.toLowerCase().includes(q))
    );
  });

  const filteredChats = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return q ? chats.filter((c) => c.name.toLowerCase().includes(q)) : chats;
  });

  // Auto-scroll to newest message
  $effect(() => {
    void messages.length;
    void store.activeChatId;
    void tick().then(() => {
      if (scroller) scroller.scrollTop = scroller.scrollHeight;
    });
  });

  function send(): void {
    if (!store.activeChatId) return;
    if (store.sendChat(store.activeChatId, draft)) {
      draft = '';
      inputEl?.focus();
    }
  }

  function onKeydown(e: KeyboardEvent): void {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      send();
    }
  }

  function dotColor(f: FriendInfo | undefined | null): string {
    const avail = f?.availability ?? 'offline';
    if (avail === 'chat') return 'var(--success)';
    if (avail === 'away') return 'var(--warning)';
    if (avail === 'dnd') return 'var(--info)';
    return 'var(--fg-dim)';
  }

  function timeLabel(ms: number): string {
    if (!ms) return '';
    const d = new Date(ms);
    const now = new Date();
    const sameDay = d.toDateString() === now.toDateString();
    const hm = d.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
    return sameDay ? hm : `${d.toLocaleDateString([], { day: '2-digit', month: '2-digit' })} ${hm}`;
  }

  function preview(c: (typeof chats)[number]): string {
    const last = c.messages[c.messages.length - 1];
    if (!last) return 'No messages yet';
    return `${last.fromMe ? 'you: ' : ''}${last.body}`;
  }
</script>

{#if store.chatOpen}
  <div class="fixed inset-0 z-50 flex flex-col justify-end bg-black/75 backdrop-blur-xs">
    <button
      type="button"
      aria-label="Close chat"
      onclick={() => store.closeChat()}
      class="min-h-[8dvh] flex-1 cursor-default"
    ></button>

    <div
      class="safe-bottom t-radius-lg flex h-[88dvh] flex-col border-t shadow-2xl"
      style="border-color: var(--border-strong); background: var(--surface);"
    >
      <!-- Header -->
      <div
        class="flex items-center justify-between gap-2 border-b px-4 py-3"
        style="border-color: var(--border);"
      >
        <div class="flex min-w-0 items-center gap-2.5">
          {#if store.activeChatId}
            <button
              type="button"
              onclick={() => (store.activeChatId = null)}
              aria-label="Back to conversations"
              class="t-surface-2 t-radius-sm flex h-8.5 w-8.5 shrink-0 items-center justify-center active:scale-95"
              style="color: var(--fg-muted);"
            >
              <ArrowLeft class="h-4 w-4" />
            </button>
            <div class="min-w-0">
              <div class="flex items-center gap-1.5">
                <span
                  class="h-2 w-2 shrink-0 rounded-full"
                  style="background: {dotColor(activeFriend)};"
                ></span>
                <h2 class="truncate text-sm font-bold" style="color: var(--fg-bright);">
                  {activeName}
                </h2>
              </div>
              <p class="text-[11px]" style="color: var(--fg-muted);">
                {activeFriend?.statusText ?? 'Offline'}
              </p>
            </div>
          {:else}
            <div>
              <h2 class="text-sm font-bold tracking-wider uppercase" style="color: var(--fg-bright);">
                chat
              </h2>
              <p class="text-[11px]" style="color: var(--fg-muted);">
                {store.totalUnread > 0 ? `${store.totalUnread} unread` : 'League friends'}
              </p>
            </div>
          {/if}
        </div>

        <button
          type="button"
          onclick={() => store.closeChat()}
          aria-label="Close chat"
          class="t-surface-2 t-radius-sm flex h-8.5 w-8.5 shrink-0 items-center justify-center"
          style="color: var(--fg-muted);"
        >
          <X class="h-4 w-4" />
        </button>
      </div>

      {#if store.activeChatId}
        <!-- Conversation -->
        <div bind:this={scroller} class="flex-1 space-y-1.5 overflow-y-auto px-4 py-3">
          {#if messages.length === 0}
            <div class="py-10 text-center text-xs" style="color: var(--fg-muted);">
              Say hi to {activeName} 👋
            </div>
          {:else}
            {#each messages as m (m.id)}
              <div class="flex {m.fromMe ? 'justify-end' : 'justify-start'}">
                <div
                  class="t-radius-md max-w-[80%] border px-3 py-1.5"
                  style={m.fromMe
                    ? 'border-color: color-mix(in srgb, var(--accent) 45%, transparent); background: color-mix(in srgb, var(--accent) 16%, var(--bg));'
                    : 'border-color: var(--border); background: var(--bg);'}
                >
                  <div
                    class="text-xs leading-snug break-words whitespace-pre-wrap"
                    style="color: var(--fg-bright);"
                  >
                    {m.body}
                  </div>
                  <div
                    class="mt-0.5 text-right text-[9px]"
                    style="color: var(--fg-dim);"
                  >
                    {timeLabel(m.timestampMs)}
                  </div>
                </div>
              </div>
            {/each}
          {/if}
        </div>

        <form
          class="flex items-center gap-2 border-t px-3 py-2.5"
          style="border-color: var(--border);"
          onsubmit={(e) => {
            e.preventDefault();
            send();
          }}
        >
          <input
            bind:this={inputEl}
            bind:value={draft}
            onkeydown={onKeydown}
            maxlength="500"
            enterkeyhint="send"
            autocomplete="off"
            placeholder="message {activeName.split('#')[0]}..."
            class="t-input min-w-0 flex-1 px-3 py-2.5 text-sm"
          />
          <button
            type="submit"
            disabled={!draft.trim()}
            aria-label="Send message"
            class="t-btn-accent t-radius-sm flex h-10 w-10 shrink-0 items-center justify-center transition active:scale-95 disabled:opacity-35"
          >
            <SendHorizontal class="h-4 w-4" />
          </button>
        </form>
      {:else}
        <!-- Conversation list -->
        <div class="px-4 pt-3">
          <div class="relative">
            <Search
              class="pointer-events-none absolute top-1/2 left-3 h-3.5 w-3.5 -translate-y-1/2"
              style="color: var(--fg-dim);"
            />
            <input
              type="search"
              bind:value={query}
              placeholder="search..."
              class="t-input w-full py-2 pr-3 pl-8.5 text-xs"
            />
          </div>
        </div>

        <div class="flex-1 space-y-1.5 overflow-y-auto px-4 py-3">
          {#each filteredChats as c (c.id)}
            <button
              type="button"
              onclick={() => store.openChat(c.id)}
              class="t-radius-md flex w-full items-center gap-2.5 border px-3 py-2.5 text-left transition active:scale-[0.99]"
              style="border-color: {c.unreadCount > 0
                ? 'color-mix(in srgb, var(--accent) 50%, transparent)'
                : 'var(--border)'}; background: var(--bg);"
            >
              <span
                class="h-2 w-2 shrink-0 rounded-full"
                style="background: {dotColor(friendByChatId.get(c.id))};"
              ></span>
              <div class="min-w-0 flex-1">
                <div class="flex items-center justify-between gap-2">
                  <span class="truncate text-xs font-semibold" style="color: var(--fg-bright);">
                    {c.name}
                  </span>
                  <span class="shrink-0 text-[9px]" style="color: var(--fg-dim);">
                    {timeLabel(c.messages[c.messages.length - 1]?.timestampMs ?? 0)}
                  </span>
                </div>
                <div
                  class="truncate text-[11px]"
                  style="color: {c.unreadCount > 0 ? 'var(--fg-bright)' : 'var(--fg-muted)'};"
                >
                  {preview(c)}
                </div>
              </div>
              {#if c.unreadCount > 0}
                <span
                  class="flex h-5 min-w-5 shrink-0 items-center justify-center rounded-full px-1.5 text-[10px] font-extrabold"
                  style="background: var(--accent); color: var(--accent-fg);"
                >
                  {c.unreadCount}
                </span>
              {/if}
            </button>
          {/each}

          {#if startable.length > 0}
            <div
              class="pt-3 pb-1 text-[10px] font-bold tracking-wider uppercase"
              style="color: var(--fg-dim);"
            >
              start_conversation
            </div>
            {#each startable as f (f.summonerId)}
              <button
                type="button"
                onclick={() => store.openChat(f.chatId)}
                class="t-radius-md flex w-full items-center gap-2.5 border px-3 py-2 text-left transition active:scale-[0.99]"
                style="border-color: var(--border); background: var(--bg);"
              >
                <span
                  class="h-2 w-2 shrink-0 rounded-full"
                  style="background: {dotColor(f)};"
                ></span>
                <div class="min-w-0 flex-1">
                  <div class="truncate text-xs font-semibold" style="color: var(--fg-bright);">
                    {f.name}
                  </div>
                  <div class="text-[10px]" style="color: var(--fg-muted);">{f.statusText}</div>
                </div>
                <MessageSquare class="h-3.5 w-3.5 shrink-0" style="color: var(--fg-muted);" />
              </button>
            {/each}
          {/if}

          {#if filteredChats.length === 0 && startable.length === 0}
            <div
              class="t-radius-md border py-8 text-center text-xs"
              style="border-color: var(--border); background: var(--bg); color: var(--fg-muted);"
            >
              No conversations yet.
            </div>
          {/if}
        </div>
      {/if}
    </div>
  </div>
{/if}
