/* 发帖用的图片选择与上传（回帖框、发新帖弹窗共用）。
 *
 * 读取原始字节为 Base64 后交由 Rust 后端 `uploadRawImage`：
 * 自动识别 GIF/PNG/JPEG/WebP 魔数、按 EXIF 旋正并脱敏私有段，
 * 符合原图/标准阈值的 GIF/PNG/JPEG 直接无损分块上传，其余安全转换后上传。 */
import { t } from '../lib/i18n.ts'
import { ref } from 'vue'
import { commands, type PictureWatermark, type UploadedImage } from '../bindings'
import { call, errorMessage } from '../lib/api'
import { toast } from '../stores/ui'

export const MAX_IMAGES = 9
const MAX_RAW_FILE_BYTES = 32 * 1024 * 1024

/** 把原始文件字节编码为标准 Base64。 */
export async function fileToBase64(file: Blob): Promise<string> {
  if (file.size > MAX_RAW_FILE_BYTES) {
    throw new Error(t('单张图片不能超过 32 MB', 'Each image must be 32 MB or smaller.'))
  }
  const bytes = new Uint8Array(await file.arrayBuffer())
  let binary = ''
  const chunk = 0x8000
  for (let i = 0; i < bytes.length; i += chunk) {
    binary += String.fromCharCode(...bytes.subarray(i, i + chunk))
  }
  return btoa(binary)
}

/** 从剪贴板或拖拽 DataTransfer 中提取图片文件。 */
export function imagesFromDataTransfer(dt: DataTransfer | null): File[] {
  if (!dt) return []
  const out: File[] = []
  if (dt.items?.length) {
    for (const item of Array.from(dt.items)) {
      if (item.kind === 'file' && item.type.startsWith('image/')) {
        const f = item.getAsFile()
        if (f) out.push(f)
      }
    }
    if (out.length) return out
  }
  return Array.from(dt.files ?? []).filter((f) => f.type.startsWith('image/'))
}

export function useImages(forumName: () => string) {
  /** 已上传成功的图片；发送时把它们的内容片段拼进正文。 */
  const images = ref<UploadedImage[]>([])
  const uploading = ref(false)
  const saveOrigin = ref(false)
  const watermark = ref<PictureWatermark>('none')

  async function upload(file: File): Promise<void> {
    uploading.value = true
    try {
      const bytesBase64 = await fileToBase64(file)
      const uploaded = await call(
        commands.uploadRawImage({
          bytesBase64,
          forumName: forumName(),
          watermark: watermark.value,
          saveOrigin: saveOrigin.value
        })
      )
      images.value = [...images.value, uploaded]
    } catch (err) {
      toast(errorMessage(err), { icon: 'info', duration: 4000 })
    } finally {
      uploading.value = false
    }
  }

  /** 选图 / 粘贴 / 拖拽回调：超出上限截断并提示。 */
  function addFiles(files: File[]): void {
    const valid = files.filter((f) => !f.type || f.type.startsWith('image/'))
    if (!valid.length) return
    const room = MAX_IMAGES - images.value.length
    if (valid.length > room)
      toast(t(`最多带 ${MAX_IMAGES} 张图`, `You can attach up to ${MAX_IMAGES} images.`), { icon: 'info' })
    for (const file of valid.slice(0, Math.max(0, room))) void upload(file)
  }

  function remove(picId: string): void {
    images.value = images.value.filter((image) => image.picId !== picId)
  }

  function clear(): void {
    images.value = []
  }

  /** 正文 + 图片内容片段。 */
  function contentWithImages(body: string): string {
    return [body, ...images.value.map((image) => image.contentTag)].filter(Boolean).join('\n')
  }

  return { images, uploading, saveOrigin, watermark, addFiles, remove, clear, contentWithImages }
}
