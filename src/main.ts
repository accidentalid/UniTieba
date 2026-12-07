import { createApp } from 'vue'
import App from './App.vue'
import './styles/tokens.css'
import './styles/base.css'
import './styles/shell.css'
import './styles/views.css'
import './styles/overlays.css'

if (import.meta.env.DEV) {
  const { applyPreviewParams } = await import('./dev/preview')
  applyPreviewParams()
}

createApp(App).mount('#app')
