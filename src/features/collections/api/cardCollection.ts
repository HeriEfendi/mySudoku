import type { ClassicDifficulty } from '../../classic/api/classicGenerator'

export const CARD_COLLECTION_ID = 'collection-geometri-v1'

export const CARD_COLLECTION_LEVELS: ReadonlyArray<{ id: number; title: string; difficulty: ClassicDifficulty }> = [
  { id: 1, title: 'Pola Pertama', difficulty: 'easy' },
  { id: 2, title: 'Jalur Seimbang', difficulty: 'easy' },
  { id: 3, title: 'Ruang Berulang', difficulty: 'medium' },
  { id: 4, title: 'Jembatan Angka', difficulty: 'medium' },
  { id: 5, title: 'Sudut Tersembunyi', difficulty: 'medium' },
  { id: 6, title: 'Pola Silang', difficulty: 'hard' },
  { id: 7, title: 'Ruang Berlapis', difficulty: 'hard' },
  { id: 8, title: 'Lintasan Ganda', difficulty: 'expert' },
  { id: 9, title: 'Simpul Terakhir', difficulty: 'expert' },
  { id: 10, title: 'Keseimbangan', difficulty: 'master' },
]

export interface CardCollectionProgress { completedLevels: number[] }
export const EMPTY_CARD_COLLECTION_PROGRESS: CardCollectionProgress = { completedLevels: [] }

export function validateCardCollectionPackage(levels: ReadonlyArray<{ id: number; title: string; difficulty: string }>): boolean {
  return levels.length === 10 && new Set(levels.map((level) => level.id)).size === 10 && levels.every((level) =>
    Number.isInteger(level.id) && level.id >= 1 && level.id <= 10 && level.title.trim().length > 0 &&
    ['easy', 'medium', 'hard', 'expert', 'master', 'extreme'].includes(level.difficulty),
  )
}

export function markCollectionLevelComplete(progress: CardCollectionProgress, levelId: number): CardCollectionProgress {
  if (!CARD_COLLECTION_LEVELS.some((level) => level.id === levelId)) return progress
  return { completedLevels: [...new Set([...progress.completedLevels, levelId])].sort((a, b) => a - b) }
}
