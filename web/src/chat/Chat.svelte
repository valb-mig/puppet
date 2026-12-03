<script lang="ts">
  import { onMount, tick } from 'svelte'
  import { page, type Entry, type Puppet } from '../api'
  import { poll } from '../poll'
  import Face from '../puppet/Face.svelte'
  import { nameOf } from '../puppet/name'
  import { group } from './group'
  import Line from './Line.svelte'
  import Tools from './Tools.svelte'

  let { id, puppet }: { id: string; puppet?: Puppet } = $props()

  let entries = $state<Entry[]>([])
  let next = $state<number>()
  let failed = $state(false)

  const items = $derived(group(entries))

  const bottom = () => innerHeight + scrollY >= document.body.scrollHeight - 80

  async function load() {
    try {
      const got = await page(id, next)
      const follow = bottom()
      entries = next === undefined ? got.entries : [...entries, ...got.entries]
      next = got.start + got.entries.length
      failed = false
      if (follow && got.entries.length) {
        await tick()
        scrollTo(0, document.body.scrollHeight)
      }
    } catch {
      failed = true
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
</header>

{#if failed}
  <p class="empty">Não deu para ler a conversa.</p>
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
    flex-direction: column;
  }

  span {
    color: var(--dim);
    font-size: 0.85em;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .empty {
    padding: 16px;
    color: var(--dim);
  }

  main {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 12px 16px 32px;
  }
</style>
