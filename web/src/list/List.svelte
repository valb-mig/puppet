<script lang="ts">
  import type { Puppet } from '../api'
  import Item from './Item.svelte'

  let { list, failed, now }: { list?: Puppet[]; failed: boolean; now: number } = $props()
</script>

<header>
  <h1>puppet</h1>
  {#if list}<span>{list.length}</span>{/if}
  <a href="#/new" aria-label="Novo puppet">+</a>
</header>

{#if failed}
  <p class="empty">Sem conexão com a máquina.</p>
{:else if list?.length === 0}
  <p class="empty">Nenhum puppet nesta máquina.</p>
{/if}

<ul>
  {#each list ?? [] as puppet (puppet.id)}
    <Item {puppet} {now} />
  {/each}
</ul>

<style>
  header {
    display: flex;
    gap: 8px;
    align-items: baseline;
    padding: 16px;
    border-bottom: 1px solid var(--line);
  }

  h1 {
    margin: 0;
    font-size: 1.25em;
  }

  a {
    display: grid;
    width: 32px;
    height: 32px;
    margin-left: auto;
    place-items: center;
    border-radius: 50%;
    background: var(--fg);
    color: var(--bg);
    font-size: 1.3em;
    text-decoration: none;
  }

  span,
  .empty {
    color: var(--dim);
  }

  .empty {
    padding: 16px;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
</style>
