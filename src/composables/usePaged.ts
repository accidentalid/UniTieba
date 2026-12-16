/* 无限滚动列表：按游标逐页拉取、按 key 去重，记录加载 / 失败 / 到底三种状态。
 *
 * 游标是任意形状（页码、pageTag 都行），由 source 的 head / fetch / next 描述，
 * 所以推荐流的页码翻页和关注流的 pageTag 翻页共用这一套。 */
import { ref, shallowRef, type Ref } from 'vue'
import { errorMessage } from '../lib/api'

export interface PagedSource<Page, Item, Cursor> {
  /** 回复页可能被删空，游标前进时允许手动跨过空页。 */
  manualOnEmpty?: boolean
  /** 首页的游标。 */
  head: () => Cursor
  /** 拉一页。 */
  fetch: (cursor: Cursor) => Promise<Page>
  /** 下一页的游标（拿到刚拉完的这一页和它的游标）；没有下一页时返回 null。 */
  next: (page: Page, cursor: Cursor) => Cursor | null
  items: (page: Page) => Item[]
  /** 去重用的键。 */
  key: (item: Item) => string | number
}

export function usePaged<Page, Item, Cursor>(source: PagedSource<Page, Item, Cursor>) {
  // 列表项是不可变的 DTO，用 shallowRef 免得整页数据被深度代理
  const items = shallowRef([]) as Ref<Item[]>
  const loading = ref(false)
  const error = ref('')
  const hasMore = ref(true)
  const paused = ref(false)
  /** 是否已经拿到过第一页（区分「还没加载」与「加载出来是空的」）。 */
  const loaded = ref(false)
  let cursor: Cursor | null = null
  let emptyCursor: Cursor | null = null

  function retryEmpty() {
    if (!paused.value || emptyCursor === null) return
    cursor = emptyCursor
    return loadMore()
  }
  // 每次 reload 自增；过期的响应（reload 之后才回来的旧请求）直接丢弃
  let run = 0

  async function loadMore(): Promise<void> {
    if (loading.value || !hasMore.value || cursor === null) return
    const myRun = run
    const pageCursor = cursor
    loading.value = true
    paused.value = false
    error.value = ''
    try {
      const page = await source.fetch(pageCursor)
      if (myRun !== run) return
      const seen = new Set(items.value.map(source.key))
      const before = items.value.length
      const fresh = source.items(page).filter((item) => {
        const key = source.key(item)
        if (seen.has(key)) return false
        seen.add(key)
        return true
      })
      items.value = [...items.value, ...fresh]
      const next = source.next(page, pageCursor)
      if (source.manualOnEmpty && fresh.length === 0) {
        emptyCursor = pageCursor
        cursor = Object.is(pageCursor, next) ? null : next
        paused.value = cursor !== null
      } else {
        cursor = fresh.length === 0 && before > 0 ? null : next
      }
      hasMore.value = cursor !== null
    } catch (err) {
      if (myRun === run) error.value = errorMessage(err)
    } finally {
      if (myRun === run) {
        loading.value = false
        loaded.value = true
      }
    }
  }

  async function reload(): Promise<void> {
    run += 1
    items.value = []
    paused.value = false
    hasMore.value = true
    loaded.value = false
    error.value = ''
    cursor = source.head()
    // 旧请求可能还在路上，loading 是它置的，这里要放下来才能发新请求
    loading.value = false
    await loadMore()
  }

  return { items, paused, retryEmpty, loading, error, hasMore, loaded, loadMore, reload }
}
