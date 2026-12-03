import type { KillerCageDto } from '../api/KillerCageDto'

export function findKillerConflicts(entries: number[], cages: KillerCageDto[]): number[] {
  const conflicts = new Set<number>()
  const duplicateGroups: number[][] = []
  for (let row = 0; row < 9; row++) duplicateGroups.push(Array.from({ length: 9 }, (_, col) => row * 9 + col))
  for (let col = 0; col < 9; col++) duplicateGroups.push(Array.from({ length: 9 }, (_, row) => row * 9 + col))
  for (let boxRow = 0; boxRow < 3; boxRow++) {
    for (let boxCol = 0; boxCol < 3; boxCol++) {
      duplicateGroups.push(Array.from({ length: 9 }, (_, offset) => (boxRow * 3 + Math.floor(offset / 3)) * 9 + boxCol * 3 + offset % 3))
    }
  }
  for (const group of duplicateGroups) {
    const byDigit = new Map<number, number[]>()
    for (const index of group) {
      const digit = entries[index] ?? 0
      if (digit === 0) continue
      byDigit.set(digit, [...(byDigit.get(digit) ?? []), index])
    }
    for (const cells of byDigit.values()) if (cells.length > 1) cells.forEach((cell) => conflicts.add(cell))
  }
  for (const cage of cages) {
    const values = cage.cells.map((index) => entries[index] ?? 0).filter((digit) => digit !== 0)
    const sum = values.reduce((total, digit) => total + digit, 0)
    if (new Set(values).size !== values.length || sum > cage.targetSum || (values.length === cage.cells.length && sum !== cage.targetSum)) {
      cage.cells.forEach((cell) => conflicts.add(cell))
    }
  }
  return [...conflicts].sort((a, b) => a - b)
}
