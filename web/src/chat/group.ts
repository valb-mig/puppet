import type { Entry } from '../api'

export type Tool = Extract<Entry, { kind: 'tool' }>

export type Said = Exclude<Entry, Tool>

export type Item = { at: number; entry: Said } | { at: number; tools: Tool[] }

export function group(entries: Entry[]): Item[] {
  const items: Item[] = []
  entries.forEach((entry, at) => {
    const last = items.at(-1)
    if (entry.kind !== 'tool') items.push({ at, entry })
    else if (last && 'tools' in last) last.tools.push(entry)
    else items.push({ at, tools: [entry] })
  })
  return items
}
