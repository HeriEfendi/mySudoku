import { AppIpcError, invokeCommand } from '../../../shared/api/ipcError'
import type { GeneratedPuzzleDto } from './GeneratedPuzzleDto'
import type { RatedClassicPuzzleDto } from './RatedClassicPuzzleDto'

export type ClassicDifficulty =
  | 'easy'
  | 'medium'
  | 'hard'
  | 'expert'
  | 'master'
  | 'extreme'

export async function generateClassicRatedPuzzle(
  seed: string,
  difficulty: ClassicDifficulty,
  maxAttempts: number,
  requestId: string,
): Promise<RatedClassicPuzzleDto> {
  const generated = await invokeCommand<RatedClassicPuzzleDto>(
    'generate_classic_rated_puzzle',
    {
      seed,
      difficulty,
      maxAttempts,
      requestId,
    },
    'Generator gagal membuat puzzle Classic.',
  )

  if (
    generated.puzzle.length !== 81 ||
    generated.solution.length !== 81 ||
    generated.puzzle.some((value) => !Number.isInteger(value) || value < 0 || value > 9) ||
    generated.solution.some((value) => !Number.isInteger(value) || value < 1 || value > 9) ||
    generated.difficulty !== difficulty ||
    !/^\d+$/.test(generated.seed) ||
    !/^\d+$/.test(generated.fingerprint)
  ) {
    throw new AppIpcError('INTERNAL', 'Generator mengembalikan data puzzle berating yang tidak valid.')
  }

  return generated
}

export async function cancelGeneration(requestId: string): Promise<boolean> {
  const cancelled = await invokeCommand<boolean>(
    'cancel_generation',
    { requestId },
    'Permintaan pembatalan gagal dikirim.',
  )
  if (typeof cancelled !== 'boolean') {
    throw new AppIpcError('INTERNAL', 'Backend mengembalikan status pembatalan yang tidak valid.')
  }
  return cancelled
}

export async function createRandomSeed(): Promise<string> {
  const seed = await invokeCommand<string>(
    'create_random_seed',
    undefined,
    'Seed acak perangkat gagal dibuat.',
  )
  if (!/^\d+$/.test(seed)) {
    throw new AppIpcError('INTERNAL', 'Sumber acak perangkat menghasilkan seed yang tidak valid.')
  }
  return seed
}

export async function generateClassicUniquePuzzle(
  seed: string,
  targetClues: number,
): Promise<GeneratedPuzzleDto> {
  const generated = await invokeCommand<GeneratedPuzzleDto>(
    'generate_classic_unique_puzzle',
    {
      seed,
      targetClues,
    },
    'Generator gagal membuat puzzle Classic.',
  )

  if (
    generated.puzzle.length !== 81 ||
    generated.solution.length !== 81 ||
    generated.puzzle.some((value) => !Number.isInteger(value) || value < 0 || value > 9) ||
    generated.solution.some((value) => !Number.isInteger(value) || value < 1 || value > 9)
  ) {
    throw new AppIpcError('INTERNAL', 'Generator mengembalikan data puzzle yang tidak valid.')
  }

  return generated
}
