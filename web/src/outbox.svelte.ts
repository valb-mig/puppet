import { Failure, prompt, type Upload } from './api'
import { load, save } from './store'

export type Sending = 'waiting' | 'sending' | 'sent' | 'failed'

export type Letter = {
  key: string
  id: string
  text: string
  images: Upload[]
  state: Sending
  error?: string
  sentAt?: number
}

const KEEP_SENT_MS = 30_000
const RETRY_MS = 5_000

const reasons: Record<number, string> = {
  404: 'Essa conversa não existe mais.',
  409: 'Aberta em outro lugar agora.',
  503: 'O agente não está respondendo.',
}

export const outbox = $state<{ letters: Letter[] }>({
  letters: load<Letter[]>('outbox', []).map((letter) =>
    letter.state === 'sending' ? { ...letter, state: 'waiting' } : letter,
  ),
})

let flushing = false

function persist() {
  const pending = outbox.letters.filter((letter) => letter.state !== 'sent')
  if (!save('outbox', pending)) save('outbox', pending.map((letter) => ({ ...letter, images: [] })))
}

export function queue(id: string, text: string, images: Upload[]) {
  outbox.letters.push({ key: crypto.randomUUID(), id, text, images, state: 'waiting' })
  persist()
  flush()
}

export function retry(key: string) {
  const letter = outbox.letters.find((item) => item.key === key)
  if (!letter) return
  letter.state = 'waiting'
  letter.error = undefined
  persist()
  flush()
}

export function drop(key: string) {
  outbox.letters = outbox.letters.filter((letter) => letter.key !== key)
  persist()
}

export function settle(id: string, said: string[]) {
  const now = Date.now()
  outbox.letters = outbox.letters.filter(
    (letter) =>
      letter.id !== id ||
      letter.state !== 'sent' ||
      (!said.includes(letter.text.trim()) && now - (letter.sentAt ?? now) < KEEP_SENT_MS),
  )
}

export async function flush() {
  if (flushing) return
  flushing = true
  for (const letter of outbox.letters) {
    if (letter.state !== 'waiting') continue
    letter.state = 'sending'
    try {
      await prompt(letter.id, letter.text, letter.key, letter.images)
      letter.state = 'sent'
      letter.sentAt = Date.now()
      letter.images = []
    } catch (failure) {
      if (failure instanceof Failure) {
        letter.state = 'failed'
        letter.error = reasons[failure.status] ?? 'Não deu para enviar.'
      } else {
        letter.state = 'waiting'
        break
      }
    }
  }
  persist()
  flushing = false
}

addEventListener('online', () => flush())
document.addEventListener('visibilitychange', () => !document.hidden && flush())
setInterval(() => {
  if (!document.hidden && outbox.letters.some((letter) => letter.state === 'waiting')) flush()
}, RETRY_MS)
flush()
