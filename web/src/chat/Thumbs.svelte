<script lang="ts">
  import { viewer } from '../ui/viewer.svelte'

  let { sources }: { sources: { thumb: string; full: string }[] } = $props()
</script>

<div>
  {#each sources as source, i (i)}
    <button onclick={() => (viewer.src = source.full)} aria-label="Ver imagem">
      <img src={source.thumb} alt="" loading="lazy" decoding="async" width="120" height="120" />
    </button>
  {/each}
</div>

<style>
  div {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  button {
    padding: 0;
    border: 1px solid var(--line-2);
    border-radius: 12px;
    background: var(--surface);
    overflow: hidden;
  }

  img {
    display: block;
    width: 120px;
    height: 120px;
    object-fit: cover;
  }
</style>
