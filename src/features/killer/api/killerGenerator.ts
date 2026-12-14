import { AppIpcError, invokeCommand } from '../../../shared/api/ipcError'
import type { GeneratedKillerPuzzleDto } from './GeneratedKillerPuzzleDto'
import type { RatedKillerPuzzleDto } from './RatedKillerPuzzleDto'

export type KillerDifficulty = 'easy' | 'medium' | 'hard' | 'expert'

function validateKillerPuzzle<T extends GeneratedKillerPuzzleDto>(generated: T): T {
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
    !/^\d+$/.test(generated.seed) ||
    !/^\d+$/.test(generated.fingerprint)
  ) {
    throw new AppIpcError('INTERNAL', 'Generator Killer mengembalikan data puzzle yang tidak valid.')
  }

  return generated
}

export async function generateKillerUniquePuzzle(seed: string): Promise<GeneratedKillerPuzzleDto> {
  const generated = await invokeCommand<GeneratedKillerPuzzleDto>(
    'generate_killer_unique_puzzle',
    {
      seed,
    },
    'Generator gagal membuat puzzle Killer.',
  )

  return validateKillerPuzzle(generated)
}

function validateRatedKillerPayload(
  generated: RatedKillerPuzzleDto,
  difficulty: KillerDifficulty,
): RatedKillerPuzzleDto {
  if (
    generated.difficulty !== difficulty ||
    !Number.isInteger(generated.difficultyRating) ||
    !Number.isInteger(generated.ratingSteps) ||
    !Number.isInteger(generated.attempts) ||
    typeof generated.highestTechnique !== 'string'
  ) {
    throw new AppIpcError('INTERNAL', 'Generator Killer mengembalikan rating yang tidak valid.')
  }

  return validateKillerPuzzle(generated)
}

export async function startKillerGame(
  difficulty: KillerDifficulty,
  maxAttempts: number,
  requestId: string,
  seed?: string,
): Promise<RatedKillerPuzzleDto> {
  const generated = await invokeCommand<RatedKillerPuzzleDto>(
    'start_killer_game',
    {
      difficulty,
      maxAttempts,
      requestId,
      seed: seed ?? null,
    },
    'Generator gagal membuat puzzle Killer.',
  )

  return validateRatedKillerPayload(generated, difficulty)
}

export async function generateKillerRatedPuzzle(
  seed: string,
  difficulty: KillerDifficulty,
  maxAttempts: number,
  requestId: string,
): Promise<RatedKillerPuzzleDto> {
  const generated = await invokeCommand<RatedKillerPuzzleDto>(
    'generate_killer_rated_puzzle',
    {
      seed,
      difficulty,
      maxAttempts,
      requestId,
    },
    'Generator gagal membuat puzzle Killer.',
  )

  return validateRatedKillerPayload(generated, difficulty)
}
