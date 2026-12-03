import { hash, random } from './seed'

export type Shape = 'square' | 'wide' | 'circle' | 'tall' | 'hex' | 'drop' | 'arch'
export type Eyes = 'oval' | 'dot' | 'big' | 'happy' | 'sleepy' | 'focused' | 'wink'

export type Look = {
  shape: Shape
  color: string
  eyes: Eyes
  eyeScale: number
  gap: number
  eyeY: number
  tilt: number
}

const colors = ['#2fc677', '#ff4fa3', '#8b5cf6', '#ff5a5a', '#f5a524', '#3aa8ff', '#14b8a6', '#ff7a3d', '#6366f1', '#d946ef']
const shapes: Shape[] = ['square', 'wide', 'circle', 'tall', 'hex', 'drop', 'arch']
const eyes: Eyes[] = ['oval', 'oval', 'dot', 'big', 'happy', 'sleepy', 'focused', 'wink']

const faces: Record<Shape, { y: number; gap: number }> = {
  square: { y: 15, gap: 9 },
  wide: { y: 16, gap: 11 },
  circle: { y: 15, gap: 9 },
  tall: { y: 13, gap: 8 },
  hex: { y: 15.5, gap: 9 },
  drop: { y: 19.5, gap: 9 },
  arch: { y: 15, gap: 9 },
}

const cache = new Map<string, Look>()

export function lookOf(seed: string): Look {
  const hit = cache.get(seed)
  if (hit) return hit
  const next = random(hash(seed))
  const pick = <T>(list: T[]) => list[Math.floor(next() * list.length)]
  const shape = pick(shapes)
  const face = faces[shape]
  const eyeScale = 0.85 + next() * 0.3
  const look: Look = {
    shape,
    color: pick(colors),
    eyes: pick(eyes),
    eyeScale,
    gap: Math.max(face.gap - next() * 2.5, 8.2 * eyeScale),
    eyeY: face.y + (next() - 0.5) * 1.5,
    tilt: next() < 0.33 ? (next() - 0.5) * 16 : 0,
  }
  cache.set(seed, look)
  return look
}
