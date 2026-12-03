<script lang="ts">
  import { net } from '../net.svelte'
  import { outbox } from '../outbox.svelte'

  const queued = $derived(outbox.letters.filter((letter) => letter.state === 'waiting').length)
</script>

{#if !net.online}
  <span role="status">sem conexão{queued ? ` · ${queued} na fila` : ''}</span>
{/if}

<style>
  span {
    flex-shrink: 0;
    padding: 2px 9px;
    border: 1px solid rgba(245, 165, 36, 0.35);
    border-radius: 999px;
    background: rgba(245, 165, 36, 0.1);
    color: var(--busy);
    font-size: 0.72rem;
    white-space: nowrap;
    animation: enter 0.25s var(--ease) both;
  }
</style>
