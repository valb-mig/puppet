<script lang="ts">
  import { puppets, type Puppet } from './api'
  import Chat from './chat/Chat.svelte'
  import List from './list/List.svelte'
  import New from './new/New.svelte'
  import { poll } from './poll'
  import { route } from './route.svelte'
  import Viewer from './ui/Viewer.svelte'

  let list = $state<Puppet[]>()
  let failed = $state(false)
  let now = $state(Date.now())

  const open = $derived(list?.find((puppet) => puppet.id === route.path))
  const needed = $derived(route.path === '' || route.path === 'new' || list === undefined)

  async function load() {
    try {
      list = (await puppets()).sort((a, b) => b.updated - a.updated)
      failed = false
    } catch {
      failed = true
    }
    now = Date.now()
  }

  function drop(id: string) {
    list = list?.filter((puppet) => puppet.id !== id)
  }

  $effect(() => {
    if (needed) return poll(load, 5000)
  })
</script>

<Viewer />

{#if route.path === 'new'}
  <New {list} />
{:else if route.path}
  {#key route.path}
    <Chat id={route.path} puppet={open} />
  {/key}
{:else}
  <List {list} {failed} {now} ondelete={drop} />
{/if}
