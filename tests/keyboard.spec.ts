import { expect, it, vi } from 'vitest'
import { confirmKey } from '../src/lib/keyboard.ts'

it('候选词确认键留给输入法，正常回车只提交一次', () => {
  const submit = vi.fn()
  const enter = (init: KeyboardEventInit = {}) =>
    new KeyboardEvent('keydown', { key: 'Enter', cancelable: true, ...init })
  const legacy = enter()
  Object.defineProperty(legacy, 'keyCode', { value: 229 })
  for (const event of [enter({ isComposing: true }), legacy]) {
    confirmKey(event, submit)
    expect(event.defaultPrevented).toBe(false)
  }
  const input = Object.assign(document.createElement('input'), { composing: true })
  input.addEventListener('keydown', (event) => confirmKey(event, submit))
  input.dispatchEvent(enter())
  expect(submit).not.toHaveBeenCalled()
  input.composing = false
  expect(input.dispatchEvent(enter())).toBe(false)
  input.dispatchEvent(enter({ repeat: true }))
  expect(submit).toHaveBeenCalledTimes(1)
})
