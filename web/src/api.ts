import { net } from './net.svelte'

export type Puppet = {
  id: string
  title: string
  cwd: string
  updated: number
  state: 'stopped' | 'idle' | 'busy'
  ours: boolean
}

export type Entry =
  | { kind: 'prompt'; text: string; images: string[] }
  | { kind: 'reply'; text: string }
  | { kind: 'tool'; name: string; detail: string }
  | { kind: 'media'; images: string[] }

export type Ask = {
  key: string
  title: string
  choices: { id: string; name: string; allow: boolean }[]
}

export type Page = {
  start: number
  entries: Entry[]
  state: Puppet['state']
  ours: boolean
  asks: Ask[]
  version: string
}

export type Upload = {
  mime: string
  data: string
}

export class Failure extends Error {
  constructor(readonly status: number) {
    super(`HTTP ${status}`)
  }
}

async function call<T>(path: string, init?: RequestInit): Promise<T> {
  let response: Response
  try {
    response = await fetch(path, init)
  } catch (error) {
    net.online = false
    throw error
  }
  net.online = true
  if (!response.ok) throw new Failure(response.status)
  return response.headers.get('content-type')?.includes('json') ? response.json() : (undefined as T)
}

const post = <T = void>(path: string, body?: unknown) =>
  call<T>(path, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: body === undefined ? undefined : JSON.stringify(body),
  })

const base = (id: string) => `/api/puppets/${encodeURIComponent(id)}`

export const puppets = () => call<Puppet[]>('/api/puppets')

export const create = (cwd: string, text: string) => post<{ id: string }>('/api/puppets', { cwd, text })

export function page(id: string, from?: number, version?: string) {
  const params = new URLSearchParams()
  if (from !== undefined) params.set('from', String(from))
  if (version) params.set('v', version)
  const query = params.size ? `?${params}` : ''
  return call<Page>(`${base(id)}${query}`)
}

export const prompt = (id: string, text: string, key: string, images: Upload[]) =>
  post(`${base(id)}/prompt`, { text, key, images })

export const stop = (id: string) => post(`${base(id)}/stop`)

export const remove = (id: string) => call<void>(base(id), { method: 'DELETE' })

export const answer = (id: string, key: string, choice: string) =>
  post(`${base(id)}/asks/${encodeURIComponent(key)}`, { choice })

export const picture = (id: string, key: string, width: number) =>
  `${base(id)}/images/${encodeURIComponent(key)}?w=${width}`
