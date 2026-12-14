import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import NumberPad from './NumberPad.vue'

describe('NumberPad', () => {
  it('disables digits that reached 9 entries while keeping other digits enabled', async () => {
    const counts = [0, 9, 8, 0, 9, 3, 9, 1, 5, 9]
    const wrapper = mount(NumberPad, {
      props: {
        counts,
        activeDigit: null,
      },
    })

    const key1 = wrapper.get('[aria-label^="Angka 1,"]')
    const key2 = wrapper.get('[aria-label^="Angka 2,"]')
    const key9 = wrapper.get('[aria-label^="Angka 9,"]')

    expect(key1.attributes('disabled')).toBeDefined()
    expect(key1.classes()).toContain('is-exhausted')
    expect(key1.attributes('aria-label')).toContain('kuota penuh')

    expect(key9.attributes('disabled')).toBeDefined()
    expect(key2.attributes('disabled')).toBeUndefined()
    expect(key2.classes()).not.toContain('is-exhausted')

    await key1.trigger('click')
    await key2.trigger('click')

    expect(wrapper.emitted('choose')).toEqual([[2]])
  })

  it('re-enables a digit when its count drops below 9', async () => {
    const wrapper = mount(NumberPad, {
      props: {
        counts: [0, 9, 0, 0, 0, 0, 0, 0, 0, 0],
        activeDigit: 1,
      },
    })

    expect(wrapper.get('[aria-label^="Angka 1,"]').attributes('disabled')).toBeDefined()

    await wrapper.setProps({
      counts: [0, 8, 0, 0, 0, 0, 0, 0, 0, 0],
      activeDigit: null,
    })

    expect(wrapper.get('[aria-label^="Angka 1,"]').attributes('disabled')).toBeUndefined()
    expect(wrapper.get('[aria-label^="Angka 1,"]').classes()).not.toContain('is-exhausted')
  })
})
