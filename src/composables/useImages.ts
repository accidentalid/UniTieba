/* 发帖用的图片选择与上传（回帖框、发新帖弹窗共用）。
 *
 * 流程对照 Oolong `ReplyViewModel.send`：先选图，发送时再统一上传，
 * 把每张图的内容片段 `#(pic,picId,宽,高)` 拼到正文末尾。
 * 与 Oolong 的差异：这里选图时就上传（上传失败当场提示、可以重选），
 * 发送时不再等上传；发送前在本地压一遍（最长边不超过 MAX_EDGE）。 */
import { ref } from 'vue'
import { commands, type UploadedImage } from '../bindings'
import { call, errorMessage } from '../lib/api'
import { toast } from '../stores/ui'

/** 上传前在本地压一遍：最长边不超过这个像素数。 */
const MAX_EDGE = 1280
export const MAX_IMAGES = 9

export interface CompressedImage {
  bytes: number[]
  width: number
  height: number
}

/** 本地压缩成 JPEG 字节（动图只保留第一帧）。 */
export async function compressImage(file: File): Promise<CompressedImage> {
  const bitmap = await createImageBitmap(file)
  const scale = Math.min(1, MAX_EDGE / Math.max(bitmap.width, bitmap.height))
  const width = Math.max(1, Math.round(bitmap.width * scale))
  const height = Math.max(1, Math.round(bitmap.height * scale))
  const canvas = document.createElement('canvas')
  canvas.width = width
  canvas.height = height
  const context = canvas.getContext('2d')
  if (!context) throw new Error('无法处理这张图片')
  context.drawImage(bitmap, 0, 0, width, height)
  bitmap.close()
  const blob = await new Promise<Blob>((resolve, reject) =>
    canvas.toBlob((result) => (result ? resolve(result) : reject(new Error('图片压缩失败'))), 'image/jpeg', 0.9)
  )
  return { bytes: Array.from(new Uint8Array(await blob.arrayBuffer())), width, height }
}

export function useImages(forumName: () => string) {
  /** 已上传成功的图片；发送时把它们的内容片段拼进正文。 */
  const images = ref<UploadedImage[]>([])
  const uploading = ref(false)

  async function upload(file: File): Promise<void> {
    uploading.value = true
    try {
      const image = await compressImage(file)
      const uploaded = await call(
        commands.uploadImage({ ...image, forumName: forumName(), watermark: 'none', saveOrigin: false })
      )
      images.value = [...images.value, uploaded]
    } catch (err) {
      toast(errorMessage(err), { icon: 'info' })
    } finally {
      uploading.value = false
    }
  }

  /** 选图回调：同一个文件连选两次也要能触发 change，所以调用方要先清空 input 的值。 */
  function addFiles(files: File[]): void {
    const room = MAX_IMAGES - images.value.length
    if (files.length > room) toast(`最多带 ${MAX_IMAGES} 张图`, { icon: 'info' })
    for (const file of files.slice(0, Math.max(0, room))) void upload(file)
  }

  function remove(picId: string): void {
    images.value = images.value.filter((image) => image.picId !== picId)
  }

  function clear(): void {
    images.value = []
  }

  /** 正文 + 图片内容片段。 */
  function contentWithImages(body: string): string {
    return [body, ...images.value.map((image) => image.contentTag)].join('\n')
  }

  return { images, uploading, addFiles, remove, clear, contentWithImages }
}
