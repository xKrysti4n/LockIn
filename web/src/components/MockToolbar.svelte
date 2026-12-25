<script lang="ts">
  import { ChevronRight, FlaskConical, X } from 'lucide-svelte';
  import { store } from '../lib/store.svelte';

  let open = $state(false);
</script>

{#if store.appState?.mode === 'mock'}
  <div class="fixed right-3 bottom-20 z-40 flex flex-col items-end">
    {#if open}
      <div
        class="mb-2 w-60 rounded-2xl border border-[#0ac8b9]/35 bg-[#0e1420]/95 p-3 shadow-2xl backdrop-blur-md"
      >
        <div class="mb-2 flex items-center justify-between">
          <span class="flex items-center gap-1.5 text-[11px] font-bold tracking-wider text-[#0ac8b9] uppercase">
            <FlaskConical class="h-3.5 w-3.5" />
            Mock Simulator
          </span>
          <button
            type="button"
            onclick={() => (open = false)}
            class="text-slate-400 hover:text-white"
          >
            <X class="h-4 w-4" />
          </button>
        </div>

        <div class="grid grid-cols-2 gap-1.5 text-xs font-semibold">
          <button
            type="button"
            onclick={() => store.mockAction('reset_lobby')}
            class="rounded-lg border border-white/10 bg-[#161e2e] px-2.5 py-2 text-slate-200 active:scale-95"
          >
            Lobby
          </button>
          <button
            type="button"
            onclick={() => store.mockAction('start_queue')}
            class="rounded-lg border border-white/10 bg-[#161e2e] px-2.5 py-2 text-slate-200 active:scale-95"
          >
            Queue
          </button>
          <button
            type="button"
            onclick={() => store.mockAction('trigger_ready_check')}
            class="rounded-lg border border-[#c8aa6e]/35 bg-[#c8aa6e]/12 px-2.5 py-2 text-[#f0e6d2] active:scale-95"
          >
            Ready Check
          </button>
          <button
            type="button"
            onclick={() => store.mockAction('go_ban')}
            class="rounded-lg border border-[#e84057]/35 bg-[#e84057]/12 px-2.5 py-2 text-[#ff8796] active:scale-95"
          >
            Ban Phase
          </button>
          <button
            type="button"
            onclick={() => store.mockAction('go_pick')}
            class="rounded-lg border border-[#0ac8b9]/35 bg-[#0ac8b9]/12 px-2.5 py-2 text-[#6ceee3] active:scale-95"
          >
            Pick Phase
          </button>
          <button
            type="button"
            onclick={() => store.mockAction('go_finalize')}
            class="rounded-lg border border-emerald-400/35 bg-emerald-400/12 px-2.5 py-2 text-emerald-300 active:scale-95"
          >
            Finalize
          </button>
          <button
            type="button"
            onclick={() => store.mockAction('toggle_lcu')}
            class="rounded-lg border border-white/10 bg-[#161e2e] px-2.5 py-2 text-slate-300 active:scale-95"
          >
            LoL On/Off
          </button>
          <button
            type="button"
            onclick={() => store.mockAction('advance_phase')}
            class="flex items-center justify-center gap-1 rounded-lg bg-[#0ac8b9] px-2.5 py-2 font-bold text-[#071014] active:scale-95"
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
      class="flex items-center gap-1.5 rounded-full border border-[#0ac8b9]/45 bg-[#0e1522]/95 px-3.5 py-2 text-xs font-bold text-[#6ceee3] shadow-lg shadow-black/50 backdrop-blur-md transition active:scale-95"
    >
      <FlaskConical class="h-3.5 w-3.5" />
      Mock
    </button>
  </div>
{/if}
