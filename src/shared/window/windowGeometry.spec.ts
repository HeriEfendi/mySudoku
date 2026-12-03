import { describe, expect, it } from 'vitest'
import { keepWindowVisible, parseSavedWindowGeometry } from './windowGeometry'

describe('window geometry', () => {
  it('rejects malformed saved geometry instead of applying an unsafe position', () => {
    expect(() => parseSavedWindowGeometry('{invalid')).toThrow(
      'Geometri jendela tersimpan tidak dapat dibaca.',
    )
    expect(() => parseSavedWindowGeometry('{"x":0}')).toThrow(
      'Geometri jendela tersimpan memiliki format yang tidak valid.',
    )
  })

  it('clamps a window from a removed monitor into the nearest available monitor', () => {
    expect(
      keepWindowVisible(
        { x: -2400, y: 120, width: 800, height: 600 },
        [
          { x: 0, y: 0, width: 1920, height: 1080 },
          { x: 3000, y: 0, width: 1920, height: 1080 },
        ],
      ),
    ).toEqual({ x: -680, y: 120, width: 800, height: 600 })
  })

  it('preserves a window position when it already overlaps an available monitor', () => {
    const bounds = { x: 900, y: 100, width: 800, height: 600 }
    expect(keepWindowVisible(bounds, [{ x: 0, y: 0, width: 1920, height: 1080 }])).toEqual(bounds)
  })
})
