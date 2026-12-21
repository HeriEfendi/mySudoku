import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import SudokuBoard from './SudokuBoard.vue'

const grid = Array.from({ length: 81 }, () => 0)
grid[0] = 5
grid[4] = 5

describe('SudokuBoard', () => {
  it('renders 81 accessible cells and locks givens', () => {
    const wrapper = mount(SudokuBoard, {
      props: {
        grid,
        initialGrid: grid,
        selectedIndex: null,
        activeDigit: null,
      },
    })

    expect(wrapper.findAll('[role="gridcell"]')).toHaveLength(81)
    expect(wrapper.get('[data-cell-index="0"]').attributes('aria-label')).toContain(
      'angka awal terkunci',
    )
    expect(wrapper.get('[data-cell-index="0"]').classes()).toContain('is-fixed')
  })

  it('highlights every matching digit when a keypad digit is active and hides matching on empty cell without activeDigit', () => {
    const wrapper = mount(SudokuBoard, {
      props: {
        grid,
        initialGrid: grid,
        selectedIndex: null,
        activeDigit: 5,
      },
    })

    expect(wrapper.findAll('.is-match')).toHaveLength(2)

    const emptySelected = mount(SudokuBoard, {
      props: {
        grid,
        initialGrid: grid,
        selectedIndex: 1,
        activeDigit: null,
      },
    })
    expect(emptySelected.findAll('.is-match')).toHaveLength(0)
  })

  it('renders candidate notes, conflict indicators, and wrong indicators without relying on color only', () => {
    const notes = Array.from({ length: 81 }, () => [] as number[])
    notes[1] = [2, 7]

    const wrapper = mount(SudokuBoard, {
      props: {
        grid,
        initialGrid: grid,
        notes,
        selectedIndex: 0,
        activeDigit: null,
        conflictingIndices: [4],
        wrongIndices: [2],
      },
    })

    expect(wrapper.get('[data-cell-index="1"]').attributes('aria-label')).toContain('catatan 2 7')
    expect(wrapper.get('[data-cell-index="1"]').text()).toContain('2')
    expect(wrapper.get('[data-cell-index="4"]').classes()).toContain('is-conflicting')
    expect(wrapper.get('[data-cell-index="4"] .conflict-mark').text()).toBe('!')
    expect(wrapper.get('[data-cell-index="2"]').classes()).toContain('is-wrong')
    expect(wrapper.get('[data-cell-index="2"] .wrong-mark').text()).toBe('×')
  })

  it('emits cell selection and moves selection with arrow keys', async () => {
    const wrapper = mount(SudokuBoard, {
      props: {
        grid,
        initialGrid: grid,
        selectedIndex: 0,
        activeDigit: null,
      },
    })

    await wrapper.get('[data-cell-index="0"]').trigger('click')
    await wrapper.get('[data-cell-index="0"]').trigger('keydown', { key: 'ArrowRight' })

    expect(wrapper.emitted('select')).toEqual([[0], [1]])
  })

  it('disables cell input while no puzzle is loaded', () => {
    const wrapper = mount(SudokuBoard, {
      props: {
        grid: Array.from({ length: 81 }, () => 0),
        initialGrid: [],
        selectedIndex: null,
        activeDigit: null,
        disabled: true,
      },
    })

    expect(wrapper.get('[data-cell-index="0"]').attributes('disabled')).toBeDefined()
  })

  it('renders merged Killer cage outlines separately from the box grid', () => {
    const cages = [
      { targetSum: 10, cells: [0, 1] },
      { targetSum: 3, cells: [2] },
      { targetSum: 4, cells: [3] },
      { targetSum: 1, cells: Array.from({ length: 77 }, (_, index) => index + 4) },
    ]
    const wrapper = mount(SudokuBoard, {
      props: {
        grid: Array.from({ length: 81 }, () => 0),
        initialGrid: Array.from({ length: 81 }, () => 0),
        selectedIndex: null,
        activeDigit: null,
        cages,
      },
    })
    expect(wrapper.get('[data-cell-index="0"] .cage-target').text()).toBe('10')
    expect(wrapper.get('[data-cell-index="2"]').classes()).toContain('box-right')
    const paths = wrapper.findAll('.cage-overlay path').map((path) => path.attributes('d'))
    expect(paths).toContain('M 0 1.07 H 3')
    expect(paths).toContain('M 3 1 V 1.07')
    expect(paths).toContain('M 0 1.07 v 0.07')
  })

  it('marks Sudoku X diagonals and Hyper Sudoku extra regions', () => {
    const common = {
      grid: Array.from({ length: 81 }, () => 0),
      initialGrid: Array.from({ length: 81 }, () => 0),
      selectedIndex: null,
      activeDigit: null,
    }
    const xBoard = mount(SudokuBoard, { props: { ...common, variant: 'sudoku-x' } })
    expect(xBoard.get('[data-cell-index="40"]').classes()).toContain('is-special-region')
    expect(xBoard.get('[data-cell-index="40"]').attributes('aria-label')).toContain('diagonal utama')
    expect(xBoard.get('[data-cell-index="1"]').classes()).not.toContain('is-special-region')
    expect(xBoard.attributes('aria-label')).toContain('kedua diagonal')
    expect(xBoard.findAll('.variant-diagonal-overlay line')).toHaveLength(2)

    const xSelected = mount(SudokuBoard, { props: { ...common, variant: 'sudoku-x', selectedIndex: 0 } })
    expect(xSelected.get('[data-cell-index="80"]').classes()).toContain('is-related')

    const hyperBoard = mount(SudokuBoard, { props: { ...common, variant: 'hyper' } })
    expect(hyperBoard.get('[data-cell-index="10"]').classes()).toContain('is-special-region')
    expect(hyperBoard.get('[data-cell-index="10"]').attributes('aria-label')).toContain('region tambahan')
    expect(hyperBoard.get('[data-cell-index="0"]').classes()).not.toContain('is-special-region')
    expect(hyperBoard.attributes('aria-label')).toContain('empat region')
    expect(hyperBoard.findAll('.variant-hyper-overlay rect')).toHaveLength(4)

    const hyperSelected = mount(SudokuBoard, { props: { ...common, variant: 'hyper', selectedIndex: 10 } })
    expect(hyperSelected.get('[data-cell-index="30"]').classes()).toContain('is-related')
    // Cell 23 (r=2, c=5, box 1) is in Hyper region 1 and shares no row/col/box with cell 10 (r=1, c=1, box 0).
    expect(hyperSelected.get('[data-cell-index="23"]').classes()).not.toContain('is-related')
  })
})
