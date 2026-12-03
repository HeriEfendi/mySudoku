import { mount, flushPromises } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { PhysicalPosition, PhysicalSize } from '@tauri-apps/api/dpi'
import type { Monitor } from '@tauri-apps/api/window'
import DesktopWindowControls from './DesktopWindowControls.vue'

const windowApi = vi.hoisted(() => ({
  alwaysOnTop: false,
  acceptPin: true,
  availableMonitors: vi.fn<() => Promise<Monitor[]>>(),
  methods: {
    isMaximized: vi.fn<() => Promise<boolean>>(),
    isFullscreen: vi.fn<() => Promise<boolean>>(),
    isAlwaysOnTop: vi.fn<() => Promise<boolean>>(),
    setAlwaysOnTop: vi.fn<(value: boolean) => Promise<void>>(),
    toggleMaximize: vi.fn<() => Promise<void>>(),
    setFullscreen: vi.fn<(value: boolean) => Promise<void>>(),
    outerPosition: vi.fn<() => Promise<PhysicalPosition>>(),
    innerSize: vi.fn<() => Promise<PhysicalSize>>(),
    setSize: vi.fn<(value: PhysicalSize) => Promise<void>>(),
    setPosition: vi.fn<(value: PhysicalPosition) => Promise<void>>(),
    onMoved: vi.fn<(...args: unknown[]) => Promise<() => void>>(),
    onResized: vi.fn<(...args: unknown[]) => Promise<() => void>>(),
  },
}))
const storage = {
  clear: vi.fn<() => void>(),
  getItem: vi.fn<() => string | null>(),
  setItem: vi.fn<(key: string, value: string) => void>(),
}

vi.mock('@tauri-apps/api/core', () => ({ isTauri: () => true }))
vi.mock('@tauri-apps/api/window', () => ({
  availableMonitors: windowApi.availableMonitors,
  getCurrentWindow: () => windowApi.methods,
}))

describe('DesktopWindowControls', () => {
  beforeEach(() => {
    vi.stubGlobal('localStorage', storage)
    storage.clear.mockClear()
    storage.getItem.mockReturnValue(null)
    storage.setItem.mockClear()
    windowApi.alwaysOnTop = false
    windowApi.acceptPin = true
    windowApi.methods.isMaximized.mockResolvedValue(false)
    windowApi.methods.isFullscreen.mockResolvedValue(false)
    windowApi.methods.isAlwaysOnTop.mockImplementation(async () => windowApi.alwaysOnTop)
    windowApi.methods.outerPosition.mockResolvedValue(new PhysicalPosition(0, 0))
    windowApi.methods.innerSize.mockResolvedValue(new PhysicalSize(800, 600))
    windowApi.methods.setAlwaysOnTop.mockImplementation(async (value: boolean) => {
      if (windowApi.acceptPin) windowApi.alwaysOnTop = value
    })
    windowApi.methods.onMoved.mockResolvedValue(() => {})
    windowApi.methods.onResized.mockResolvedValue(() => {})
    windowApi.availableMonitors.mockResolvedValue([])
  })

  afterEach(() => {
    vi.unstubAllGlobals()
  })

  it('reflects confirmed always-on-top state', async () => {
    const wrapper = mount(DesktopWindowControls)
    await flushPromises()

    await wrapper.get('button[title="Aktifkan Selalu di atas"]').trigger('click')
    await flushPromises()

    expect(wrapper.get('button[aria-pressed="true"]').text()).toBe('Tersemat')
  })

  it('reports when the window manager refuses always-on-top', async () => {
    windowApi.acceptPin = false
    const wrapper = mount(DesktopWindowControls)
    await flushPromises()

    await wrapper.get('button[title="Aktifkan Selalu di atas"]').trigger('click')
    await flushPromises()

    expect(wrapper.get('[role="alert"]').text()).toBe('Window manager menolak mode Selalu di atas.')
    expect(wrapper.get('button[aria-pressed="false"]').text()).toBe('Sematkan')
  })
})
