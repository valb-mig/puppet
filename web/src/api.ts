export type Puppet = {
  id: string
  title: string
  cwd: string
  updated: number
}

export type Entry =
  | { kind: 'prompt' | 'reply'; text: string }
  | { kind: 'tool'; name: string; detail: string }

export type Page = {
  start: number
  entries: Entry[]
}

async function get<T>(path: string): Promise<T> {
  const response = await fetch(path)
  if (!response.ok) throw new Error(response.statusText)
  return response.json()
}

export const puppets = () => get<Puppet[]>('/api/puppets')

export const page = (id: string, from?: number) =>
  get<Page>(`/api/puppets/${encodeURIComponent(id)}${from === undefined ? '' : `?from=${from}`}`)
