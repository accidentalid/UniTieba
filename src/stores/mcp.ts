/** 状态只在当前进程共享。Rust 管理生命周期和配置，前端不接触临时密钥。 */
import { ref, watch } from 'vue'
import { commands, type McpConfigPart, type McpConnection } from '../bindings'
import { call, errorMessage } from '../lib/api.ts'
import { session } from './session.ts'
import { toast } from './ui'

export const mcpConnection = ref<McpConnection | null>(null)
export const mcpBusy = ref(false)
export const mcpCopied = ref<McpConfigPart | null>(null)
let copiedTimer: ReturnType<typeof setTimeout> | undefined

function clearCopied(): void {
  clearTimeout(copiedTimer)
  mcpCopied.value = null
}

watch(
  () => session.epoch,
  () => {
    clearCopied()
    mcpConnection.value = null
    mcpBusy.value = false
  },
  { flush: 'sync' }
)

async function run(action: 'status' | 'toggle' | McpConfigPart): Promise<void> {
  if (!session.user || mcpBusy.value) return
  const { epoch, user } = session
  mcpBusy.value = true
  try {
    if (action !== 'status' && action !== 'toggle') {
      if (!mcpConnection.value) return
      await call(commands.copyMcpConfig(user.uid, action))
      if (epoch === session.epoch) {
        clearCopied()
        mcpCopied.value = action
        copiedTimer = setTimeout(clearCopied, 1500)
      }
      return
    }
    const connection =
      action === 'status'
        ? await call(commands.mcpConnection(user.uid))
        : await call(commands.setMcpEnabled(!mcpConnection.value, user.uid))
    if (epoch === session.epoch) {
      if (!connection) clearCopied()
      mcpConnection.value = connection
    }
  } catch (err) {
    if (epoch === session.epoch) toast(errorMessage(err), { icon: 'info' })
  } finally {
    if (epoch === session.epoch) mcpBusy.value = false
  }
}

export const refreshMcp = () => run('status')
export const toggleMcp = () => run('toggle')
export const copyMcpConfig = (part: McpConfigPart) => run(part)
