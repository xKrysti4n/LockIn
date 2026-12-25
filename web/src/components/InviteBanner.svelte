<script lang="ts">
  import { Check, Mail, X } from 'lucide-svelte';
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
  <div class="space-y-2.5 px-4 pt-3">
    {#each invites as inv (inv.invitationId)}
      <div
        class="invite-card t-surface flex items-center gap-3 rounded-2xl px-3.5 py-3"
        style="border-color: color-mix(in srgb, var(--accent) 45%, transparent);"
      >
        <div
          class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl"
          style="background: color-mix(in srgb, var(--accent) 18%, transparent); color: var(--accent);"
        >
          <Mail class="h-5 w-5" />
        </div>

        <div class="min-w-0 flex-1">
          <div class="text-[11px] font-bold" style="color: var(--accent);">
            Lobby Invite
          </div>
          <div class="truncate text-sm font-bold" style="color: var(--fg-bright);">
            {inv.fromName}
          </div>
          <div class="truncate text-xs" style="color: var(--fg-muted);">{inv.queueName}</div>
        </div>

        <div class="flex shrink-0 items-center gap-1.5">
          <button
            type="button"
            onclick={() => store.declineInvite(inv.invitationId)}
            title="Decline"
            aria-label="Decline invite from {inv.fromName}"
            class="t-surface-2 flex h-9.5 w-9.5 items-center justify-center rounded-xl transition active:scale-95"
            style="color: var(--danger);"
          >
            <X class="h-4 w-4" />
          </button>
          <button
            type="button"
            disabled={!inv.canAccept || store.busyAction}
            onclick={() => store.acceptInvite(inv.invitationId)}
            class="t-btn-accent inline-flex h-9.5 items-center gap-1 rounded-xl px-3.5 text-xs font-extrabold transition active:scale-95 disabled:opacity-40"
          >
            <Check class="h-3.5 w-3.5 stroke-[2.8]" />
            Join
          </button>
        </div>
      </div>
    {/each}
  </div>
{/if}

<style>
  .invite-card {
    animation: invite-in 260ms cubic-bezier(0.16, 1, 0.3, 1);
  }
  @keyframes invite-in {
    from {
      opacity: 0;
      transform: translateY(-8px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }
</style>
