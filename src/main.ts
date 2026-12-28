import { createApp } from 'vue'
import { isTauri } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import './styles/tokens.css'
import './styles/base.css'
import './styles/shell.css'
import './styles/views.css'
import './styles/overlays.css'

import { installGlobalErrorHandlers } from './lib/diagnostics'
import { t } from './lib/i18n.ts'

document.documentElement.lang = t('zh-CN', 'en')

const mini = isTauri()
  ? getCurrentWindow().label === 'mini'
  : import.meta.env.DEV && new URLSearchParams(location.search).has('mini')
if (import.meta.env.DEV && !mini) {
  try {
    const { applyPreviewParams } = await import('./dev/preview')
    applyPreviewParams()
  } catch (e) {
    console.error('[dev/preview]', e)
  }
}

// 独立入口避免子窗口启动主应用、恢复登录态或注册历史记录的写入逻辑。
const root = mini ? await import('./mini/MiniApp.vue') : await import('./Bootstrap.vue')
const app = createApp(root.default)
installGlobalErrorHandlers(app)
app.mount('#app')
