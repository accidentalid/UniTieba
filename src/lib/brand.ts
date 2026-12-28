import { t } from './i18n.ts'
/* 产品名称与 slogan：空状态、新标签页、登录弹窗共用这一处，要改文案只改这里 */
export const BRAND = {
  name: 'UniTieba',
  slogan: t('一个为桌面而生的第三方贴吧客户端', 'An independent Tieba client for desktop')
} as const
