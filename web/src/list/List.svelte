<script lang="ts">
  import { Failure, remove, type Puppet } from '../api'
  import { nameOf } from '../puppet/name'
  import { follow } from '../route.svelte'
  import Confirm from '../ui/Confirm.svelte'
  import Icon from '../ui/Icon.svelte'
  import Offline from '../ui/Offline.svelte'
  import Item from './Item.svelte'

  let {
    list,
    failed,
    now,
    ondelete,
  }: { list?: Puppet[]; failed: boolean; now: number; ondelete: (id: string) => void } = $props()

  let query = $state('')
  let swiped = $state<string | null>(null)
  let doomed = $state<Puppet | null>(null)
  let confirming = $state(false)
  let removing = $state(false)
  let error = $state('')

  const found = $derived.by(() => {
    const term = query.trim().toLowerCase()
    if (!term) return list ?? []
    return (list ?? []).filter((puppet) =>
      [nameOf(puppet.id), puppet.title, puppet.cwd].some((text) => text.toLowerCase().includes(term)),
    )
  })
  const live = $derived(found.filter((puppet) => puppet.state !== 'stopped'))
  const rest = $derived(found.filter((puppet) => puppet.state === 'stopped'))

  $effect(() => {
    if (!confirming) swiped = null
  })

  function ask(puppet: Puppet) {
    doomed = puppet
    error = ''
    confirming = true
  }

  async function confirm() {
    if (!doomed) return
    removing = true
    try {
      await remove(doomed.id)
      ondelete(doomed.id)
      confirming = false
    } catch (failure) {
      error =
        failure instanceof Failure && failure.status === 409
          ? 'Ela está aberta ou trabalhando agora.'
          : 'Não deu para apagar.'
    }
    removing = false
  }
</script>

<header class="bar">
  <div class="top">
    <h1>puppet</h1>
    {#if list}<span class="count">{list.length}</span>{/if}
    <Offline />
    <a class="new glass" href="#/new" onclick={follow} aria-label="Novo puppet"><Icon name="plus" /></a>
  </div>
  <label class="search">
    <Icon name="search" size={16} />
    <input bind:value={query} placeholder="Buscar por nome, projeto ou título" type="search" enterkeyhint="search" />
  </label>
</header>

{#if failed}
  <p class="empty">Sem conexão com a máquina.</p>
{:else if list && found.length === 0}
  <p class="empty">{query ? 'Nada encontrado.' : 'Nenhum puppet nesta máquina.'}</p>
{/if}

{#snippet section(title: string, puppets: Puppet[])}
  {#if puppets.length}
    <h2>{title}</h2>
    <ul>
      {#each puppets as puppet (puppet.id)}
        <Item {puppet} {now} open={swiped === puppet.id} onopen={(id) => (swiped = id)} ondelete={ask} />
      {/each}
    </ul>
  {/if}
{/snippet}

{@render section('Ativos', live)}
{@render section('Recentes', rest)}

<Confirm
  bind:open={confirming}
  title="Apagar {doomed ? nameOf(doomed.id) : 'puppet'}?"
  text="A conversa “{doomed?.title || 'Sem título'}” e o histórico dela somem desta máquina. Não dá para desfazer."
  action="Apagar"
  busy={removing}
  {error}
  onconfirm={confirm}
/>

<style>
  header {
    top: 0;
    padding: calc(14px + env(safe-area-inset-top)) 16px 12px;
    border-bottom: 1px solid var(--line);
  }

  .top {
    display: flex;
    gap: 8px;
    align-items: center;
    margin-bottom: 12px;
  }

  h1 {
    margin: 0;
    font-size: 1.3rem;
    font-weight: 600;
    letter-spacing: -0.02em;
  }

  .count {
    color: var(--fg-3);
    font-size: 0.85rem;
  }

  .new {
    display: grid;
    width: 36px;
    height: 36px;
    margin-left: auto;
    place-items: center;
    border-radius: 50%;
    color: var(--fg);
  }

  .search {
    display: flex;
    gap: 8px;
    align-items: center;
    padding: 0 14px;
    border: 1px solid var(--line);
    border-radius: 12px;
    background: var(--surface);
    color: var(--fg-3);
    transition: border-color 0.2s var(--ease);
  }

  .search:focus-within {
    border-color: var(--line-2);
  }

  input {
    flex: 1;
    min-width: 0;
    padding: 10px 0;
    border: 0;
    outline: 0;
    background: none;
    font-size: 1rem;
  }

  h2 {
    margin: 20px 16px 6px;
    color: var(--fg-3);
    font-size: 0.75rem;
    font-weight: 500;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }

  .empty {
    padding: 16px;
    color: var(--fg-3);
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: 2px;
    margin: 0;
    padding: 0 8px;
    list-style: none;
  }
</style>
