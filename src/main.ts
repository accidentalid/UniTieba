import { createApp } from 'vue'
import App from './App.vue'
import './styles/tokens.css'
import './styles/base.css'
import './styles/shell.css'
import './styles/views.css'
import './styles/overlays.css'

if (import.meta.env.DEV) {
  try {
    const { applyPreviewParams } = await import('./dev/preview')
    applyPreviewParams()
  } catch (e) {
    console.error('[dev/preview]', e)
  }
}

createApp(App).mount('#app')
