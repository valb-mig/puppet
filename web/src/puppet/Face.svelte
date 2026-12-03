<script lang="ts">
  import { lookOf } from './look'
  import { hash } from './seed'

  let { seed, size = 40, live = false }: { seed: string; size?: number; live?: boolean } = $props()

  const look = $derived(lookOf(seed))
  const half = $derived(look.gap / 2)
  const tilt = $derived(look.tilt ? `rotate(${look.tilt.toFixed(1)} 16 16)` : undefined)
  const delay = $derived(`-${(hash(`${seed}:fase`) % 4000) / 1000}s`)
</script>

{#snippet eye(x: number, side: -1 | 1)}
  {@const y = look.eyeY}
  {@const s = look.eyeScale}
  {#if look.eyes === 'oval' || (look.eyes === 'wink' && side < 0)}
    <ellipse cx={x} cy={y} rx={2.4 * s} ry={3.4 * s} />
  {:else if look.eyes === 'dot'}
    <circle cx={x} cy={y} r={2.2 * s} />
  {:else if look.eyes === 'big'}
    <circle cx={x} cy={y} r={3.3 * s} />
  {:else if look.eyes === 'sleepy'}
    <path d="M{x - 2.8 * s} {y}a{2.8 * s} {2.6 * s} 0 0 0 {5.6 * s} 0z" />
  {:else if look.eyes === 'focused'}
    <ellipse cx={x} cy={y} rx={2.4 * s} ry={3.2 * s} transform="rotate({-side * 20} {x} {y})" />
  {:else}
    <path
      d="M{x - 2.5 * s} {y + 1.3 * s}Q{x} {y - 2.8 * s} {x + 2.5 * s} {y + 1.3 * s}"
      fill="none"
      stroke="#fff"
      stroke-width={2.2 * s}
      stroke-linecap="round"
    />
  {/if}
{/snippet}

<svg
  viewBox="0 0 32 32"
  width={size}
  height={size}
  aria-hidden="true"
  class:live
  style:--glow={look.color}
  style:--delay={delay}
>
  <g transform={tilt} fill={look.color} stroke={look.color} stroke-linejoin="round">
    {#if look.shape === 'square'}
      <rect x="4" y="4" width="24" height="24" rx="8" stroke="none" />
    {:else if look.shape === 'wide'}
      <rect x="2" y="7" width="28" height="18" rx="9" stroke="none" />
    {:else if look.shape === 'circle'}
      <circle cx="16" cy="16" r="13" stroke="none" />
    {:else if look.shape === 'tall'}
      <rect x="6" y="2" width="20" height="28" rx="9" stroke="none" />
    {:else if look.shape === 'hex'}
      <polygon points="9.5,5.5 22.5,5.5 28.5,16 22.5,26.5 9.5,26.5 3.5,16" stroke-width="5" />
    {:else if look.shape === 'drop'}
      <polygon points="16,8 25.5,25 6.5,25" stroke-width="10" />
    {:else}
      <path d="M5 27V15a11 11 0 0 1 22 0v12z" stroke-width="3" />
    {/if}
    <g class="eyes" fill="#fff" stroke="none">
      {@render eye(16 - half, -1)}
      {@render eye(16 + half, 1)}
    </g>
  </g>
</svg>

<style>
  svg {
    flex-shrink: 0;
    overflow: visible;
  }

  .live {
    filter: drop-shadow(0 0 10px color-mix(in srgb, var(--glow) 55%, transparent));
  }

  .live .eyes {
    transform-box: fill-box;
    transform-origin: center;
    animation: blink 4s var(--delay) infinite;
  }

  @keyframes blink {
    0%,
    92%,
    100% {
      transform: scaleY(1);
    }
    95% {
      transform: scaleY(0.1);
    }
  }
</style>
