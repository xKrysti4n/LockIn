<script lang="ts">
  import { ChevronRight, FlaskConical, X } from 'lucide-svelte';
  import { store } from '../lib/store.svelte';

  let open = $state(false);
</script>

{#if store.appState?.mode === 'mock'}
  <div class="fixed right-3 bottom-20 z-40 flex flex-col items-end">
    {#if open}
      <div
        class="t-surface t-radius-md mb-2 w-60 p-3 backdrop-blur-md"
        style="border-color: color-mix(in srgb, var(--info) 45%, transparent);"
      >
        <div class="mb-2 flex items-center justify-between">
          <span
            class="flex items-center gap-1.5 text-[11px] font-bold tracking-wider uppercase"
            style="color: var(--info);"
          >
            <FlaskConical class="h-3.5 w-3.5" />
            mock_sim
          </span>
          <button
            type="button"
            onclick={() => (open = false)}
            style="color: var(--fg-muted);"
          >
            <X class="h-4 w-4" />
          </button>
        </div>

        <div class="grid grid-cols-2 gap-1.5 text-[11px] font-bold">
          <button
            type="button"
            onclick={() => store.mockAction('reset_lobby')}
            class="t-surface-2 t-radius-sm px-2.5 py-2 active:scale-95"
            style="color: var(--fg);"
          >
            Lobby
          </button>
          <button
            type="button"
            onclick={() => store.mockAction('start_queue')}
            class="t-surface-2 t-radius-sm px-2.5 py-2 active:scale-95"
            style="color: var(--fg);"
          >
            Queue
          </button>
          <button
            type="button"
            onclick={() => store.mockAction('trigger_ready_check')}
            class="t-radius-sm border px-2.5 py-2 active:scale-95"
            style="border-color: color-mix(in srgb, var(--accent) 45%, transparent); background: color-mix(in srgb, var(--accent) 12%, transparent); color: var(--accent);"
          >
            Ready Check
          </button>
          <button
            type="button"
            onclick={() => store.mockAction('go_ban')}
            class="t-radius-sm border px-2.5 py-2 active:scale-95"
            style="border-color: color-mix(in srgb, var(--danger) 45%, transparent); background: color-mix(in srgb, var(--danger) 12%, transparent); color: var(--danger);"
          >
            Ban Phase
          </button>
          <button
            type="button"
            onclick={() => store.mockAction('go_pick')}
            class="t-radius-sm border px-2.5 py-2 active:scale-95"
            style="border-color: color-mix(in srgb, var(--info) 45%, transparent); background: color-mix(in srgb, var(--info) 12%, transparent); color: var(--info);"
          >
            Pick Phase
          </button>
          <button
            type="button"
            onclick={() => store.mockAction('go_finalize')}
            class="t-radius-sm border px-2.5 py-2 active:scale-95"
            style="border-color: color-mix(in srgb, var(--success) 45%, transparent); background: color-mix(in srgb, var(--success) 12%, transparent); color: var(--success);"
          >
            Finalize
          </button>
          <button
            type="button"
            onclick={() => store.mockAction('go_aram')}
            class="t-radius-sm border px-2.5 py-2 active:scale-95"
            style="border-color: color-mix(in srgb, var(--info) 45%, transparent); background: color-mix(in srgb, var(--info) 12%, transparent); color: var(--info);"
          >
            ARAM
          </button>
          <button
            type="button"
            onclick={() => store.mockAction('receive_invite')}
            class="t-radius-sm border px-2.5 py-2 active:scale-95"
            style="border-color: color-mix(in srgb, var(--accent) 45%, transparent); background: color-mix(in srgb, var(--accent) 12%, transparent); color: var(--accent);"
          >
            Sim Invite
          </button>
          <button
            type="button"
            onclick={() => store.mockAction('toggle_lcu')}
            class="t-surface-2 t-radius-sm px-2.5 py-2 active:scale-95"
            style="color: var(--fg-muted);"
          >
            LoL On/Off
          </button>
          <button
            type="button"
            onclick={() => store.mockAction('advance_phase')}
            class="t-radius-sm flex items-center justify-center gap-1 px-2.5 py-2 font-extrabold active:scale-95"
            style="background: var(--info); color: #0a0a0a;"
          >
            Next
            <ChevronRight class="h-3.5 w-3.5" />
          </button>
        </div>
      </div>
    {/if}

    <button
      type="button"
      onclick={() => (open = !open)}
      class="t-surface t-radius-pill flex items-center gap-1.5 px-3 py-2 text-[11px] font-bold backdrop-blur-md transition active:scale-95"
      style="border-color: color-mix(in srgb, var(--info) 50%, transparent); color: var(--info);"
    >
      <FlaskConical class="h-3.5 w-3.5" />
      Mock
    </button>
  </div>
{/if}
