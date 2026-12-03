<script lang="ts">
  import type { Said } from './group'
  import { render } from './markdown'

  let { entry }: { entry: Said } = $props()
</script>

{#if entry.kind === 'prompt'}
  <p>{entry.text}</p>
{:else}
  <div>{@html render(entry.text)}</div>
{/if}

<style>
  p {
    align-self: flex-end;
    max-width: 85%;
    margin: 12px 0 0;
    padding: 8px 12px;
    border-radius: 16px 16px 4px 16px;
    background: var(--line);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  div {
    line-height: 1.5;
    overflow-wrap: anywhere;
  }

  div :global(:first-child) {
    margin-top: 0;
  }

  div :global(:last-child) {
    margin-bottom: 0;
  }

  div :global(p),
  div :global(ul),
  div :global(ol),
  div :global(pre),
  div :global(table),
  div :global(blockquote) {
    margin: 0 0 0.6em;
  }

  div :global(ul),
  div :global(ol) {
    padding-left: 1.25em;
  }

  div :global(h1),
  div :global(h2),
  div :global(h3) {
    margin: 0.8em 0 0.4em;
    font-size: 1.05em;
  }

  div :global(code) {
    padding: 0.1em 0.3em;
    border-radius: 4px;
    background: var(--line);
    font: 0.88em ui-monospace, monospace;
  }

  div :global(pre) {
    padding: 10px;
    border-radius: 8px;
    background: var(--line);
    overflow-x: auto;
  }

  div :global(pre code) {
    padding: 0;
    background: none;
  }

  div :global(table) {
    display: block;
    border-collapse: collapse;
    overflow-x: auto;
    font-size: 0.9em;
  }

  div :global(th),
  div :global(td) {
    padding: 4px 8px;
    border: 1px solid var(--line);
    text-align: left;
  }

  div :global(blockquote) {
    padding-left: 10px;
    border-left: 3px solid var(--line);
    color: var(--dim);
  }

  div :global(a) {
    color: light-dark(#2563eb, #60a5fa);
  }
</style>
