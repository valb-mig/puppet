<script lang="ts">
  import { picture } from '../api'
  import Face from '../puppet/Face.svelte'
  import Bubble from './Bubble.svelte'
  import type { Said } from './group'
  import { render } from './markdown'

  let { entry, seed, lead, fresh }: { entry: Said; seed: string; lead: boolean; fresh: boolean } = $props()

  const sources = $derived(
    entry.kind === 'prompt'
      ? entry.images.map((key) => ({ thumb: picture(seed, key, 360), full: picture(seed, key, 1280) }))
      : [],
  )
</script>

{#if entry.kind === 'prompt'}
  <Bubble text={entry.text} {sources} {fresh} />
{:else}
  <div class="reply" class:enter={fresh}>
    <span class="gutter">{#if lead}<Face {seed} size={20} />{/if}</span>
    <div class="md">{@html render(entry.text)}</div>
  </div>
{/if}

<style>
  .reply {
    display: grid;
    grid-template-columns: 30px 1fr;
    align-items: start;
  }

  .gutter {
    padding-top: 3px;
  }

  .md {
    min-width: 0;
    color: #d6d6d9;
    line-height: 1.6;
    overflow-wrap: anywhere;
  }

  .md :global(:first-child) {
    margin-top: 0;
  }

  .md :global(:last-child) {
    margin-bottom: 0;
  }

  .md :global(p),
  .md :global(ul),
  .md :global(ol),
  .md :global(pre),
  .md :global(table),
  .md :global(blockquote) {
    margin: 0 0 0.7em;
  }

  .md :global(ul),
  .md :global(ol) {
    padding-left: 1.2em;
  }

  .md :global(li + li) {
    margin-top: 0.2em;
  }

  .md :global(strong) {
    color: var(--fg);
    font-weight: 600;
  }

  .md :global(h1),
  .md :global(h2),
  .md :global(h3) {
    margin: 1em 0 0.4em;
    color: var(--fg);
    font-size: 1rem;
    font-weight: 600;
  }

  .md :global(code) {
    padding: 0.1em 0.35em;
    border: 1px solid var(--line);
    border-radius: 6px;
    background: var(--surface);
    font: 0.86em ui-monospace, 'SF Mono', monospace;
  }

  .md :global(pre) {
    padding: 12px 14px;
    border: 1px solid var(--line);
    border-radius: 12px;
    background: rgba(0, 0, 0, 0.35);
    overflow-x: auto;
  }

  .md :global(pre code) {
    padding: 0;
    border: 0;
    background: none;
  }

  .md :global(table) {
    display: block;
    border-collapse: collapse;
    overflow-x: auto;
    font-size: 0.9em;
  }

  .md :global(th),
  .md :global(td) {
    padding: 6px 10px;
    border: 1px solid var(--line);
    text-align: left;
  }

  .md :global(blockquote) {
    padding-left: 12px;
    border-left: 2px solid var(--line-2);
    color: var(--fg-2);
  }

  .md :global(a) {
    color: #b49bff;
    text-underline-offset: 2px;
  }

  .md :global(hr) {
    border: 0;
    border-top: 1px solid var(--line);
  }
</style>
