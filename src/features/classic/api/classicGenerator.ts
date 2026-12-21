import { isTauri } from '@tauri-apps/api/core'
import { AppIpcError, invokeCommand } from '../../../shared/api/ipcError'
import type { DifficultyOption } from '../../../shared/ui/DifficultyPicker.vue'
import type { BoardEvaluationDto } from './BoardEvaluationDto'
import type { GeneratedPuzzleDto } from './GeneratedPuzzleDto'
import type { HintDto } from './HintDto'
import type { RatedClassicPuzzleDto } from './RatedClassicPuzzleDto'

export type ClassicDifficulty =
  | 'easy'
  | 'medium'
  | 'hard'
  | 'expert'
  | 'master'
  | 'extreme'

export const CLASSIC_DEFAULT_MAX_ATTEMPTS = 1000

export const CLASSIC_DIFFICULTY_OPTIONS: DifficultyOption<ClassicDifficulty>[] = [
  { value: 'easy', label: 'Mudah', hint: 'Single dasar' },
  { value: 'medium', label: 'Sedang', hint: 'Kandidat & pasangan' },
  { value: 'hard', label: 'Sulit', hint: 'Triplet & X-Wing' },
  { value: 'expert', label: 'Ahli', hint: 'XY-Wing & coloring' },
  { value: 'master', label: 'Master', hint: 'Swordfish' },
  { value: 'extreme', label: 'Ekstrem', hint: 'Logika lanjutan' },
]

export function classicDifficultyLabel(difficulty: string): string {
  return CLASSIC_DIFFICULTY_OPTIONS.find((item) => item.value === difficulty)?.label ?? difficulty
}

function validateRatedClassicPayload(
  generated: RatedClassicPuzzleDto,
  expectedDifficulty: ClassicDifficulty,
): RatedClassicPuzzleDto {
  if (
    generated.puzzle.length !== 81 ||
    generated.solution.length !== 81 ||
    generated.puzzle.some((value) => !Number.isInteger(value) || value < 0 || value > 9) ||
    generated.solution.some((value) => !Number.isInteger(value) || value < 1 || value > 9) ||
    generated.difficulty !== expectedDifficulty ||
    !/^\d+$/.test(generated.seed) ||
    !/^\d+$/.test(generated.fingerprint)
  ) {
    throw new AppIpcError(
      'INTERNAL',
      'Generator mengembalikan data puzzle berating yang tidak valid.',
    )
  }

  return generated
}

export async function startClassicGame(
  difficulty: ClassicDifficulty,
  maxAttempts: number,
  requestId: string,
  seed?: string,
): Promise<RatedClassicPuzzleDto> {
  const generated = await invokeCommand<RatedClassicPuzzleDto>(
    'start_classic_game',
    {
      difficulty,
      maxAttempts,
      requestId,
      seed: seed ?? null,
    },
    'Generator gagal membuat puzzle Classic.',
  )

  return validateRatedClassicPayload(generated, difficulty)
}

export async function startVariantGame(
  variant: 'sudoku-x' | 'hyper',
  difficulty: ClassicDifficulty,
  maxAttempts: number,
  requestId: string,
  seed?: string,
): Promise<RatedClassicPuzzleDto> {
  const generated = await invokeCommand<RatedClassicPuzzleDto>(
    'start_variant_game',
    { variant, difficulty, maxAttempts, requestId, seed: seed ?? null },
    `Generator gagal membuat puzzle ${variant === 'sudoku-x' ? 'Sudoku X' : 'Hyper Sudoku'}.`,
  )
  return validateRatedClassicPayload(generated, difficulty)
}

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

  return validateRatedClassicPayload(generated, difficulty)
}

export async function evaluateClassicBoard(
  puzzle: number[],
  solution: number[],
  entries: number[],
  variant?: 'sudoku-x' | 'hyper',
): Promise<BoardEvaluationDto> {
  if (variant) {
    return invokeCommand<BoardEvaluationDto>(
      'evaluate_variant_board',
      { variant, puzzle, solution, entries },
      'Pemeriksaan papan variasi Sudoku gagal dijalankan.',
    )
  }
  return invokeCommand<BoardEvaluationDto>(
    'evaluate_classic_board',
    { puzzle, solution, entries },
    'Pemeriksaan papan Classic gagal dijalankan.',
  )
}

export async function requestClassicHint(
  puzzle: number[],
  solution: number[],
  entries: number[],
  preferredIndex?: number | null,
  variant?: 'sudoku-x' | 'hyper',
): Promise<HintDto> {
  const hint = variant
    ? await invokeCommand<HintDto>(
        'request_variant_hint',
        {
          variant,
          puzzle,
          solution,
          entries,
          preferredIndex: preferredIndex ?? null,
        },
        'Petunjuk variasi Sudoku gagal dibuat.',
      )
    : await invokeCommand<HintDto>(
        'request_classic_hint',
        {
          puzzle,
          solution,
          entries,
          preferredIndex: preferredIndex ?? null,
        },
        'Petunjuk gagal dibuat.',
      )
  if (
    !Number.isInteger(hint.index) ||
    hint.index < 0 ||
    hint.index >= 81 ||
    !Number.isInteger(hint.digit) ||
    hint.digit < 1 ||
    hint.digit > 9
  ) {
    throw new AppIpcError('INTERNAL', 'Backend mengembalikan data petunjuk yang tidak valid.')
  }
  return hint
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

export async function warmPuzzleCaches(todayIso: string): Promise<void> {
  if (!isTauri()) return
  await invokeCommand<void>(
    'warm_puzzle_caches',
    { todayIso },
    'Pra-pemuatan puzzle gagal dijalankan.',
  )
}

export async function warmSeededClassicPuzzles(
  targets: Array<{ difficulty: ClassicDifficulty; seed: string }>,
): Promise<void> {
  if (!isTauri() || targets.length === 0) return
  await invokeCommand<void>(
    'warm_seeded_classic_puzzles',
    { targets },
    'Pra-pemuatan puzzle terjadwal gagal dijalankan.',
  )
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
