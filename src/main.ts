import { createApp } from 'vue'
import Bootstrap from './Bootstrap.vue'
import './styles/tokens.css'
import './styles/base.css'
import './styles/shell.css'
import './styles/views.css'
import './styles/overlays.css'

import { installGlobalErrorHandlers } from './lib/diagnostics'

if (import.meta.env.DEV) {
  try {
    const { applyPreviewParams } = await import('./dev/preview')
    applyPreviewParams()
  } catch (e) {
    console.error('[dev/preview]', e)
  }
}

const app = createApp(Bootstrap)
installGlobalErrorHandlers(app)
app.mount('#app')
