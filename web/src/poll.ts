export function poll(task: () => Promise<number | void>, ms: number): () => void {
  let stopped = false
  let running = false
  let timer: ReturnType<typeof setTimeout>

  const tick = async () => {
    clearTimeout(timer)
    if (stopped || running || document.hidden) return
    running = true
    const next = await task()
    running = false
    if (!stopped) timer = setTimeout(tick, next ?? ms)
  }

  const wake = () => {
    if (!document.hidden) tick()
  }

  document.addEventListener('visibilitychange', wake)
  tick()
  return () => {
    stopped = true
    clearTimeout(timer)
    document.removeEventListener('visibilitychange', wake)
  }
}
