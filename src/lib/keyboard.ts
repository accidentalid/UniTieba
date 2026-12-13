/** WebView2 在输入法切换候选词时也会派发按键。229 兼容组合首尾 isComposing 已变为 false 的事件。 */
export function isImeKey(event: KeyboardEvent): boolean {
  return (
    event.isComposing || event.keyCode === 229 || (event.target as { composing?: boolean } | null)?.composing === true
  )
}

/** 只响应用户明确按下的一次确认键。输入法仍需要收到原本的默认事件。 */
export function confirmKey(event: KeyboardEvent, action: () => void): void {
  if (isImeKey(event)) return
  event.preventDefault()
  if (!event.repeat) action()
}
