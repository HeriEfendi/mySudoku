import { describe, expect, it } from 'vitest'
import { tickCountdown } from './countdown'

describe('timed challenge countdown', () => {
  it('decreases once per active tick and clamps at zero', () => {
    expect(tickCountdown(300)).toBe(299)
    expect(tickCountdown(1)).toBe(0)
    expect(tickCountdown(0)).toBe(0)
  })
})
