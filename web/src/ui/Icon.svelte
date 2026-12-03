<script lang="ts" module>
  const paths = {
    back: 'M15 5l-7 7 7 7',
    send: 'M12 19V5M5.5 11.5L12 5l6.5 6.5',
    stop: 'M7 7h10v10H7z',
    plus: 'M12 5v14M5 12h14',
    search: 'M11 18a7 7 0 1 1 0-14 7 7 0 0 1 0 14zM20 20l-4-4',
    down: 'M12 5v14M5.5 12.5L12 19l6.5-6.5',
    close: 'M6 6l12 12M18 6L6 18',
    image: 'M4 5h16v14H4zM4 16l5-5 4 4 2.5-2.5L20 17M15 9.5h.01',
    retry: 'M4 12a8 8 0 1 0 2.5-5.8M4 4v4h4',
  }

  export type Name = keyof typeof paths
</script>

<script lang="ts">
  let { name, size = 18 }: { name: Name; size?: number } = $props()
</script>

<svg
  viewBox="0 0 24 24"
  width={size}
  height={size}
  fill={name === 'stop' ? 'currentColor' : 'none'}
  stroke="currentColor"
  stroke-width="2"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  <path d={paths[name]} />
</svg>
