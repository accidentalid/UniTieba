/* 需要二次确认的操作（不可撤销的，比如一键签到、退出登录）：
   第一次点进入确认态，再点才执行；一段时间没点自动退出确认态。 */
import { onBeforeUnmount, onDeactivated, ref } from 'vue'

export function useConfirm(action: () => Promise<void>, holdMs = 6000) {
  const confirming = ref(false)
  let timer = 0

  async function run(): Promise<void> {
    if (!confirming.value) {
      confirming.value = true
      timer = window.setTimeout(() => (confirming.value = false), holdMs)
      return
    }
    clearTimeout(timer)
    confirming.value = false
    await action()
  }

  onDeactivated(() => {
    clearTimeout(timer)
    confirming.value = false
  })
  onBeforeUnmount(() => clearTimeout(timer))

  return { confirming, run }
}
