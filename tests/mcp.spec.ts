import { beforeEach, describe, expect, it, vi } from 'vitest'
import { commands } from '../src/bindings'
import { copyMcpConfig, mcpBusy, mcpConnection, mcpCopied, refreshMcp, toggleMcp } from '../src/stores/mcp.ts'
import { session } from '../src/stores/session.ts'

vi.mock('../src/bindings', () => ({
  commands: { mcpConnection: vi.fn(), setMcpEnabled: vi.fn(), copyMcpConfig: vi.fn() }
}))
vi.mock('../src/stores/ui', () => ({ toast: vi.fn() }))
vi.mock('../src/stores/session.ts', async () => {
  const { reactive } = await import('vue')
  return { session: reactive({ user: null, epoch: 0 }) }
})

const preview = { url: 'http://127.0.0.1:1234/mcp', claude: 'cli', codex: 'toml', json: '{}' }

beforeEach(() => {
  vi.resetAllMocks()
  session.user = { uid: 7, name: 'test', portrait: '' }
  session.epoch++
})

describe('只读 MCP', () => {
  it('游客不查询、不启动也不复制', async () => {
    session.user = null
    session.epoch++
    await refreshMcp()
    await toggleMcp()
    await copyMcpConfig('json')
    expect(commands.mcpConnection).not.toHaveBeenCalled()
    expect(commands.setMcpEnabled).not.toHaveBeenCalled()
    expect(commands.copyMcpConfig).not.toHaveBeenCalled()
  })

  it('只在本次开启时允许复制，关闭后不再复制', async () => {
    vi.mocked(commands.setMcpEnabled).mockImplementation(async (enabled) => ({
      status: 'ok' as const,
      data: enabled ? preview : null
    }))
    vi.mocked(commands.copyMcpConfig).mockResolvedValue({ status: 'ok', data: null })
    await copyMcpConfig('json')
    expect(commands.copyMcpConfig).not.toHaveBeenCalled()
    await toggleMcp()
    expect(commands.setMcpEnabled).toHaveBeenCalledWith(true, 7)
    expect(mcpConnection.value).toEqual(preview)
    await copyMcpConfig('json')
    expect(mcpCopied.value).toBe('json')
    await toggleMcp()
    expect(mcpCopied.value).toBeNull()
    expect(commands.setMcpEnabled).toHaveBeenCalledWith(false, 7)
    expect(mcpConnection.value).toBeNull()
    await copyMcpConfig('json')
    expect(commands.copyMcpConfig).toHaveBeenCalledExactlyOnceWith(7, 'json')
  })

  it('不会重复发起请求，换号后丢弃旧状态', async () => {
    vi.mocked(commands.mcpConnection).mockResolvedValue({ status: 'ok', data: preview })
    const oldRequest = refreshMcp()
    expect(mcpBusy.value).toBe(true)
    await toggleMcp()
    expect(commands.setMcpEnabled).not.toHaveBeenCalled()
    session.user = { uid: 8, name: 'next', portrait: '' }
    session.epoch++
    await oldRequest
    expect(mcpConnection.value).toBeNull()
    expect(mcpBusy.value).toBe(false)
  })
})
