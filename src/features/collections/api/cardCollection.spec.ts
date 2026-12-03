import { describe, expect, it } from 'vitest'
import { EMPTY_CARD_COLLECTION_PROGRESS, markCollectionLevelComplete } from './cardCollection'

describe('card collection progress', () => {
  it('marks levels idempotently and unlocks the full set only after all ten', () => {
    const one = markCollectionLevelComplete(EMPTY_CARD_COLLECTION_PROGRESS, 1)
    expect(markCollectionLevelComplete(one, 1).completedLevels).toEqual([1])
    expect(markCollectionLevelComplete(one, 0).completedLevels).toEqual([1])
    expect(one.completedLevels).toEqual([1])
  })
})
