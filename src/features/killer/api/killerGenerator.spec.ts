import { beforeEach, describe, expect, it, vi } from 'vitest'
import { invoke } from '@tauri-apps/api/core'
import { generateKillerRatedPuzzle, generateKillerUniquePuzzle } from './killerGenerator'
import type { GeneratedKillerPuzzleDto } from './GeneratedKillerPuzzleDto'
import type { RatedKillerPuzzleDto } from './RatedKillerPuzzleDto'

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn<typeof invoke>() }))

const solution = Array.from(
  '534678912672195348198342567859761423426853791713924856961537284287419635345286179',
  Number,
)

const validPuzzle: GeneratedKillerPuzzleDto = {
  puzzle: Array.from({ length: 81 }, () => 0),
  solution,
  cages: solution.map((digit, cell) => ({ targetSum: digit, cells: [cell] })),
  seed: '42',
  generatorVersion: 1,
  fingerprint: '123',
}
const ratedPuzzle: RatedKillerPuzzleDto = {
  ...validPuzzle,
  generatorVersion: 2,
  difficulty: 'hard',
  difficultyRating: 800,
  highestTechnique: 'triple',
  ratingSteps: 40,
  attempts: 2,
}

describe('generateKillerUniquePuzzle', () => {
  const invokeMock = vi.mocked(invoke)

  beforeEach(() => {
    invokeMock.mockResolvedValue(validPuzzle)
  })

  it('accepts a complete Killer puzzle payload', async () => {
    await expect(generateKillerUniquePuzzle('42')).resolves.toEqual(validPuzzle)
  })

  it('rejects cage targets that do not match the solution', async () => {
    invokeMock.mockResolvedValue({
      ...validPuzzle,
      cages: [{ targetSum: 9, cells: [0] }, ...validPuzzle.cages.slice(1)],
    })

    await expect(generateKillerUniquePuzzle('42')).rejects.toThrow(
      'Generator Killer mengembalikan data puzzle yang tidak valid.',
    )
  })

  it('requests and validates the selected rated difficulty', async () => {
    invokeMock.mockResolvedValue(ratedPuzzle)

    await expect(generateKillerRatedPuzzle('42', 'hard', 100, 'request-1')).resolves.toEqual(
      ratedPuzzle,
    )
    expect(invokeMock).toHaveBeenCalledWith('generate_killer_rated_puzzle', {
      seed: '42',
      difficulty: 'hard',
      maxAttempts: 100,
      requestId: 'request-1',
    })
  })
})
