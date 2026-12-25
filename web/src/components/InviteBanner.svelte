<script lang="ts">
  import { Check, X } from 'lucide-svelte';
  import { store } from '../lib/store.svelte';

  const phase = $derived(
    store.appState
      ? typeof store.appState.phase === 'string'
        ? store.appState.phase
        : store.appState.phase.Other
      : 'None'
  );

  const canAct = $derived(phase === 'None' || phase === 'Lobby' || phase === 'EndOfGame');
  const invites = $derived(
    store.appState?.lcuConnected ? (store.appState?.receivedInvites ?? []) : []
  );
</script>

{#if invites.length > 0 && canAct}
  <div class="space-y-2 px-4 pt-3">
    {#each invites as inv (inv.invitationId)}
      <div
        class="t-surface t-radius-md flex items-center justify-between gap-3 px-3.5 py-3"
        style="border-color: var(--border-strong);"
      >
        <div class="min-w-0 flex-1">
          <div
            class="font-mono-num text-[10px] tracking-[0.08em] uppercase"
            style="color: var(--fg-muted);"
          >
            Lobby Invite
          </div>
          <div class="mt-0.5 truncate text-sm font-medium" style="color: var(--fg-bright);">
            {inv.fromName}
          </div>
          <div class="truncate text-xs" style="color: var(--fg-dim);">{inv.queueName}</div>
        </div>

        <div class="flex shrink-0 items-center gap-1.5">
          <button
            type="button"
            onclick={() => store.declineInvite(inv.invitationId)}
            title="Decline"
            aria-label="Decline invite from {inv.fromName}"
            class="t-surface-2 t-radius-sm flex h-9 w-9 items-center justify-center transition active:scale-95"
            style="color: var(--fg-muted);"
          >
            <X class="h-4 w-4" />
          </button>
          <button
            type="button"
            disabled={!inv.canAccept || store.busyAction}
            onclick={() => store.acceptInvite(inv.invitationId)}
            class="t-btn-accent t-radius-sm inline-flex h-9 items-center gap-1 px-3.5 text-xs font-semibold transition active:scale-95 disabled:opacity-40"
          >
            <Check class="h-3.5 w-3.5" />
            Join
          </button>
        </div>
      </div>
    {/each}
  </div>
{/if}
