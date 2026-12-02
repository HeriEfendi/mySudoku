import { invoke } from '@tauri-apps/api/core'
import type { GeneratedKillerPuzzleDto } from './GeneratedKillerPuzzleDto'

export async function generateKillerUniquePuzzle(seed: string): Promise<GeneratedKillerPuzzleDto> {
  const generated = await invoke<GeneratedKillerPuzzleDto>('generate_killer_unique_puzzle', {
    seed,
  })

  const validGrid = (grid: number[], allowEmpty: boolean) =>
    grid.length === 81 &&
    grid.every(
      (value) =>
        Number.isInteger(value) &&
        value >= (allowEmpty ? 0 : 1) &&
        value <= 9,
    )
  const covered = new Set<number>()
  const validCages =
    generated.cages.length > 0 &&
    generated.cages.every((cage) => {
      if (
        !Number.isInteger(cage.targetSum) ||
        cage.targetSum < 1 ||
        cage.cells.length < 1 ||
        cage.cells.length > 9
      ) {
        return false
      }

      let total = 0
      const digits = new Set<number>()
      for (const cell of cage.cells) {
        if (!Number.isInteger(cell) || cell < 0 || cell >= 81 || covered.has(cell)) {
          return false
        }
        covered.add(cell)
        const digit = generated.solution[cell]
        if (digit === undefined || digit === 0 || digits.has(digit)) return false
        digits.add(digit)
        total += digit
      }
      return total === cage.targetSum
    })

  if (
    !validGrid(generated.puzzle, true) ||
    !validGrid(generated.solution, false) ||
    generated.puzzle.some(
      (value, index) => value !== 0 && value !== generated.solution[index],
    ) ||
    !validCages ||
    covered.size !== 81 ||
    !/^\d+$/.test(generated.seed)
  ) {
    throw new Error('Generator Killer mengembalikan data puzzle yang tidak valid.')
  }

  return generated
}
