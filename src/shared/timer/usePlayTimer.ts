import { onBeforeUnmount, onMounted, ref, watch, type Ref } from 'vue'

export interface UsePlayTimerOptions {
  elapsedSeconds: Ref<number>
  active: Ref<boolean>
  isAndroid?: boolean
  onTick?: (seconds: number) => void
}

export function detectAndroidPlatform(): boolean {
  return typeof navigator !== 'undefined' && /android/i.test(navigator.userAgent)
}

export function usePlayTimer(options: UsePlayTimerOptions) {
  const isAndroid = options.isAndroid ?? detectAndroidPlatform()
  const isPausedByLifecycle = ref(false)
  let intervalId: ReturnType<typeof setInterval> | null = null

  function clearTimer() {
    if (intervalId !== null) {
      clearInterval(intervalId)
      intervalId = null
    }
  }

  function syncInterval() {
    clearTimer()
    if (!options.active.value || isPausedByLifecycle.value) {
      return
    }
    intervalId = setInterval(() => {
      options.elapsedSeconds.value += 1
      options.onTick?.(options.elapsedSeconds.value)
    }, 1000)
  }

  function handleVisibilityChange() {
    if (!isAndroid || typeof document === 'undefined') {
      return
    }
    isPausedByLifecycle.value = document.hidden
    syncInterval()
  }

  function handlePageHide() {
    if (!isAndroid) return
    isPausedByLifecycle.value = true
    syncInterval()
  }

  watch(options.active, () => {
    syncInterval()
  })

  onMounted(() => {
    if (isAndroid && typeof document !== 'undefined') {
      isPausedByLifecycle.value = document.hidden
      document.addEventListener('visibilitychange', handleVisibilityChange)
      window.addEventListener('pagehide', handlePageHide)
    }
    syncInterval()
  })

  onBeforeUnmount(() => {
    clearTimer()
    if (typeof document !== 'undefined') {
      document.removeEventListener('visibilitychange', handleVisibilityChange)
    }
    if (typeof window !== 'undefined') {
      window.removeEventListener('pagehide', handlePageHide)
    }
  })

  return {
    isPausedByLifecycle,
  }
}
