import { isTauri } from '@tauri-apps/api/core'
import { ref } from 'vue'
import { invokeCommand } from '../api/ipcError'

export type ThemePreference = 'system' | 'light' | 'dark'

export const THEME_STORAGE_KEY = 'my-sudoku.theme-mode.v1'

const currentTheme = ref<ThemePreference>(readStoredTheme())
const systemPrefersDark = ref(readSystemPrefersDark())
let mediaListenerAttached = false

function isValidTheme(value: unknown): value is ThemePreference {
  return value === 'system' || value === 'light' || value === 'dark'
}

function readStoredTheme(): ThemePreference {
  try {
    const raw = localStorage.getItem(THEME_STORAGE_KEY)
    return isValidTheme(raw) ? raw : 'system'
  } catch {
    return 'system'
  }
}

function readSystemPrefersDark(): boolean {
  if (typeof window === 'undefined' || typeof window.matchMedia !== 'function') {
    return false
  }
  return window.matchMedia('(prefers-color-scheme: dark)').matches
}

export function applyThemeToDocument(theme: ThemePreference): void {
  if (typeof document === 'undefined') return

  const meta = document.querySelector<HTMLMetaElement>('meta[name="color-scheme"]')
  if (theme === 'system') {
    meta?.setAttribute('content', 'light dark')
    delete document.documentElement.dataset.theme
  } else {
    meta?.setAttribute('content', theme)
    document.documentElement.dataset.theme = theme
  }
}

function writeStoredTheme(theme: ThemePreference): void {
  try {
    if (theme === 'system') {
      localStorage.removeItem(THEME_STORAGE_KEY)
    } else {
      localStorage.setItem(THEME_STORAGE_KEY, theme)
    }
  } catch {
    // Tetap terapkan tema di DOM meski localStorage tidak tersedia.
  }
}

export function attachSystemThemeListener(): void {
  if (mediaListenerAttached || typeof window === 'undefined' || typeof window.matchMedia !== 'function') {
    return
  }
  mediaListenerAttached = true
  const media = window.matchMedia('(prefers-color-scheme: dark)')
  systemPrefersDark.value = media.matches
  media.addEventListener('change', (event) => {
    systemPrefersDark.value = event.matches
  })
}

export async function initializeTheme(): Promise<ThemePreference> {
  attachSystemThemeListener()
  applyThemeToDocument(currentTheme.value)

  if (!isTauri()) {
    return currentTheme.value
  }

  const stored = await invokeCommand<string>(
    'get_theme_preference',
    undefined,
    'Preferensi tema gagal dimuat.',
  )
  const valid = isValidTheme(stored) ? stored : 'system'
  currentTheme.value = valid
  writeStoredTheme(valid)
  applyThemeToDocument(valid)
  return valid
}

export async function updateThemePreference(theme: ThemePreference): Promise<void> {
  currentTheme.value = theme
  writeStoredTheme(theme)
  applyThemeToDocument(theme)

  if (!isTauri()) {
    return
  }

  await invokeCommand<void>(
    'set_theme_preference',
    { theme },
    'Preferensi tema gagal disimpan ke penyimpanan lokal.',
  )
}

export function useThemePreference() {
  return {
    currentTheme,
    systemPrefersDark,
    initializeTheme,
    updateThemePreference,
  }
}
