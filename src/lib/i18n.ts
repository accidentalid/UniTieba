declare global {
  interface Window {
    /** 桌面端在 WebView 加载前写入，浏览器预览则使用首选语言。 */
    __UNITIEBA_LOCALE__?: 'zh' | 'en'
  }
}

// 只看首选语言。简繁中文共用现有中文文案，其他语言和未知环境统一用英文。
export function uiLanguage(locale?: string): 'zh' | 'en' {
  return /^zh(?:[-_.@]|$)/i.test(locale?.trim() ?? '') ? 'zh' : 'en'
}

export const isChinese = (globalThis.window?.__UNITIEBA_LOCALE__ ?? uiLanguage(globalThis.navigator?.language)) === 'zh'

/** 仅用于应用自身的文案，用户和贴吧内容原样显示。 */
export function t(zh: string, en: string): string {
  return isChinese ? zh : en
}
