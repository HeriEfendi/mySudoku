<script setup lang="ts">
import { isTauri } from '@tauri-apps/api/core'
import type { UnlistenFn } from '@tauri-apps/api/event'
import { PhysicalPosition, PhysicalSize } from '@tauri-apps/api/dpi'
import {
  availableMonitors,
  getCurrentWindow,
  type Monitor,
} from '@tauri-apps/api/window'
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { toAppIpcError } from '../api/ipcError'
import {
  keepWindowVisible,
  parseSavedWindowGeometry,
  type SavedWindowGeometry,
  type WindowBounds,
} from './windowGeometry'

const STORAGE_KEY = 'my-sudoku.window-geometry.v1'
const controlsVisible = ref(false)
const isMaximized = ref(false)
const isFullscreen = ref(false)
const isAlwaysOnTop = ref(false)
const errorMessage = ref('')
const appWindow = isTauri() ? getCurrentWindow() : null
let unlistenMoved: UnlistenFn | undefined
let unlistenResized: UnlistenFn | undefined
let persistenceQueue = Promise.resolve()

function getErrorMessage(error: unknown): string {
  return toAppIpcError(error, 'Pengaturan jendela gagal diterapkan.').message
}

function nativeWindow() {
  if (!appWindow) {
    throw new Error('Kontrol jendela hanya tersedia pada aplikasi desktop.')
  }
  return appWindow
}

function readStoredGeometry(): SavedWindowGeometry | null {
  return parseSavedWindowGeometry(localStorage.getItem(STORAGE_KEY))
}

function monitorBounds(monitors: Monitor[]) {
  return monitors.map((monitor) => ({
    x: monitor.position.x,
    y: monitor.position.y,
    width: monitor.size.width,
    height: monitor.size.height,
  }))
}

async function updateWindowState() {
  ;[isMaximized.value, isFullscreen.value, isAlwaysOnTop.value] = await Promise.all([
    nativeWindow().isMaximized(),
    nativeWindow().isFullscreen(),
    nativeWindow().isAlwaysOnTop(),
  ])
}

async function persistWindowState() {
  const stored = readStoredGeometry()
  const [maximized, fullscreen, alwaysOnTop] = await Promise.all([
    nativeWindow().isMaximized(),
    nativeWindow().isFullscreen(),
    nativeWindow().isAlwaysOnTop(),
  ])
  let bounds: WindowBounds | null = stored
    ? { x: stored.x, y: stored.y, width: stored.width, height: stored.height }
    : null

  if (!maximized && !fullscreen) {
    const [position, size] = await Promise.all([
      nativeWindow().outerPosition(),
      nativeWindow().innerSize(),
    ])
    bounds = { x: position.x, y: position.y, width: size.width, height: size.height }
  }

  if (!bounds) return

  const saved: SavedWindowGeometry = {
    ...bounds,
    maximized,
    fullscreen,
    alwaysOnTop,
  }
  localStorage.setItem(STORAGE_KEY, JSON.stringify(saved))
}

function queuePersistence() {
  persistenceQueue = persistenceQueue
    .then(persistWindowState)
    .catch((error: unknown) => {
      errorMessage.value = getErrorMessage(error)
    })
}

async function restoreWindowState() {
  const stored = readStoredGeometry()
  if (!stored) {
    await updateWindowState()
    return
  }

  const monitors = await availableMonitors()
  const position = keepWindowVisible(
    { x: stored.x, y: stored.y, width: stored.width, height: stored.height },
    monitorBounds(monitors),
  )
  await nativeWindow().setSize(new PhysicalSize(position.width, position.height))
  await nativeWindow().setPosition(new PhysicalPosition(position.x, position.y))

  if (stored.alwaysOnTop) {
    await nativeWindow().setAlwaysOnTop(true)
    const pinApplied = await nativeWindow().isAlwaysOnTop()
    if (!pinApplied) {
      throw new Error('Window manager menolak mode Selalu di atas.')
    }
  }

  if (stored.fullscreen) {
    await nativeWindow().setFullscreen(true)
  } else if (stored.maximized) {
    await nativeWindow().toggleMaximize()
  }
  await updateWindowState()
}

async function toggleMaximize() {
  errorMessage.value = ''
  try {
    await persistWindowState()
    await nativeWindow().toggleMaximize()
    await updateWindowState()
    queuePersistence()
  } catch (error) {
    errorMessage.value = getErrorMessage(error)
  }
}

async function toggleFullscreen() {
  errorMessage.value = ''
  try {
    await persistWindowState()
    await nativeWindow().setFullscreen(!isFullscreen.value)
    await updateWindowState()
    queuePersistence()
  } catch (error) {
    errorMessage.value = getErrorMessage(error)
  }
}

async function toggleAlwaysOnTop() {
  errorMessage.value = ''
  const requestedState = !isAlwaysOnTop.value
  try {
    await nativeWindow().setAlwaysOnTop(requestedState)
    await updateWindowState()
    queuePersistence()
    if (isAlwaysOnTop.value !== requestedState) {
      throw new Error('Window manager menolak mode Selalu di atas.')
    }
  } catch (error) {
    try {
      await updateWindowState()
    } catch (stateError) {
      errorMessage.value = `${getErrorMessage(error)} ${getErrorMessage(stateError)}`
      return
    }
    errorMessage.value = getErrorMessage(error)
  }
}

onMounted(async () => {
  if (!appWindow || /android/i.test(navigator.userAgent)) return
  controlsVisible.value = true

  try {
    await restoreWindowState()
  } catch (error) {
    errorMessage.value = getErrorMessage(error)
    try {
      await updateWindowState()
    } catch (stateError) {
      errorMessage.value = `${errorMessage.value} ${getErrorMessage(stateError)}`
    }
  }

  try {
    unlistenMoved = await nativeWindow().onMoved(queuePersistence)
    unlistenResized = await nativeWindow().onResized(queuePersistence)
  } catch (error) {
    errorMessage.value = getErrorMessage(error)
  }
})

onBeforeUnmount(() => {
  unlistenMoved?.()
  unlistenResized?.()
})
</script>

<template>
  <div v-if="controlsVisible" class="window-controls" role="group" aria-label="Kontrol jendela">
    <button
      type="button"
      :aria-pressed="isAlwaysOnTop"
      :title="isAlwaysOnTop ? 'Lepas Selalu di atas' : 'Aktifkan Selalu di atas'"
      @click="toggleAlwaysOnTop"
    >
      {{ isAlwaysOnTop ? 'Tersemat' : 'Sematkan' }}
    </button>
    <button
      type="button"
      :aria-pressed="isMaximized"
      :title="isMaximized ? 'Pulihkan ukuran jendela' : 'Maksimalkan jendela'"
      :disabled="isFullscreen"
      @click="toggleMaximize"
    >
      {{ isMaximized ? 'Pulihkan' : 'Maksimalkan' }}
    </button>
    <button
      type="button"
      :aria-pressed="isFullscreen"
      :title="isFullscreen ? 'Keluar dari layar penuh' : 'Masuk layar penuh'"
      @click="toggleFullscreen"
    >
      {{ isFullscreen ? 'Keluar penuh' : 'Layar penuh' }}
    </button>
    <span v-if="errorMessage" class="window-error" role="alert">{{ errorMessage }}</span>
  </div>
</template>

<style scoped>
.window-controls {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  flex-wrap: wrap;
  gap: 0.4rem;
}

.window-controls button {
  min-height: 2rem;
  padding: 0.35rem 0.65rem;
  border: 1px solid var(--color-line);
  border-radius: 0.6rem;
  background: var(--color-surface);
  color: var(--color-ink);
  font: inherit;
  font-size: 0.75rem;
  cursor: pointer;
}

.window-controls button[aria-pressed='true'] {
  border-color: var(--color-accent);
  background: var(--color-accent-soft);
  color: var(--color-accent);
}

.window-controls button:focus-visible {
  outline: 3px solid var(--color-accent);
  outline-offset: 2px;
}

.window-controls button:disabled {
  cursor: not-allowed;
  opacity: 0.55;
}

.window-error {
  flex-basis: 100%;
  color: var(--color-warning);
  font-size: 0.75rem;
  text-align: right;
}
</style>
