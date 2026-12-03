import { beforeEach, describe, expect, it, vi } from 'vitest'
import { invoke } from '@tauri-apps/api/core'
import { AppIpcError, invokeCommand, toAppIpcError } from './ipcError'

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn<typeof invoke>(),
}))

describe('ipcError', () => {
  beforeEach(() => {
    vi.mocked(invoke).mockReset()
  })

  it('converts a typed Rust IpcErrorDto rejection into AppIpcError', async () => {
    vi.mocked(invoke).mockRejectedValueOnce({
      code: 'ATTEMPTS_EXHAUSTED',
      message: 'Tingkat Classic Master belum tercapai setelah 1000 percobaan.',
      retryable: true,
      details: null,
    })

    await expect(
      invokeCommand('generate_classic_rated_puzzle', {}, 'Fallback'),
    ).rejects.toMatchObject({
      name: 'AppIpcError',
      code: 'ATTEMPTS_EXHAUSTED',
      retryable: true,
      message: 'Tingkat Classic Master belum tercapai setelah 1000 percobaan.',
    })
  })

  it('preserves existing AppIpcError instances and wraps unknown rejections safely', () => {
    const original = new AppIpcError('CANCELLED', 'Dibatalkan.', { retryable: true })
    expect(toAppIpcError(original)).toBe(original)

    const unknown = toAppIpcError(42, 'Pesan bawaan')
    expect(unknown).toBeInstanceOf(AppIpcError)
    expect(unknown.code).toBe('INTERNAL')
    expect(unknown.message).toBe('Pesan bawaan')
  })
})
