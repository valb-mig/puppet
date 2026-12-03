<script lang="ts">
  import type { Snippet } from 'svelte'
  import Thumbs from './Thumbs.svelte'

  let {
    text,
    sources = [],
    fresh = false,
    faded = false,
    children,
  }: {
    text: string
    sources?: { thumb: string; full: string }[]
    fresh?: boolean
    faded?: boolean
    children?: Snippet
  } = $props()
</script>

<div class:enter={fresh} class:faded>
  {#if sources.length}<Thumbs {sources} />{/if}
  {#if text}<p class="glass">{text}</p>{/if}
  {@render children?.()}
</div>

<style>
  div {
    display: flex;
    max-width: 82%;
    flex-direction: column;
    gap: 6px;
    align-items: flex-end;
    align-self: flex-end;
    margin: 14px 0 6px;
  }

  .faded p {
    opacity: 0.6;
  }

  p {
    margin: 0;
    padding: 10px 14px;
    border-radius: 18px 18px 6px 18px;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
</style>
