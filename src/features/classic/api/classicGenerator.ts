import { invoke } from '@tauri-apps/api/core'
import type { GeneratedPuzzleDto } from './GeneratedPuzzleDto'

export async function generateClassicUniquePuzzle(
  seed: string,
  targetClues: number,
): Promise<GeneratedPuzzleDto> {
  const generated = await invoke<GeneratedPuzzleDto>('generate_classic_unique_puzzle', {
    seed,
    targetClues,
  })

  if (
    generated.puzzle.length !== 81 ||
    generated.solution.length !== 81 ||
    generated.puzzle.some((value) => !Number.isInteger(value) || value < 0 || value > 9) ||
    generated.solution.some((value) => !Number.isInteger(value) || value < 1 || value > 9)
  ) {
    throw new Error('Generator mengembalikan data puzzle yang tidak valid.')
  }

  return generated
}
