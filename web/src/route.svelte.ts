import { flushSync } from 'svelte'

const read = () => location.hash.slice(2)
const depth = (): number => history.state?.depth ?? 0

export const route = $state({ path: read() })

let listY = 0

function apply(path: string) {
  if (path === route.path) return
  if (route.path === '') listY = scrollY
  const swap = () => {
    flushSync(() => (route.path = path))
    scrollTo(0, path === '' ? listY : 0)
  }
  if (document.startViewTransition) document.startViewTransition(swap)
  else swap()
}

export function go(path: string, replace = false) {
  if (replace) history.replaceState({ depth: depth() }, '', `#/${path}`)
  else history.pushState({ depth: depth() + 1 }, '', `#/${path}`)
  apply(path)
}

export function back() {
  if (depth() > 0) history.back()
  else go('', true)
}

export function follow(event: MouseEvent) {
  if (event.metaKey || event.ctrlKey || event.shiftKey || event.button !== 0) return
  event.preventDefault()
  go((event.currentTarget as HTMLAnchorElement).hash.slice(2))
}

addEventListener('popstate', () => apply(read()))
