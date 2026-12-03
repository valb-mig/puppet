<script lang="ts">
  import { onMount, tick } from 'svelte'
  import { Failure, page, stop, type Ask, type Entry, type Puppet } from '../api'
  import { poll } from '../poll'
  import { back } from '../route.svelte'
  import Face from '../puppet/Face.svelte'
  import { nameOf } from '../puppet/name'
  import Icon from '../ui/Icon.svelte'
  import Asks from './Asks.svelte'
  import Composer from './Composer.svelte'
  import { group } from './group'
  import Line from './Line.svelte'
  import Tools from './Tools.svelte'

  const WAKE_MS = 20_000

  let { id, puppet }: { id: string; puppet?: Puppet } = $props()

  let entries = $state<Entry[]>([])
  let asks = $state<Ask[]>([])
  let activity = $state<Puppet['state']>('stopped')
  let ours = $state(false)
  let next = $state<number>()
  let base = $state(Infinity)
  let failed = $state(false)
  let starting = $state(false)
  let waking = $state(false)
  let away = $state(false)
  let stick = false
  let wakeTimer: ReturnType<typeof setTimeout>

  const items = $derived(group(entries))
  const locked = $derived(activity !== 'stopped' && !ours)
  const thinking = $derived(activity === 'busy' || waking)
  const project = $derived(puppet?.cwd.split('/').filter(Boolean).pop())
  const subtitle = $derived([project, puppet?.title].filter(Boolean).join(' · '))

  const bottom = () => innerHeight + scrollY >= document.documentElement.scrollHeight - 120

  async function end(smooth: boolean) {
    await tick()
    scrollTo({ top: document.documentElement.scrollHeight, behavior: smooth ? 'smooth' : 'instant' })
  }

  async function load() {
    try {
      const got = await page(id, next)
      const follow = bottom()
      const first = next === undefined
      if (first) {
        entries = got.entries
        base = got.entries.length
      } else if (got.entries.length) {
        entries.push(...got.entries)
      }
      next = got.start + got.entries.length
      activity = got.state
      ours = got.ours
      asks = got.asks
      if (activity === 'busy' || got.entries.some((entry) => entry.kind !== 'prompt')) waking = false
      failed = false
      starting = false
      if (first) await end(false)
      else if (follow && (got.entries.length || got.asks.length)) await end(true)
    } catch (failure) {
      starting = failure instanceof Failure && failure.status === 404 && next === undefined
      failed = !starting
    }
  }

  function sent() {
    waking = true
    clearTimeout(wakeTimer)
    wakeTimer = setTimeout(() => (waking = false), WAKE_MS)
    end(true)
  }

  function keep() {
    if (stick) end(false)
  }

  onMount(() => {
    const stopPoll = poll(load, 2000)
    visualViewport?.addEventListener('resize', keep)
    return () => {
      stopPoll()
      clearTimeout(wakeTimer)
      visualViewport?.removeEventListener('resize', keep)
    }
  })
</script>

<svelte:window onscroll={() => (away = !bottom())} />

<header class="bar">
  <button class="back" onclick={back} aria-label="Voltar"><Icon name="back" size={20} /></button>
  <Face seed={id} size={34} live={activity === 'busy'} />
  <div class="text">
    <strong>{nameOf(id)}</strong>
    <span>{subtitle}</span>
  </div>
  {#if activity === 'busy' && ours}
    <button class="stop glass" onclick={() => stop(id)}><Icon name="stop" size={11} /> Parar</button>
  {/if}
</header>

<main>
  {#if failed}
    <p class="note">Não deu para ler a conversa.</p>
  {:else if starting}
    <p class="note shimmer">Começando a conversa…</p>
  {/if}

  {#each items as item (item.at)}
    {#if 'tools' in item}
      <Tools
        tools={item.tools}
        cwd={puppet?.cwd}
        fresh={item.at >= base}
        live={thinking && item === items[items.length - 1]}
      />
    {:else}
      <Line entry={item.entry} seed={id} lead={item.lead} fresh={item.at >= base} />
    {/if}
  {/each}

  {#if thinking}
    <div class="thinking enter">
      <Face seed={id} size={20} live />
      <span class="shimmer">Pensando…</span>
    </div>
  {/if}
</main>

<footer onfocusin={() => (stick = !away)} onfocusout={() => (stick = false)}>
  {#if away}
    <button class="jump glass" onclick={() => end(true)} aria-label="Ir para o fim"><Icon name="down" size={18} /></button>
  {/if}
  <Asks {id} bind:asks />
  <Composer {id} {locked} onsent={sent} />
</footer>

<style>
  header {
    top: 0;
    display: flex;
    gap: 10px;
    align-items: center;
    padding: calc(10px + env(safe-area-inset-top)) 14px 10px 8px;
    border-bottom: 1px solid var(--line);
  }

  .back {
    display: grid;
    width: 36px;
    height: 36px;
    place-items: center;
    border: 0;
    border-radius: 50%;
    background: none;
    color: var(--fg-2);
  }

  .back:active {
    background: var(--surface-2);
  }

  .text {
    display: flex;
    min-width: 0;
    flex: 1;
    flex-direction: column;
    line-height: 1.3;
  }

  strong {
    font-weight: 550;
  }

  .text span {
    color: var(--fg-3);
    font-size: 0.82rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .stop {
    display: flex;
    gap: 6px;
    align-items: center;
    padding: 7px 12px;
    border-radius: 999px;
    font-size: 0.85rem;
  }

  main {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 8px;
    padding: 16px 16px 24px;
  }

  .note {
    margin: 0;
    color: var(--fg-3);
  }

  .thinking {
    display: flex;
    gap: 10px;
    align-items: center;
    padding-left: 0;
    font-size: 0.95rem;
  }

  footer {
    position: sticky;
    z-index: 2;
    bottom: var(--kb, 0px);
    padding: 10px 12px calc(10px + env(safe-area-inset-bottom));
    background: linear-gradient(180deg, rgba(11, 11, 12, 0), rgba(11, 11, 12, 0.97) 14px);
  }

  .jump {
    position: absolute;
    top: -46px;
    left: 50%;
    display: grid;
    width: 38px;
    height: 38px;
    place-items: center;
    border-radius: 50%;
    animation: enter 0.25s var(--ease) both;
    translate: -50% 0;
  }
</style>
