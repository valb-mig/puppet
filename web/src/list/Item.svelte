<script lang="ts">
  import type { Puppet } from '../api'
  import Face from '../puppet/Face.svelte'
  import { nameOf } from '../puppet/name'
  import { follow } from '../route.svelte'
  import { ago } from '../time'

  const ACTION = 88
  const SLOP = 8

  let {
    puppet,
    now,
    open,
    onopen,
    ondelete,
  }: {
    puppet: Puppet
    now: number
    open: boolean
    onopen: (id: string | null) => void
    ondelete: (puppet: Puppet) => void
  } = $props()

  let dx = $state(0)
  let tracking = $state(false)
  let width = 0
  let origin = { x: 0, y: 0, dx: 0 }
  let axis: 'x' | 'y' | null = null
  let moved = false
  let armed = false

  const project = $derived(puppet.cwd.split('/').filter(Boolean).pop() ?? puppet.cwd)
  const busy = $derived(puppet.state === 'busy')
  const deletable = $derived(puppet.state === 'stopped' || (puppet.state === 'idle' && puppet.ours))

  $effect(() => {
    if (!open && !tracking) dx = 0
  })

  function down(event: PointerEvent) {
    moved = false
    if (!deletable) return
    tracking = true
    axis = null
    armed = false
    origin = { x: event.clientX, y: event.clientY, dx }
    width = (event.currentTarget as HTMLElement).offsetWidth
  }

  function move(event: PointerEvent) {
    if (!tracking) return
    const x = event.clientX - origin.x
    const y = event.clientY - origin.y
    if (!axis) {
      if (Math.hypot(x, y) < SLOP) return
      axis = Math.abs(x) > Math.abs(y) ? 'x' : 'y'
      if (axis === 'x') (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId)
    }
    if (axis !== 'x') return
    moved = true
    dx = Math.min(0, Math.max(-width, origin.dx + x))
    const past = dx < -width * 0.55
    if (past !== armed) {
      armed = past
      if (past) navigator.vibrate?.(12)
    }
  }

  function up() {
    if (!tracking) return
    tracking = false
    if (axis !== 'x') return
    if (armed) {
      dx = -ACTION
      onopen(puppet.id)
      ondelete(puppet)
    } else if (dx < -ACTION / 2) {
      dx = -ACTION
      onopen(puppet.id)
    } else {
      dx = 0
      if (open) onopen(null)
    }
  }

  function click(event: MouseEvent) {
    if (moved || open) {
      event.preventDefault()
      if (!moved) onopen(null)
      return
    }
    follow(event)
  }
</script>

<li>
  {#if deletable}
    <button
      class="action"
      style:width="{Math.max(ACTION, -dx)}px"
      style:opacity={Math.min(1, -dx / 40)}
      tabindex={open ? 0 : -1}
      onclick={() => ondelete(puppet)}
    >
      Apagar
    </button>
  {/if}
  <a
    href="#/{puppet.id}"
    draggable="false"
    class:tracking
    class:moving={dx !== 0}
    style:transform={dx ? `translateX(${dx}px)` : undefined}
    onpointerdown={down}
    onpointermove={move}
    onpointerup={up}
    onpointercancel={up}
    onclick={click}
  >
    <Face seed={puppet.id} size={36} live={busy} />
    <div class="text">
      <div class="top">
        <strong>{nameOf(puppet.id)}</strong>
        <span class="project">{project}</span>
        {#if busy}
          <span class="state shimmer">trabalhando</span>
        {:else if puppet.state === 'idle'}
          <span class="state open">aberto</span>
        {:else}
          <time>{ago(puppet.updated, now)}</time>
        {/if}
      </div>
      <p>{puppet.title || 'Sem título'}</p>
    </div>
  </a>
</li>

<style>
  li {
    position: relative;
    overflow: hidden;
    border-radius: 14px;
    content-visibility: auto;
    contain-intrinsic-size: auto 64px;
  }

  .action {
    position: absolute;
    top: 0;
    right: 0;
    bottom: 0;
    display: flex;
    align-items: center;
    justify-content: flex-end;
    padding: 0 22px;
    border: 0;
    border-radius: 14px;
    background: linear-gradient(90deg, rgba(220, 50, 50, 0.75), #dc3232);
    color: #fff;
    font-size: 0.9rem;
    font-weight: 600;
  }

  a {
    position: relative;
    display: flex;
    gap: 12px;
    align-items: center;
    padding: 10px 8px;
    border-radius: 14px;
    color: inherit;
    text-decoration: none;
    touch-action: pan-y;
    transition:
      transform 0.28s var(--ease),
      background 0.2s var(--ease);
  }

  a.tracking {
    transition: background 0.2s var(--ease);
  }

  a.moving {
    background: var(--bg);
  }

  a:hover {
    background: var(--surface);
  }

  a:active {
    background: var(--surface-2);
  }

  .text {
    min-width: 0;
    flex: 1;
  }

  .top {
    display: flex;
    gap: 8px;
    align-items: baseline;
  }

  strong {
    font-weight: 550;
  }

  .project {
    color: var(--fg-3);
    font-size: 0.85rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  time,
  .state {
    margin-left: auto;
    color: var(--fg-3);
    font-size: 0.78rem;
    white-space: nowrap;
  }

  .open {
    color: var(--ok);
  }

  p {
    margin: 1px 0 0;
    color: var(--fg-2);
    font-size: 0.92rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
