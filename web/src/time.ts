const format = new Intl.RelativeTimeFormat('pt-BR', { numeric: 'auto', style: 'short' })

const units: [Intl.RelativeTimeFormatUnit, number][] = [
  ['day', 86_400_000],
  ['hour', 3_600_000],
  ['minute', 60_000],
]

export function ago(at: number, now: number): string {
  const diff = at - now
  const match = units.find(([, size]) => Math.abs(diff) >= size)
  if (!match) return 'agora'
  const [unit, size] = match
  return format.format(Math.round(diff / size), unit)
}
