import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { invoke, isTauri } from '@tauri-apps/api/core'
import {
  THEME_STORAGE_KEY,
  applyThemeToDocument,
  initializeTheme,
  updateThemePreference,
} from './themePreference'

vi.mock('@tauri-apps/api/core', () => ({
  isTauri: vi.fn<typeof isTauri>().mockReturnValue(false),
  invoke: vi.fn<typeof invoke>(),
}))

function createMemoryStorage(): Storage {
  const store = new Map<string, string>()
  return {
    get length() {
      return store.size
    },
    clear: () => store.clear(),
    getItem: (key: string) => store.get(key) ?? null,
    key: (index: number) => Array.from(store.keys())[index] ?? null,
    removeItem: (key: string) => {
      store.delete(key)
    },
    setItem: (key: string, value: string) => {
      store.set(key, value)
    },
  }
}

describe('themePreference', () => {
  beforeEach(() => {
    vi.stubGlobal('localStorage', createMemoryStorage())
    delete document.documentElement.dataset.theme
    document.head.innerHTML = '<meta name="color-scheme" content="light dark">'
    vi.mocked(isTauri).mockReturnValue(false)
    vi.mocked(invoke).mockReset()
  })

  afterEach(() => {
    vi.unstubAllGlobals()
  })

  it('applies light, dark, and system to document and localStorage', async () => {
    await updateThemePreference('dark')
    expect(document.documentElement.dataset.theme).toBe('dark')
    expect(document.querySelector('meta[name="color-scheme"]')?.getAttribute('content')).toBe('dark')
    expect(localStorage.getItem(THEME_STORAGE_KEY)).toBe('dark')

    await updateThemePreference('system')
    expect(document.documentElement.dataset.theme).toBeUndefined()
    expect(document.querySelector('meta[name="color-scheme"]')?.getAttribute('content')).toBe(
      'light dark',
    )
    expect(localStorage.getItem(THEME_STORAGE_KEY)).toBeNull()
  })

  it('hydrates and persists theme via SQLite commands when running in Tauri', async () => {
    vi.mocked(isTauri).mockReturnValue(true)
    vi.mocked(invoke).mockResolvedValueOnce('light').mockResolvedValueOnce(undefined)

    const loaded = await initializeTheme()
    expect(loaded).toBe('light')
    expect(document.documentElement.dataset.theme).toBe('light')

    await updateThemePreference('dark')
    expect(invoke).toHaveBeenLastCalledWith('set_theme_preference', { theme: 'dark' })
    applyThemeToDocument('system')
  })
})
