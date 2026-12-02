import { beforeEach, describe, expect, it, vi } from 'vitest'
import { invoke } from '@tauri-apps/api/core'
import { generateKillerUniquePuzzle } from './killerGenerator'
import type { GeneratedKillerPuzzleDto } from './GeneratedKillerPuzzleDto'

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
})
