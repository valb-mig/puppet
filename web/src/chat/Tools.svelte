<script lang="ts">
  import type { Tool } from './group'

  let { tools, cwd, fresh, live }: { tools: Tool[]; cwd?: string; fresh: boolean; live: boolean } = $props()

  let open = $state(false)

  const names = $derived([...new Set(tools.map((tool) => tool.name))])
  const last = $derived(tools[tools.length - 1])

  const short = (detail: string) => (cwd && detail.startsWith(`${cwd}/`) ? detail.slice(cwd.length + 1) : detail)
</script>

{#snippet line(tool: Tool, now: boolean)}
  <p class:shimmer={now}><b>{tool.name}</b><span>{short(tool.detail)}</span></p>
{/snippet}

<div class="tools" class:enter={fresh}>
  {#if tools.length === 1}
    {@render line(last, live)}
  {:else}
    <button class="summary" onclick={() => (open = !open)} aria-expanded={open}>
      <span class="count">{tools.length} passos</span>
      {#each names.slice(0, 4) as name (name)}<span class="chip">{name}</span>{/each}
      {#if names.length > 4}<span class="chip">+{names.length - 4}</span>{/if}
    </button>
    {#if open}
      <div class="steps">
        {#each tools as tool, i (i)}
          {@render line(tool, live && i === tools.length - 1)}
        {/each}
      </div>
    {:else if live}
      {@render line(last, true)}
    {/if}
  {/if}
</div>

<style>
  .tools {
    position: relative;
    margin: 2px 0;
    padding-left: 30px;
  }

  .tools::before {
    position: absolute;
    top: 6px;
    bottom: 6px;
    left: 9px;
    width: 1px;
    background: var(--line-2);
    content: '';
  }

  p {
    position: relative;
    display: flex;
    gap: 6px;
    margin: 0;
    padding: 2px 0;
    color: var(--fg-3);
    font-size: 0.82rem;
    white-space: nowrap;
  }

  p::before {
    position: absolute;
    top: 50%;
    left: -24px;
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: var(--fg-3);
    content: '';
    transform: translateY(-50%);
  }

  b {
    flex-shrink: 0;
    color: var(--fg-2);
    font-weight: 500;
  }

  span {
    min-width: 0;
    overflow: hidden;
    font-family: ui-monospace, 'SF Mono', monospace;
    font-size: 0.95em;
    text-overflow: ellipsis;
  }

  .shimmer b {
    color: inherit;
  }

  .summary {
    display: flex;
    max-width: 100%;
    flex-wrap: wrap;
    gap: 6px;
    align-items: center;
    padding: 3px 0;
    border: 0;
    background: none;
    text-align: left;
  }

  .count {
    color: var(--fg-2);
    font-family: inherit;
    font-size: 0.82rem;
  }

  .chip {
    padding: 1px 8px;
    border: 1px solid var(--line);
    border-radius: 999px;
    background: var(--surface);
    color: var(--fg-3);
    font-family: inherit;
    font-size: 0.72rem;
  }

  .steps {
    animation: enter 0.25s var(--ease) both;
  }
</style>
