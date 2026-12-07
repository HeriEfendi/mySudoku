import type { ClassicDifficulty } from '../../classic/api/classicGenerator'

export const CARD_COLLECTION_ID = 'collection-geometri-v1'
export const CARD_COLLECTION_PACKAGE_VERSION = 1

export const CARD_COLLECTION_LEVELS: ReadonlyArray<{ id: number; title: string; difficulty: ClassicDifficulty; seed: string }> = [
  { id: 1, title: 'Pola Pertama', difficulty: 'easy', seed: '820101' },
  { id: 2, title: 'Jalur Seimbang', difficulty: 'easy', seed: '820205' },
  { id: 3, title: 'Ruang Berulang', difficulty: 'medium', seed: '820307' },
  { id: 4, title: 'Jembatan Angka', difficulty: 'medium', seed: '820409' },
  { id: 5, title: 'Sudut Tersembunyi', difficulty: 'medium', seed: '820511' },
  { id: 6, title: 'Pola Silang', difficulty: 'hard', seed: '820613' },
  { id: 7, title: 'Ruang Berlapis', difficulty: 'hard', seed: '825177' },
  { id: 8, title: 'Lintasan Ganda', difficulty: 'expert', seed: '820819' },
  { id: 9, title: 'Simpul Terakhir', difficulty: 'expert', seed: '820923' },
  { id: 10, title: 'Keseimbangan', difficulty: 'master', seed: '821027' },
]

export interface CardCollectionProgress { completedLevels: number[] }
export const EMPTY_CARD_COLLECTION_PROGRESS: CardCollectionProgress = { completedLevels: [] }

export function validateCardCollectionPackage(levels: ReadonlyArray<{ id: number; title: string; difficulty: string; seed: string }>, version = CARD_COLLECTION_PACKAGE_VERSION): boolean {
  return version === CARD_COLLECTION_PACKAGE_VERSION && levels.length === 10 && new Set(levels.map((level) => level.id)).size === 10 && levels.every((level) =>
    Number.isInteger(level.id) && level.id >= 1 && level.id <= 10 && level.title.trim().length > 0 &&
    ['easy', 'medium', 'hard', 'expert', 'master', 'extreme'].includes(level.difficulty) && /^\d+$/.test(level.seed),
  )
}

export function markCollectionLevelComplete(progress: CardCollectionProgress, levelId: number): CardCollectionProgress {
  if (!CARD_COLLECTION_LEVELS.some((level) => level.id === levelId)) return progress
  return { completedLevels: [...new Set([...progress.completedLevels, levelId])].sort((a, b) => a - b) }
}
