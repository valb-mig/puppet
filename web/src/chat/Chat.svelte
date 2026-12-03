<script lang="ts">
  import { onMount, tick } from 'svelte'
  import { asks as pending, Failure, page, stop, type Ask, type Entry, type Puppet } from '../api'
  import { poll } from '../poll'
  import Face from '../puppet/Face.svelte'
  import { nameOf } from '../puppet/name'
  import Asks from './Asks.svelte'
  import Composer from './Composer.svelte'
  import { group } from './group'
  import Line from './Line.svelte'
  import Tools from './Tools.svelte'

  let { id, puppet }: { id: string; puppet?: Puppet } = $props()

  let entries = $state<Entry[]>([])
  let asks = $state<Ask[]>([])
  let next = $state<number>()
  let failed = $state(false)
  let starting = $state(false)

  const items = $derived(group(entries))
  const locked = $derived(!!puppet && puppet.state !== 'stopped' && !puppet.ours)
  const busy = $derived(puppet?.state === 'busy' && puppet.ours)

  const bottom = () => innerHeight + scrollY >= document.body.scrollHeight - 80

  async function load() {
    try {
      const [got, open] = await Promise.all([page(id, next), pending(id)])
      const follow = bottom()
      entries = next === undefined ? got.entries : [...entries, ...got.entries]
      next = got.start + got.entries.length
      asks = open
      failed = false
      starting = false
      if (follow && (got.entries.length || open.length)) {
        await tick()
        scrollTo(0, document.body.scrollHeight)
      }
    } catch (failure) {
      starting = failure instanceof Failure && failure.status === 404 && next === undefined
      failed = !starting
    }
  }

  onMount(() => poll(load, 2000))
</script>

<header>
  <a href="#/" aria-label="Voltar">‹</a>
  <Face seed={id} size={32} />
  <div class="text">
    <strong>{nameOf(id)}</strong>
    <span>{puppet?.title ?? ''}</span>
  </div>
  {#if busy}<button onclick={() => stop(id)}>Parar</button>{/if}
</header>

{#if failed}
  <p class="empty">Não deu para ler a conversa.</p>
{:else if starting}
  <p class="empty">Começando a conversa…</p>
{/if}

<main>
  {#each items as item (item.at)}
    {#if 'tools' in item}
      <Tools tools={item.tools} cwd={puppet?.cwd} />
    {:else}
      <Line entry={item.entry} />
    {/if}
  {/each}
</main>

<footer>
  <Asks {id} bind:asks />
  <Composer {id} {locked} />
</footer>

<style>
  header {
    position: sticky;
    top: 0;
    display: flex;
    gap: 10px;
    align-items: center;
    padding: 10px 16px;
    border-bottom: 1px solid var(--line);
    background: var(--bg);
  }

  a {
    padding: 0 8px 0 0;
    color: inherit;
    font-size: 1.75em;
    line-height: 1;
    text-decoration: none;
  }

  .text {
    display: flex;
    min-width: 0;
    flex: 1;
    flex-direction: column;
  }

  span {
    color: var(--dim);
    font-size: 0.85em;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  button {
    padding: 6px 12px;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: none;
    color: inherit;
    font: inherit;
  }

  .empty {
    padding: 16px;
    color: var(--dim);
  }

  main {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 6px;
    padding: 12px 16px 16px;
  }

  footer {
    position: sticky;
    bottom: 0;
    padding: 8px 16px calc(8px + env(safe-area-inset-bottom));
    border-top: 1px solid var(--line);
    background: var(--bg);
  }
</style>
