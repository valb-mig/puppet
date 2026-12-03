<script lang="ts">
  import type { Tool } from './group'

  let { tools, cwd }: { tools: Tool[]; cwd?: string } = $props()

  const names = $derived([...new Set(tools.map((tool) => tool.name))].join(', '))

  const short = (detail: string) => (cwd && detail.startsWith(`${cwd}/`) ? detail.slice(cwd.length + 1) : detail)
</script>

{#snippet line(tool: Tool)}
  <p><b>{tool.name}</b> {short(tool.detail)}</p>
{/snippet}

{#if tools.length === 1}
  {@render line(tools[0])}
{:else}
  <details>
    <summary>{tools.length} ferramentas <span>{names}</span></summary>
    {#each tools as tool, i (i)}
      {@render line(tool)}
    {/each}
  </details>
{/if}

<style>
  p,
  summary {
    margin: 0;
    color: var(--dim);
    font: 0.8em ui-monospace, monospace;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  summary {
    padding: 4px 0;
    cursor: pointer;
    list-style: none;
  }

  summary::before {
    content: '▸ ';
  }

  details[open] summary::before {
    content: '▾ ';
  }

  span {
    opacity: 0.7;
  }

  details p {
    padding-left: 1.2em;
  }
</style>
