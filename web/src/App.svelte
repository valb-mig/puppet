<script lang="ts">
  import { onMount } from 'svelte'
  import { puppets, type Puppet } from './api'
  import Item from './puppet/Item.svelte'

  let list = $state<Puppet[]>()
  let failed = $state(false)
  let now = $state(Date.now())

  async function load() {
    try {
      list = (await puppets()).sort((a, b) => b.updated - a.updated)
      failed = false
    } catch {
      failed = true
    }
    now = Date.now()
  }

  onMount(() => {
    load()
    const timer = setInterval(load, 5000)
    return () => clearInterval(timer)
  })
</script>

<header>
  <h1>puppet</h1>
  {#if list}<span>{list.length}</span>{/if}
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
