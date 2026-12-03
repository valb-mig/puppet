import type { Entry } from '../api'

export type Tool = Extract<Entry, { kind: 'tool' }>

export type Said = Extract<Entry, { kind: 'prompt' | 'reply' }>

export type Item =
  | { at: number; entry: Said; lead: boolean }
  | { at: number; tools: Tool[] }
  | { at: number; media: string[] }

export function group(entries: Entry[]): Item[] {
  const items: Item[] = []
  entries.forEach((entry, at) => {
    const last = items.at(-1)
    if (entry.kind === 'tool') {
      if (last && 'tools' in last) last.tools.push(entry)
      else items.push({ at, tools: [entry] })
      return
    }
    if (entry.kind === 'media') {
      items.push({ at, media: entry.images })
      return
    }
    const lead = !(last && 'entry' in last && last.entry.kind === 'reply')
    items.push({ at, entry, lead })
  })
  return items
}
