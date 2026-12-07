import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { clearMocks } from '@tauri-apps/api/mocks'
import { commands, mockCommands } from '../src/bindings'
import { installMockBackend } from '../src/dev/mock-backend'
import { toErrorPayload } from '../src/lib/ipc'

// 走的是真实的生成绑定：参数打包、typedError 包装、mock 分发都不打桩，
// 只把最底层的 Tauri IPC 换成 mockCommands。
beforeEach(() => {
  installMockBackend()
})
afterEach(() => {
  clearMocks()
})

describe('类型化命令绑定（mock 后端）', () => {
  it('成功：返回 ok 与归一化的 ThreadPage', async () => {
    const before = Math.floor(Date.now() / 1000)
    const outcome = await commands.getThreads('csgo', 1, 3, 'reply', false)
    const after = Math.floor(Date.now() / 1000)
    expect(outcome.status).toBe('ok')
    if (outcome.status !== 'ok') return
    const { forum, page, threads } = outcome.data
    expect(forum).toEqual({ id: 1, name: 'csgo' })
    expect(threads).toHaveLength(3)
    const [first, , third] = threads
    if (!first || !third) throw new Error('本页应有三条帖子')
    // 原型数据是展示用的：数字是「6.8万」这类文本、时间是「2小时前」，这里应已还原成数值
    expect(first).toMatchObject({
      id: 1,
      title: '蝴蝶刀正式下6000，导购都撤了，这市场还有得救吗？17日晚8点救市峰会',
      isTop: false,
      isGood: true,
      replyNum: 312,
      viewNum: 68000,
      agree: 238,
      authorName: '贴吧游戏'
    })
    expect(first.createTime).toBeGreaterThanOrEqual(before - 2 * 3600)
    expect(first.createTime).toBeLessThanOrEqual(after - 2 * 3600)
    // 第三条是吧务组的置顶帖
    expect(threads.slice(1).map((t) => t.isTop)).toEqual([false, true])
    expect(third.viewNum).toBe(384000)
    expect(page).toMatchObject({ currentPage: 1, totalCount: 7, totalPage: 3, hasPrev: false, hasMore: true })
  })

  it('分页：末页只剩部分帖子，没有更多但有上一页', async () => {
    const outcome = await commands.getThreads('csgo', 3, 3, 'reply', false)
    expect(outcome.status).toBe('ok')
    if (outcome.status !== 'ok') return
    expect(outcome.data.threads).toHaveLength(1)
    expect(outcome.data.page).toMatchObject({ currentPage: 3, hasPrev: true, hasMore: false })
  })

  it('参数会按命令签名原样传给后端', async () => {
    let received: unknown
    mockCommands({
      getThreads: (args) => {
        received = args
        throw { kind: 'api', code: 0, message: 'stop' }
      }
    })
    await commands.getThreads('vct', 2, 30, 'create', true)
    // 键名是 camelCase，与 Rust 侧的参数名一一对应
    expect(received).toEqual({ fname: 'vct', page: 2, pageSize: 30, sort: 'create', isGood: true })
  })

  it('业务错误：吧不存在时返回 error 载荷，不抛异常', async () => {
    const outcome = await commands.getThreads('不存在的吧', 1, 20, 'reply', false)
    expect(outcome).toEqual({
      status: 'error',
      error: { kind: 'api', code: 4, message: '吧不存在: 不存在的吧' }
    })
  })

  it('参数错误：页码与条数越界', async () => {
    const outcome = await commands.getThreads('csgo', 0, 20, 'reply', false)
    expect(outcome.status).toBe('error')
    if (outcome.status !== 'error') return
    expect(outcome.error.kind).toBe('invalid_input')
    expect(outcome.error.code).toBeNull()
  })

  it('框架错误：没有注册处理器的命令原样抛出 Error', async () => {
    mockCommands({})
    await expect(commands.getThreads('csgo', 1, 20, 'reply', false)).rejects.toThrow(
      "No mock handler registered for command 'get_threads'"
    )
  })

  it('真实运行时的框架错误以字符串 reject：不抛异常，而是落在 error 位', async () => {
    // Tauri 对没走到命令体的失败（参数反序列化失败、命令不存在）是以字符串 reject 的
    const message = 'invalid args `page` for command `get_threads`: invalid type: string "", expected u32'
    mockCommands({
      getThreads: () => {
        throw message
      }
    })
    const outcome = await commands.getThreads('csgo', 1, 20, 'reply', false)
    expect(outcome.status).toBe('error')
    if (outcome.status !== 'error') return
    expect(outcome.error).toBe(message)
    expect(toErrorPayload(outcome.error)).toEqual({ kind: 'framework', code: null, message })
  })
})

describe('toErrorPayload', () => {
  it('形状正确的 ErrorPayload 只保留三个字段', () => {
    const extra = { kind: 'api', code: 4, message: '吧不存在', detail: '多余字段' }
    expect(toErrorPayload(extra)).toEqual({ kind: 'api', code: 4, message: '吧不存在' })
    expect(toErrorPayload({ kind: 'network', code: null, message: '请求超时' })).toEqual({
      kind: 'network',
      code: null,
      message: '请求超时'
    })
  })

  it('字符串、Error、畸形对象都归为 framework 且没有业务码', () => {
    expect(toErrorPayload('invalid args')).toEqual({ kind: 'framework', code: null, message: 'invalid args' })
    expect(toErrorPayload(new Error('boom'))).toEqual({ kind: 'framework', code: null, message: 'boom' })
    expect(toErrorPayload({ code: 4, message: '缺 kind' })).toEqual({
      kind: 'framework',
      code: null,
      message: '缺 kind'
    })
    // 带 kind 但业务码类型不对，同样不信任
    expect(toErrorPayload({ kind: 'api', code: '4', message: 'x' })).toEqual({
      kind: 'framework',
      code: null,
      message: 'x'
    })
  })

  it('空信息与非对象值有兜底', () => {
    expect(toErrorPayload('')).toEqual({ kind: 'framework', code: null, message: '未知的运行时错误' })
    expect(toErrorPayload(null).message).toBe('null')
    expect(toErrorPayload(42).message).toBe('42')
    const circular: Record<string, unknown> = {}
    circular.self = circular
    expect(toErrorPayload(circular).kind).toBe('framework')
  })
})
