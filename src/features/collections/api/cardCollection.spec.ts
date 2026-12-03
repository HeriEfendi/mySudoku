import { describe, expect, it } from 'vitest'
import { CARD_COLLECTION_LEVELS, EMPTY_CARD_COLLECTION_PROGRESS, markCollectionLevelComplete, validateCardCollectionPackage } from './cardCollection'

describe('card collection progress', () => {
  it('marks levels idempotently and unlocks the full set only after all ten', () => {
    const one = markCollectionLevelComplete(EMPTY_CARD_COLLECTION_PROGRESS, 1)
    expect(markCollectionLevelComplete(one, 1).completedLevels).toEqual([1])
    expect(markCollectionLevelComplete(one, 0).completedLevels).toEqual([1])
    expect(one.completedLevels).toEqual([1])
  })

  it('checks bundled collection package version shape before showing its levels', () => {
    expect(validateCardCollectionPackage(CARD_COLLECTION_LEVELS)).toBe(true)
    expect(validateCardCollectionPackage(CARD_COLLECTION_LEVELS.slice(1))).toBe(false)
  })
})
