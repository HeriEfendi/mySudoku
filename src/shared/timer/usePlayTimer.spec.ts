import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, ref } from 'vue'
import { mount } from '@vue/test-utils'
import { formatDuration } from './formatDuration'
import { usePlayTimer } from './usePlayTimer'

describe('formatDuration', () => {
  it('formats MM:SS under an hour and HH:MM:SS from 60 minutes upward', () => {
    expect(formatDuration(0)).toBe('00:00')
    expect(formatDuration(65)).toBe('01:05')
    expect(formatDuration(3599)).toBe('59:59')
    expect(formatDuration(3600)).toBe('01:00:00')
    expect(formatDuration(3661)).toBe('01:01:01')
  })
})

describe('usePlayTimer', () => {
  beforeEach(() => {
    vi.useFakeTimers()
  })

  afterEach(() => {
    vi.useRealTimers()
    Object.defineProperty(document, 'hidden', { configurable: true, value: false })
  })

  function mountTimer(isAndroid: boolean) {
    const elapsedSeconds = ref(0)
    const active = ref(true)
    const Comp = defineComponent({
      setup() {
        return usePlayTimer({ elapsedSeconds, active, isAndroid })
      },
      template: '<div />',
    })
    const wrapper = mount(Comp)
    return { elapsedSeconds, active, wrapper }
  }

  it('keeps running on desktop even when document becomes hidden or loses focus', () => {
    const { elapsedSeconds, wrapper } = mountTimer(false)
    vi.advanceTimersByTime(3000)
    expect(elapsedSeconds.value).toBe(3)

    Object.defineProperty(document, 'hidden', { configurable: true, value: true })
    document.dispatchEvent(new Event('visibilitychange'))
    vi.advanceTimersByTime(2000)
    expect(elapsedSeconds.value).toBe(5)

    wrapper.unmount()
  })

  it('pauses on Android when entering background and resumes in foreground', () => {
    const { elapsedSeconds, wrapper } = mountTimer(true)
    vi.advanceTimersByTime(2000)
    expect(elapsedSeconds.value).toBe(2)

    Object.defineProperty(document, 'hidden', { configurable: true, value: true })
    document.dispatchEvent(new Event('visibilitychange'))
    vi.advanceTimersByTime(5000)
    expect(elapsedSeconds.value).toBe(2)

    Object.defineProperty(document, 'hidden', { configurable: true, value: false })
    document.dispatchEvent(new Event('visibilitychange'))
    vi.advanceTimersByTime(3000)
    expect(elapsedSeconds.value).toBe(5)

    wrapper.unmount()
  })
})
