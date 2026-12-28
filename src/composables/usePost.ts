/* 发帖（回复 / 发新帖）的公共流程：首次提交不带验证码；服务端要求验证时，
 * 旧式字符验证码交给用户输入后带答案重发，滑块等应用内做不了的验证直接报错。 */
import { t } from '../lib/i18n.ts'
import { ref, shallowRef } from 'vue'
import type { CaptchaAnswer, CaptchaChallenge, PostOutcome } from '../bindings'

type Request = (captcha: CaptchaAnswer | null) => Promise<PostOutcome>

/** 发出去之后的结果（已发出；不含「需要验证」那种）。 */
export type Posted = Extract<PostOutcome, { kind: 'posted' }>

export function usePost() {
  const sending = ref(false)
  /** 等用户输入的字符验证码；null 表示当前没有待验证的提交。 */
  const challenge = shallowRef<CaptchaChallenge | null>(null)
  let pending: Request | null = null

  async function submit(request: Request, captcha: CaptchaAnswer | null): Promise<Posted | null> {
    sending.value = true
    try {
      const outcome = await request(captcha)
      if (outcome.kind === 'posted') return outcome
      if (outcome.verification === 'captcha' && outcome.captcha) {
        if (outcome.captcha.picUrl || outcome.captcha.extra?.slideImg || outcome.captcha.extra?.endpoint) {
          // 记住这次提交，用户完成网页验证或字符验证码后原样重发
          challenge.value = outcome.captcha
          pending = request
          return null
        }
      }
      if (outcome.verification === 'accountAccess') {
        throw new Error(
          outcome.message ||
            t(
              '账号触发安全验证，请先在官方客户端按提示完成验证后再试',
              'Complete the security check in the official Tieba app, then try again.'
            )
        )
      }
      if (outcome.verification === 'security') {
        throw new Error(
          outcome.message ||
            t(
              '需要绑定手机号或完成人脸安全校验后才可继续操作',
              'Link a phone number or complete facial verification to continue.'
            )
        )
      }
      throw new Error(
        outcome.message ||
          t(
            '账号需要完成安全验证，请先在官方客户端按提示处理',
            'Verify your account in the official Tieba app to continue.'
          )
      )
    } finally {
      sending.value = false
    }
  }

  /** 提交一次。返回 null 表示在等用户输验证码（challenge 已就位）。 */
  function send(request: Request): Promise<Posted | null> {
    return submit(request, null)
  }

  /** 用户填完验证码后重发。仍返回 null 表示验证码不对、服务端换了一张新图。 */
  async function answer(code: string): Promise<Posted | null> {
    const current = challenge.value
    if (!pending || !current) throw new Error(t('没有待验证的提交', 'No submission is awaiting verification.'))
    const outcome = await submit(pending, {
      vcode: code,
      vcodeMd5: current.vcodeMd5,
      vcodeType: current.vcodeType
    })
    if (outcome) {
      challenge.value = null
      pending = null
    }
    return outcome
  }

  /** 用户放弃验证。 */
  function cancel(): void {
    challenge.value = null
    pending = null
  }

  return { sending, challenge, send, answer, cancel }
}
