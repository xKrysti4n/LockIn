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

  // Invites can only be accepted outside of queue / champ select / game.
  const canAct = $derived(phase === 'None' || phase === 'Lobby' || phase === 'EndOfGame');
  const invites = $derived(store.appState?.lcuConnected ? (store.appState?.receivedInvites ?? []) : []);
</script>

{#if invites.length > 0 && canAct}
  <div class="space-y-2 px-4 pt-3">
    {#each invites as inv (inv.invitationId)}
      <div
        class="invite-card t-radius-md flex items-center gap-3 border px-3 py-2.5"
        style="border-color: color-mix(in srgb, var(--accent) 55%, transparent); background: color-mix(in srgb, var(--accent) 9%, var(--surface));"
      >
        <div
          class="t-radius-sm flex h-9 w-9 shrink-0 items-center justify-center"
          style="background: color-mix(in srgb, var(--accent) 18%, transparent); color: var(--accent);"
        >
          <Mail class="h-4.5 w-4.5" />
        </div>

        <div class="min-w-0 flex-1">
          <div class="text-[10px] font-bold tracking-wider uppercase" style="color: var(--accent);">
            lobby_invite
          </div>
          <div class="truncate text-xs font-semibold" style="color: var(--fg-bright);">
            {inv.fromName}
          </div>
          <div class="truncate text-[11px]" style="color: var(--fg-muted);">{inv.queueName}</div>
        </div>

        <div class="flex shrink-0 items-center gap-1.5">
          <button
            type="button"
            onclick={() => store.declineInvite(inv.invitationId)}
            title="Decline"
            aria-label="Decline invite from {inv.fromName}"
            class="t-surface-2 t-radius-sm flex h-9 w-9 items-center justify-center transition active:scale-95"
            style="color: var(--danger);"
          >
            <X class="h-4 w-4" />
          </button>
          <button
            type="button"
            disabled={!inv.canAccept || store.busyAction}
            onclick={() => store.acceptInvite(inv.invitationId)}
            class="t-btn-accent t-radius-sm inline-flex h-9 items-center gap-1 px-3 text-[11px] font-extrabold uppercase transition active:scale-95 disabled:opacity-40"
          >
            <Check class="h-3.5 w-3.5" />
            Join
          </button>
        </div>
      </div>
    {/each}
  </div>
{/if}

<style>
  .invite-card {
    animation: invite-in 260ms ease-out;
  }
  @keyframes invite-in {
    from {
      opacity: 0;
      transform: translateY(-6px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }
</style>
