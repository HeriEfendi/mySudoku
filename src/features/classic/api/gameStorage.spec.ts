import { invoke } from '@tauri-apps/api/core'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { SNAPSHOT_SCHEMA_VERSION, recordClassicCompletion } from './gameStorage'

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn<typeof invoke>(),
}))

describe('gameStorage IPC contract', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    vi.mocked(invoke).mockResolvedValue(undefined)
  })

  it('uses snapshot schema version 3 and maps Classic completion to record_game_result', async () => {
    expect(SNAPSHOT_SCHEMA_VERSION).toBe(3)
    await recordClassicCompletion('hard', 145, 1)
    expect(invoke).toHaveBeenCalledWith('record_game_result', {
      mode: 'classic',
      difficulty: 'hard',
      solved: true,
      timedOut: false,
      elapsedSeconds: 145,
      hintsUsed: 1,
    })
  })
})
