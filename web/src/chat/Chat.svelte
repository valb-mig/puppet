<script lang="ts">
  import { onMount, tick } from 'svelte'
  import { Failure, page, picture, stop, type Ask, type Entry, type Puppet } from '../api'
  import { net } from '../net.svelte'
  import { drop, outbox, retry, settle, type Letter } from '../outbox.svelte'
  import { poll } from '../poll'
  import { back } from '../route.svelte'
  import Face from '../puppet/Face.svelte'
  import { nameOf } from '../puppet/name'
  import Icon from '../ui/Icon.svelte'
  import Offline from '../ui/Offline.svelte'
  import Asks from './Asks.svelte'
  import Bubble from './Bubble.svelte'
  import Composer from './Composer.svelte'
  import { group } from './group'
  import Line from './Line.svelte'
  import Thumbs from './Thumbs.svelte'
  import Tools from './Tools.svelte'

  const WAKE_MS = 20_000
  const AGAIN_MS = 150
  const RETRY_MS = 4000

  let { id, puppet }: { id: string; puppet?: Puppet } = $props()

  let entries = $state<Entry[]>([])
  let asks = $state<Ask[]>([])
  let activity = $state<Puppet['state']>('stopped')
  let ours = $state(false)
  let next = $state<number>()
  let version = ''
  let base = $state(Infinity)
  let failed = $state(false)
  let starting = $state(false)
  let waking = $state(false)
  let away = $state(false)
  let stick = false
  let wakeTimer: ReturnType<typeof setTimeout>

  const items = $derived(group(entries))
  const letters = $derived(outbox.letters.filter((letter) => letter.id === id))
  const locked = $derived(activity !== 'stopped' && !ours)
  const thinking = $derived(net.online && (activity === 'busy' || waking))

  const shots = (keys: string[]) => keys.map((key) => ({ thumb: picture(id, key, 360), full: picture(id, key, 1280) }))

  const local = (letter: Letter) =>
    letter.images.map((image) => {
      const url = `data:${image.mime};base64,${image.data}`
      return { thumb: url, full: url }
    })

  function status(letter: Letter) {
    if (letter.state === 'sending') return 'Enviando…'
    if (letter.state === 'sent') return 'Enviada'
    if (letter.state === 'failed') return letter.error ?? 'Não deu para enviar.'
    return net.online ? 'Na fila' : 'Sem rede · vai quando voltar'
  }
  const project = $derived(puppet?.cwd.split('/').filter(Boolean).pop())
  const subtitle = $derived([project, puppet?.title].filter(Boolean).join(' · '))

  const bottom = () => innerHeight + scrollY >= document.documentElement.scrollHeight - 120

  async function end(smooth: boolean) {
    await tick()
    scrollTo({ top: document.documentElement.scrollHeight, behavior: smooth ? 'smooth' : 'instant' })
  }

  async function load(): Promise<number> {
    try {
      const got = await page(id, next, version)
      const follow = bottom()
      const first = next === undefined
      if (first) {
        entries = got.entries
        base = got.entries.length
      } else if (got.entries.length) {
        entries.push(...got.entries)
      }
      next = got.start + got.entries.length
      version = got.version
      activity = got.state
      ours = got.ours
      asks = got.asks
      settle(id, got.entries.flatMap((entry) => (entry.kind === 'prompt' ? [entry.text.trim()] : [])))
      if (activity === 'busy' || got.entries.some((entry) => entry.kind !== 'prompt')) waking = false
      failed = false
      starting = false
      if (first) await end(false)
      else if (follow && (got.entries.length || got.asks.length)) await end(true)
      return AGAIN_MS
    } catch (failure) {
      starting = failure instanceof Failure && failure.status === 404 && next === undefined
      failed = !starting
      return RETRY_MS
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
    const stopPoll = poll(load, AGAIN_MS)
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
  <Offline />
  {#if activity === 'busy' && ours}
    <button class="stop glass" onclick={() => stop(id)}><Icon name="stop" size={11} /> Parar</button>
  {/if}
</header>

<main>
  {#if failed && net.online}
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
    {:else if 'media' in item}
      <div class="media" class:enter={item.at >= base}><Thumbs sources={shots(item.media)} /></div>
    {:else}
      <Line entry={item.entry} seed={id} lead={item.lead} fresh={item.at >= base} />
    {/if}
  {/each}

  {#each letters as letter (letter.key)}
    <Bubble text={letter.text} sources={local(letter)} faded={letter.state !== 'sent'} fresh>
      <span class="status" class:bad={letter.state === 'failed'}>
        {#if letter.state === 'sending'}<span class="shimmer">{status(letter)}</span>{:else}{status(letter)}{/if}
        {#if letter.state === 'failed'}
          <button onclick={() => retry(letter.key)}><Icon name="retry" size={13} /> Tentar de novo</button>
          <button onclick={() => drop(letter.key)}>Descartar</button>
        {/if}
      </span>
    </Bubble>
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

  .media {
    padding-left: 30px;
  }

  .status {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    align-items: center;
    justify-content: flex-end;
    color: var(--fg-3);
    font-size: 0.75rem;
  }

  .status.bad {
    color: #ff8a8a;
  }

  .status button {
    display: flex;
    gap: 4px;
    align-items: center;
    padding: 3px 9px;
    border: 1px solid var(--line-2);
    border-radius: 999px;
    background: var(--surface);
    color: var(--fg-2);
    font-size: 0.75rem;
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
