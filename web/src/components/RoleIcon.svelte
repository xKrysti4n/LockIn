<script lang="ts">
  interface Props {
    role: string;
    class?: string;
  }

  let { role, class: className = 'h-4 w-4' }: Props = $props();

  const normalized = $derived.by(() => {
    const r = (role || '').trim().toUpperCase();
    if (r === 'TOP') return 'TOP';
    if (r === 'JUNGLE' || r === 'JGL') return 'JUNGLE';
    if (r === 'MIDDLE' || r === 'MID') return 'MIDDLE';
    if (r === 'BOTTOM' || r === 'BOT' || r === 'ADC') return 'BOTTOM';
    if (r === 'UTILITY' || r === 'SUPPORT' || r === 'SUP') return 'UTILITY';
    return 'FILL';
  });
</script>

{#if normalized === 'TOP'}
  <svg class={className} viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
    <path d="M3 3h15l-3.2 3.2H6.2v8.6L3 18V3z" />
    <path d="M21 21H6l3.2-3.2h8.6V9.2L21 6v15z" opacity="0.28" />
    <rect x="9.5" y="9.5" width="5" height="5" opacity="0.28" />
  </svg>
{:else if normalized === 'JUNGLE'}
  <svg class={className} viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
    <path d="M12 2.5c1.8 3.6 2.5 7.4 1.6 11.4-.5 2.1-1.1 3.7-1.6 4.8-.5-1.1-1.1-2.7-1.6-4.8-.9-4-.2-7.8 1.6-11.4z" />
    <path d="M4.2 7.8c3.2 1.2 5.4 3.5 6.4 6.9.4 1.4.6 2.7.6 3.9-2.7-.8-4.8-2.3-6.1-4.7-1-1.9-1.2-4-.9-6.1z" />
    <path d="M19.8 7.8c-3.2 1.2-5.4 3.5-6.4 6.9-.4 1.4-.6 2.7-.6 3.9 2.7-.8 4.8-2.3 6.1-4.7 1-1.9 1.2-4 .9-6.1z" />
    <path d="M9.6 19.6h4.8l-2.4 2.4-2.4-2.4z" />
  </svg>
{:else if normalized === 'MIDDLE'}
  <svg class={className} viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
    <path d="M18.2 3H21v2.8L5.8 21H3v-2.8L18.2 3z" />
    <path d="M3 3h10.5l-3 3H6v4.5l-3 3V3z" opacity="0.28" />
    <path d="M21 21H10.5l3-3H18v-4.5l3-3V21z" opacity="0.28" />
  </svg>
{:else if normalized === 'BOTTOM'}
  <svg class={className} viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
    <path d="M21 21H6l3.2-3.2h8.6V9.2L21 6v15z" />
    <path d="M3 3h15l-3.2 3.2H6.2v8.6L3 18V3z" opacity="0.28" />
    <rect x="9.5" y="9.5" width="5" height="5" opacity="0.28" />
  </svg>
{:else if normalized === 'UTILITY'}
  <svg class={className} viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
    <path d="M12 3l2.6 4.2h4.4l-2.4 3.8 1.6 3.2-4.2-1.2-2 7-2-7-4.2 1.2 1.6-3.2L5 7.2h4.4L12 3z" />
  </svg>
{:else}
  <svg class={className} viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
    <path d="M3 3h7v2.8H5.8V10H3V3zm11 0h7v7h-2.8V5.8H14V3zM3 14h2.8v4.2H10V21H3v-7zm15.2 0H21v7h-7v-2.8h4.2V14z" />
    <path d="M12 8.2l3.8 3.8-3.8 3.8L8.2 12 12 8.2z" />
  </svg>
{/if}
