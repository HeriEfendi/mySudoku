import { describe, expect, it } from 'vitest'
import { findKillerConflicts } from './killerConflicts'

describe('findKillerConflicts', () => {
  it('marks duplicates in rows, columns and 3x3 boxes', () => {
    const entries = Array.from({ length: 81 }, () => 0)
    entries[0] = 4
    entries[1] = 4
    entries[9] = 4
    expect(findKillerConflicts(entries, [])).toContain(0)
    expect(findKillerConflicts(entries, [])).toEqual([0, 1, 9])
  })

  it('marks cage duplicates and impossible sums but accepts partial sums below target', () => {
    const entries = Array.from({ length: 81 }, () => 0)
    entries[0] = 4
    entries[1] = 4
    const cage = { targetSum: 7, cells: [0, 1, 2] }
    expect(findKillerConflicts(entries, [cage])).toEqual([0, 1, 2])
    entries[1] = 2
    expect(findKillerConflicts(entries, [cage])).toEqual([])
    entries[1] = 5
    expect(findKillerConflicts(entries, [cage])).toEqual([0, 1, 2])
  })
})
