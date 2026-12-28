import type { InjectionKey } from 'vue'
import { t } from './i18n.ts'
import type { ContentFragment } from '../bindings.ts'

export interface GalleryImage {
  url: string
  thumb: string
  owner: number
  label: string
}
interface Source {
  id: number
  floor?: number
  contents: ContentFragment[]
}
export const galleryKey: InjectionKey<() => GalleryImage[]> = Symbol('loaded images')

export function picture(fragment: Extract<ContentFragment, { type: 'image' }>) {
  return {
    url: fragment.urlOrigin || fragment.url960 || fragment.url720,
    thumb: fragment.url960 || fragment.url720 || fragment.urlOrigin
  }
}

// 按屏幕上的楼层顺序生成快照。用来源和序号定位，允许同一个链接出现多次。
export function collectImages(rows: Source[], parentFloor?: number): GalleryImage[] {
  return rows.flatMap((row, index) => {
    const label =
      parentFloor === undefined
        ? t(`第 ${row.floor} 楼`, `#${row.floor}`)
        : t(`第 ${parentFloor} 楼 · 回复 ${index + 1}`, `#${parentFloor} · Reply ${index + 1}`)
    return row.contents.flatMap((part) => {
      if (part.type !== 'image') return []
      const img = picture(part)
      return img.url ? [{ ...img, owner: row.id, label }] : []
    })
  })
}
