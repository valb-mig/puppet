export type Puppet = {
  id: string
  title: string
  cwd: string
  updated: number
}

export async function puppets(): Promise<Puppet[]> {
  const response = await fetch('/api/puppets')
  if (!response.ok) throw new Error(response.statusText)
  return response.json()
}
