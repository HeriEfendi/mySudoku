export interface WindowBounds {
  x: number
  y: number
  width: number
  height: number
}

export interface SavedWindowGeometry extends WindowBounds {
  maximized: boolean
  fullscreen: boolean
  alwaysOnTop: boolean
}

export interface MonitorBounds {
  x: number
  y: number
  width: number
  height: number
}

export function parseSavedWindowGeometry(value: string | null): SavedWindowGeometry | null {
  if (value === null) return null

  let parsed: unknown
  try {
    parsed = JSON.parse(value)
  } catch {
    throw new Error('Geometri jendela tersimpan tidak dapat dibaca.')
  }

  if (
    typeof parsed !== 'object' ||
    parsed === null ||
    !('x' in parsed) ||
    !('y' in parsed) ||
    !('width' in parsed) ||
    !('height' in parsed) ||
    !('maximized' in parsed) ||
    !('fullscreen' in parsed) ||
    !('alwaysOnTop' in parsed) ||
    typeof parsed.x !== 'number' ||
    !Number.isFinite(parsed.x) ||
    typeof parsed.y !== 'number' ||
    !Number.isFinite(parsed.y) ||
    typeof parsed.width !== 'number' ||
    !Number.isFinite(parsed.width) ||
    parsed.width <= 0 ||
    parsed.width > 32_000 ||
    typeof parsed.height !== 'number' ||
    !Number.isFinite(parsed.height) ||
    parsed.height <= 0 ||
    parsed.height > 32_000 ||
    typeof parsed.maximized !== 'boolean' ||
    typeof parsed.fullscreen !== 'boolean' ||
    typeof parsed.alwaysOnTop !== 'boolean'
  ) {
    throw new Error('Geometri jendela tersimpan memiliki format yang tidak valid.')
  }

  return {
    x: parsed.x,
    y: parsed.y,
    width: parsed.width,
    height: parsed.height,
    maximized: parsed.maximized,
    fullscreen: parsed.fullscreen,
    alwaysOnTop: parsed.alwaysOnTop,
  }
}

export function keepWindowVisible(
  bounds: WindowBounds,
  monitors: MonitorBounds[],
  minimumVisible = 120,
): WindowBounds {
  if (monitors.length === 0) return bounds

  const monitor = monitors.reduce((best, candidate) => {
    const candidateArea = intersectionArea(bounds, candidate)
    const bestArea = intersectionArea(bounds, best)
    if (candidateArea !== bestArea) return candidateArea > bestArea ? candidate : best
    return monitorDistanceSquared(bounds, candidate) < monitorDistanceSquared(bounds, best)
      ? candidate
      : best
  },
  )
  const visibleWidth = Math.min(minimumVisible, monitor.width)
  const visibleHeight = Math.min(minimumVisible, monitor.height)

  return {
    ...bounds,
    x: clamp(
      bounds.x,
      monitor.x - bounds.width + visibleWidth,
      monitor.x + monitor.width - visibleWidth,
    ),
    y: clamp(
      bounds.y,
      monitor.y - bounds.height + visibleHeight,
      monitor.y + monitor.height - visibleHeight,
    ),
  }
}

function intersectionArea(first: WindowBounds, second: MonitorBounds): number {
  const width = Math.max(
    0,
    Math.min(first.x + first.width, second.x + second.width) - Math.max(first.x, second.x),
  )
  const height = Math.max(
    0,
    Math.min(first.y + first.height, second.y + second.height) - Math.max(first.y, second.y),
  )
  return width * height
}

function monitorDistanceSquared(window: WindowBounds, monitor: MonitorBounds): number {
  const dx = Math.max(monitor.x - window.x - window.width, 0, window.x - monitor.x - monitor.width)
  const dy = Math.max(monitor.y - window.y - window.height, 0, window.y - monitor.y - monitor.height)
  return dx * dx + dy * dy
}

function clamp(value: number, minimum: number, maximum: number): number {
  return Math.min(Math.max(value, minimum), maximum)
}
