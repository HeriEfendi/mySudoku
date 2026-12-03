import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import ConfirmDialog from './ConfirmDialog.vue'

describe('ConfirmDialog', () => {
  it('emits confirm and cancel when dialog closes with returnValue', async () => {
    const wrapper = mount(ConfirmDialog, {
      props: {
        open: true,
        title: 'Gunakan petunjuk?',
        message: 'Satu sel kosong akan diisi dari solusi.',
      },
    })

    const dialog = wrapper.get('dialog').element as HTMLDialogElement
    dialog.returnValue = 'confirm'
    await wrapper.get('dialog').trigger('close')
    expect(wrapper.emitted('confirm')).toHaveLength(1)

    dialog.returnValue = 'cancel'
    await wrapper.get('dialog').trigger('close')
    expect(wrapper.emitted('cancel')).toHaveLength(1)
  })
})
