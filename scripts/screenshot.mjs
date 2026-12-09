// 多宽度截图联调台：临时起一个 Vite 开发服务器，用系统里的 Edge（playwright-core）
// 把各视图在指定宽度下截图，并汇总控制台错误。仅开发用，不进构建产物。
//
// 用法：
//   node scripts/screenshot.mjs                        默认宽度 720/1024/1280/1920/2560，全部页面
//   node scripts/screenshot.mjs --widths 720,1280      只截部分宽度
//   node scripts/screenshot.mjs --pages home,thread    只截部分页面
//   node scripts/screenshot.mjs --out <目录>           指定输出目录（默认系统临时目录）
// 浏览器路径可用环境变量 UNITIEBA_BROWSER 覆盖。
import { mkdirSync } from 'node:fs'
import { tmpdir } from 'node:os'
import path from 'node:path'
import { chromium } from 'playwright-core'
import { createServer } from 'vite'

const DEFAULT_EDGE = 'C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe'
const HEIGHT = 820
const PORT = 5199

// 页面清单：地址栏参数与 src/dev/preview.ts 的预览参数一致
const PAGES = {
  home: '/',
  recommended: '/?view=home&channel=recommended',
  newtab: '/?view=newtab',
  bar: '/?view=bar&forum=1',
  thread: '/?view=thread&id=1',
  'thread-dark': '/?view=thread&id=1&theme=dark',
  search: '/?view=search&q=康康',
  profile: '/?view=profile',
  settings: '/?view=settings',
  'settings-lab': '/?view=settings&section=lab',
  'settings-diag': '/?view=settings&section=diagnostics',
  split: '/?split=1&side=2',
  ipc: '/?ipc=1'
}
const DEFAULT_WIDTHS = [720, 1024, 1280, 1920, 2560]

function parseArgs(argv) {
  const options = { widths: DEFAULT_WIDTHS, pages: Object.keys(PAGES), out: path.join(tmpdir(), 'unitieba-shots') }
  for (let i = 0; i < argv.length; i++) {
    const value = argv[i + 1]
    if (argv[i] === '--widths' && value) {
      options.widths = value.split(',').map(Number)
      i++
    } else if (argv[i] === '--pages' && value) {
      options.pages = value.split(',')
      i++
    } else if (argv[i] === '--out' && value) {
      options.out = value
      i++
    }
  }
  const unknown = options.pages.filter((name) => !(name in PAGES))
  const badWidths = options.widths.filter((width) => !Number.isInteger(width) || width < 320)
  if (unknown.length) throw new Error(`未知页面：${unknown.join(', ')}（可选：${Object.keys(PAGES).join(', ')}）`)
  if (badWidths.length) throw new Error(`宽度必须是 ≥320 的整数：${badWidths.join(', ')}`)
  return options
}

const { widths, pages, out } = parseArgs(process.argv.slice(2))
const executablePath = process.env.UNITIEBA_BROWSER || DEFAULT_EDGE
mkdirSync(out, { recursive: true })

const server = await createServer({ server: { port: PORT, strictPort: true }, logLevel: 'warn' })
await server.listen()
const base = server.resolvedUrls?.local?.[0] || `http://127.0.0.1:${PORT}/`

const problems = []
let browser
try {
  browser = await chromium.launch({ executablePath, headless: true })
  for (const name of pages) {
    for (const width of widths) {
      const context = await browser.newContext({
        viewport: { width, height: HEIGHT },
        deviceScaleFactor: 1
      })
      const page = await context.newPage()
      const errors = []
      const failedUrls = new Set()
      page.on('console', (msg) => {
        if (msg.type() !== 'error') return
        const text = msg.text()
        if (!text.startsWith('Failed to load resource')) {
          errors.push(`console.error: ${text}`)
          return
        }
        // 这类消息的 location 指向加载失败的那个资源
        const url = msg.location().url
        // 桌面客户端不需要 favicon；浏览器联调时浏览器会自动请求一次，不算页面错误
        if (url && new URL(url).pathname === '/favicon.ico') return
        // 带状态码的失败已由下面的 response 监听上报过，不重复记
        if (url && failedUrls.has(url)) return
        errors.push(`资源加载失败: ${url || text}`)
      })
      page.on('pageerror', (err) => errors.push(`pageerror: ${err.message}`))
      page.on('response', (res) => {
        if (res.status() < 400) return
        failedUrls.add(res.url())
        errors.push(`http ${res.status()}: ${res.url()}`)
      })
      await page.goto(new URL(PAGES[name], base).href, { waitUntil: 'networkidle' })
      await page.waitForTimeout(250)
      const file = path.join(out, `${name}-${width}.png`)
      await page.screenshot({ path: file })
      await context.close()
      problems.push(...errors.map((text) => `[${name} @${width}] ${text}`))
      console.log(`${name.padEnd(14)} ${String(width).padStart(4)}px  ${file}`)
    }
  }
} finally {
  await browser?.close()
  await server.close()
}

if (problems.length) {
  console.error(`\n发现 ${problems.length} 个页面错误：`)
  for (const problem of problems) console.error(`  ${problem}`)
  process.exitCode = 1
}
