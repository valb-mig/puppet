<script lang="ts">
  import { onMount } from 'svelte'
  import { puppets, type Puppet } from './api'
  import Chat from './chat/Chat.svelte'
  import List from './list/List.svelte'
  import New from './new/New.svelte'
  import { poll } from './poll'

  let list = $state<Puppet[]>()
  let failed = $state(false)
  let now = $state(Date.now())
  let route = $state(location.hash.slice(2))

  const open = $derived(list?.find((puppet) => puppet.id === route))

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
    const sync = () => {
      route = location.hash.slice(2)
      scrollTo(0, 0)
    }
    addEventListener('hashchange', sync)
    const stop = poll(load, 5000)
    return () => {
      stop()
      removeEventListener('hashchange', sync)
    }
  })
</script>

{#if route === 'new'}
  <New {list} />
{:else if route}
  {#key route}
    <Chat id={route} puppet={open} />
  {/key}
{:else}
  <List {list} {failed} {now} />
{/if}
