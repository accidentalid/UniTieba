import { ref } from 'vue'
import { t } from '../lib/i18n.ts'
import { commands } from '../bindings.ts'
import { call, errorMessage } from '../lib/api.ts'
import { toast } from '../stores/ui.ts'

// 菜单与看图器共用，避免重复唤起系统保存对话框。
const saving = ref(false)
async function saveImage(src: string) {
  if (!src || saving.value) return
  saving.value = true
  try {
    if (await call(commands.saveImage(src))) toast(t('图片已保存', 'Image saved'), { icon: 'download' })
  } catch (err) {
    toast(errorMessage(err), { icon: 'info' })
  } finally {
    saving.value = false
  }
}
export function useSaveImage() {
  return { saving, saveImage }
}
