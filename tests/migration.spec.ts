/// <reference types="node" />
import { readFileSync, readdirSync } from 'node:fs'
import { join, relative, resolve, sep } from 'node:path'
import { describe, expect, it } from 'vitest'

/**
 * JS → TS 迁移棘轮：src/ 下「既不是 .ts、也不是 <script setup lang="ts">」的源文件清单
 * 只减不增。新文件必须直接写成 TS；旧文件按迁移顺序（lib/ → stores/ → 组件 → 视图）逐个迁。
 * 白名单按当前实际清单硬编码——迁完一个就从白名单里删掉一行，让清单只朝 TS 收敛。
 */
// vitest 以仓库根目录为 cwd 运行（pnpm test）
const SRC_DIR = resolve(process.cwd(), 'src')

const ALLOWLIST = [
  'components/overlays/ContextMenuHost.vue',
  'components/overlays/HoverPreview.vue',
  'components/overlays/LoadingPill.vue',
  'components/overlays/ModalHost.vue',
  'components/overlays/NotificationsPopover.vue',
  'components/overlays/SplitPicker.vue',
  'components/overlays/TabsPopover.vue',
  'components/overlays/ToastHost.vue',
  'components/overlays/modals/AccountModal.vue',
  'components/overlays/modals/BarInfoModal.vue',
  'components/overlays/modals/CollectionsModal.vue',
  'components/overlays/modals/HotkeysModal.vue',
  'components/overlays/modals/LightboxModal.vue',
  'components/overlays/modals/LoginModal.vue',
  'components/overlays/modals/ShareModal.vue',
  'components/overlays/modals/SubReplyModal.vue',
  'components/post/ForumCard.vue',
  'components/post/MediaGrid.vue',
  'components/post/PostCard.vue',
  'components/shell/NavRail.vue',
  'components/shell/PaneHost.vue',
  'components/shell/SplitDivider.vue',
  'components/shell/TabItem.vue',
  'components/shell/TabStrip.vue',
  'components/shell/WorkStage.vue',
  'components/thread/FloorNav.vue',
  'components/thread/ReplyComposer.vue',
  'components/ui/Icon.vue',
  'components/ui/IconButton.vue',
  'components/ui/LevelBadge.vue',
  'components/ui/SegmentedControl.vue',
  'components/ui/ToggleSwitch.vue',
  'lib/assets.js',
  'lib/brand.js',
  'lib/data.js',
  'stores/content.js',
  'stores/settings.js',
  'stores/workspace.js',
  'views/BarView.vue',
  'views/ForumsView.vue',
  'views/HomeView.vue',
  'views/NewTabView.vue',
  'views/ProfileView.vue',
  'views/SearchView.vue',
  'views/ThreadView.vue',
  'views/index.js',
  'views/rails/ForumInfo.vue',
  'views/rails/ForumRules.vue',
  'views/rails/HotBoard.vue',
  'views/rails/HotTopics.vue',
  'views/rails/RecentForums.vue',
  'views/rails/SwitchForums.vue'
]

function collectFiles(dir: string, out: string[] = []): string[] {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const p = join(dir, entry.name)
    if (entry.isDirectory()) collectFiles(p, out)
    else out.push(p)
  }
  return out
}

/** `.vue` 文件里有没有 `lang="ts"`（单双引号、属性顺序都认）的 script 块 */
function vueUsesTs(file: string): boolean {
  return /<script\b[^>]*\blang=["']ts["'][^>]*>/.test(readFileSync(file, 'utf8'))
}

/** 当前实际「未迁移」清单（相对 src/ 的 posix 路径），已排除生成物 */
function actualNonTsFiles(): string[] {
  return collectFiles(SRC_DIR)
    .filter((f) => f.endsWith('.js') || f.endsWith('.vue'))
    .filter((f) => !f.endsWith('icons.generated.js'))
    .filter((f) => f.endsWith('.js') || !vueUsesTs(f))
    .map((f) => relative(SRC_DIR, f).split(sep).join('/'))
    .sort()
}

describe('JS → TS 迁移棘轮', () => {
  it('src/ 下未迁移为 TS 的源文件只减不增', () => {
    const actual = actualNonTsFiles()
    const added = actual.filter((f) => !ALLOWLIST.includes(f))
    expect(
      added,
      [
        '以下文件不在迁移白名单里（新出现的 JS / 非 lang="ts" 的 .vue）：',
        ...added.map((f) => `  - src/${f}`),
        '新文件请直接写成 .ts / <script setup lang="ts">；',
        '若是迁移中的存量文件，请按 lib/ → stores/ → 组件 → 视图 的顺序迁成 TS，',
        '并从 tests/migration.spec.ts 的 ALLOWLIST 中删除对应行。'
      ].join('\n')
    ).toEqual([])
    // 白名单与实际清单保持一致：迁完的文件必须从白名单删掉，剩余数量据此只减不增
    const stale = ALLOWLIST.filter((f) => !actual.includes(f))
    expect(
      stale,
      ['以下文件已迁移完成（或已删除），请从 ALLOWLIST 里删掉：', ...stale.map((f) => `  - ${f}`)].join('\n')
    ).toEqual([])
    expect(actual.length).toBe(ALLOWLIST.length)
  })
})
