import { describe, expect, it } from 'vitest'
import {
  emoticonIdByName,
  emoticonUrl,
  normalizeEmoticonId,
  registerEmoticon,
  splitTextEmoticons
} from '../src/lib/emoticons'

describe('贴吧表情解析（对照 Oolong EmoticonManager / EmoticonUtil）', () => {
  it('裸 image_emoticon 归一到 image_emoticon1', () => {
    expect(normalizeEmoticonId('image_emoticon')).toBe('image_emoticon1')
    expect(normalizeEmoticonId(' image_emoticon25 ')).toBe('image_emoticon25')
    expect(emoticonUrl('image_emoticon')).toBe('https://tb2.bdstatic.com/tb/editor/images/client/image_emoticon1.png')
  })

  it('合法客户端 id 直出 CDN 地址，旧别名按描述兜底，未知/非法 id 返回 null', () => {
    expect(emoticonUrl('image_emoticon125', '吃瓜')).toBe(
      'https://tb2.bdstatic.com/tb/editor/images/client/image_emoticon125.png'
    )
    expect(emoticonUrl('shade', '滑稽')).toBe('https://tb2.bdstatic.com/tb/editor/images/client/image_emoticon25.png')
    expect(emoticonUrl('../evil', '')).toBeNull()
    expect(emoticonUrl('custom_sticker', '未知贴纸')).toBeNull()
  })

  it('纯文本中的 #(表情名) 切分为表情图片，未收录的保持原样', () => {
    expect(splitTextEmoticons('普通文字没有表情')).toEqual([{ type: 'text', text: '普通文字没有表情' }])
    expect(splitTextEmoticons('你好#(滑稽)再来#(呼~)#(OK)#(噗)以及#(不存在的)')).toEqual([
      { type: 'text', text: '你好' },
      {
        type: 'emoji',
        id: 'image_emoticon25',
        desc: '滑稽',
        url: 'https://tb2.bdstatic.com/tb/editor/images/client/image_emoticon25.png'
      },
      { type: 'text', text: '再来' },
      {
        type: 'emoji',
        id: 'image_emoticon21',
        desc: '呼~',
        url: 'https://tb2.bdstatic.com/tb/editor/images/client/image_emoticon21.png'
      },
      {
        type: 'emoji',
        id: 'image_emoticon50',
        desc: 'OK',
        url: 'https://tb2.bdstatic.com/tb/editor/images/client/image_emoticon50.png'
      },
      {
        type: 'emoji',
        id: 'image_emoticon89',
        desc: '噗',
        url: 'https://tb2.bdstatic.com/tb/editor/images/client/image_emoticon89.png'
      },
      { type: 'text', text: '以及#(不存在的)' }
    ])
  })

  it('registerEmoticon 从帖子碎片学到新表情后可供纯文本解析', () => {
    registerEmoticon('image_emoticon125', '测试新表情')
    expect(emoticonIdByName('测试新表情')).toBe('image_emoticon125')
    expect(splitTextEmoticons('#(测试新表情)')).toEqual([
      {
        type: 'emoji',
        id: 'image_emoticon125',
        desc: '测试新表情',
        url: 'https://tb2.bdstatic.com/tb/editor/images/client/image_emoticon125.png'
      }
    ])
  })
})
