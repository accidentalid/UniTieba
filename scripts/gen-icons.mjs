// Generates src/lib/icons.generated.js from the official Microsoft Fluent UI System Icons
// package (@iconify-json/fluent). No hand-drawn paths: every icon is copied verbatim.
//
//   node scripts/gen-icons.mjs            -> write src/lib/icons.generated.js
//   scripts/gen-icons.mjs --sheet <file>  -> also write an HTML preview sheet of every alias
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs'
import { dirname, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const here = dirname(fileURLToPath(import.meta.url))
const appRoot = resolve(here, '..')
const set = JSON.parse(readFileSync(resolve(appRoot, 'node_modules/@iconify-json/fluent/icons.json'), 'utf8'))

// semantic alias -> official Fluent icon name
export const ICON_NAMES = {
  // navigation rail (24px, regular + filled)
  navHome: 'home-24-regular',
  navHomeActive: 'home-24-filled',
  navForums: 'apps-24-regular',
  navForumsActive: 'apps-24-filled',
  navProfile: 'person-24-regular',
  navProfileActive: 'person-24-filled',
  navSettings: 'settings-24-regular',
  navSettingsActive: 'settings-24-filled',

  // window & tab chrome
  back: 'arrow-left-20-regular',
  forward: 'arrow-right-20-regular',
  refresh: 'arrow-clockwise-20-regular',
  close: 'dismiss-20-regular',
  closeSm: 'dismiss-16-regular',
  plus: 'add-20-regular',
  split: 'split-vertical-20-regular',
  splitFilled: 'split-vertical-20-filled',
  swap: 'arrow-swap-20-regular',
  autofit: 'arrow-autofit-width-20-regular',
  sideOpen: 'panel-right-20-regular',
  sideClose: 'panel-right-contract-20-regular',
  panelLeft: 'panel-left-20-regular',
  navExpand: 'panel-left-expand-20-regular',
  navContract: 'panel-left-contract-20-regular',
  lock: 'lock-closed-20-regular',
  key: 'key-20-regular',
  qrCode: 'qr-code-20-regular',
  popOut: 'open-20-regular',
  newWindow: 'window-new-20-regular',
  tabsOverview: 'tab-desktop-multiple-20-regular',
  newTab: 'tab-add-20-regular',
  dismissCircle: 'dismiss-circle-20-regular',
  addCircle: 'add-circle-20-regular',
  arrowUp: 'arrow-up-20-regular',
  move: 'arrow-move-20-regular',
  sun: 'weather-sunny-20-regular',
  moon: 'weather-moon-20-regular',
  winMin: 'subtract-16-regular',
  winMax: 'maximize-16-regular',
  winRestore: 'arrow-minimize-16-regular',
  winClose: 'dismiss-16-regular',
  more: 'more-horizontal-20-regular',
  moreVertical: 'more-vertical-20-regular',
  pin: 'pin-20-regular',
  pinFilled: 'pin-20-filled',

  // content
  search: 'search-20-regular',
  home: 'home-20-regular',
  grid: 'grid-20-regular',
  list: 'text-bullet-list-20-regular',
  cards: 'rectangle-landscape-20-regular',
  dividerLines: 'line-horizontal-3-20-regular',
  brandChat: 'chat-sparkle-20-filled',
  share: 'share-20-regular',
  comment: 'comment-20-regular',
  thumb: 'thumb-like-20-regular',
  thumbFilled: 'thumb-like-20-filled',
  bookmark: 'bookmark-20-regular',
  bookmarkFilled: 'bookmark-20-filled',
  copy: 'copy-20-regular',
  check: 'checkmark-16-regular',
  checkCircle: 'checkmark-circle-20-regular',
  checkDouble: 'checkmark-starburst-20-regular',
  image: 'image-20-regular',
  imageMultiple: 'image-multiple-20-regular',
  imageOff: 'image-off-20-regular',
  imageAdd: 'image-add-20-regular',
  book: 'book-open-20-regular',
  bookFilled: 'book-open-20-filled',
  sort: 'arrow-sort-20-regular',
  sortDown: 'arrow-sort-down-lines-20-regular',
  sortUp: 'arrow-sort-up-lines-20-regular',
  reverse: 'arrow-sort-up-20-regular',
  favorite: 'star-20-regular',
  favoriteFilled: 'star-20-filled',
  flag: 'flag-20-regular',
  quote: 'text-quote-20-regular',
  reply: 'arrow-reply-20-regular',
  eyeOff: 'eye-off-20-regular',
  prohibited: 'prohibited-20-regular',
  signIn: 'calendar-checkmark-20-regular',
  subposts: 'comment-multiple-link-16-regular',
  user: 'person-20-regular',
  userFilled: 'person-20-filled',
  userId: 'contact-card-20-regular',
  archive: 'archive-20-regular',
  history: 'history-20-regular',
  clock: 'clock-20-regular',
  location: 'location-16-regular',
  flame: 'fire-20-filled',
  eye: 'eye-20-regular',
  link: 'link-20-regular',
  download: 'arrow-download-20-regular',
  zoomIn: 'zoom-in-20-regular',
  zoomOut: 'zoom-out-20-regular',
  filter: 'filter-20-regular',
  edit: 'edit-20-regular',
  people: 'people-20-regular',
  spark: 'sparkle-20-regular',

  // settings & misc
  settings: 'settings-20-regular',
  info: 'info-20-regular',
  send: 'send-20-regular',
  smile: 'emoji-20-regular',
  bellOff: 'alert-off-20-regular',
  bell: 'alert-20-regular',
  incognito: 'incognito-20-regular',
  incognitoFilled: 'incognito-20-filled',
  checkOn: 'checkbox-checked-20-regular',
  checkOff: 'checkbox-unchecked-20-regular',
  delete: 'delete-20-regular',
  reset: 'arrow-reset-20-regular',
  enter: 'arrow-enter-20-regular',
  exit: 'arrow-exit-20-regular',
  fullscreen: 'full-screen-maximize-20-regular',
  rotateLeft: 'arrow-rotate-counterclockwise-20-regular',
  rotateRight: 'arrow-rotate-clockwise-20-regular',
  shieldCheck: 'shield-checkmark-20-regular',
  layoutTwo: 'layout-column-two-20-regular',
  sortAsc: 'arrow-sort-down-20-regular',
  palette: 'color-20-regular',
  shieldOff: 'shield-prohibited-20-regular',
  keyboard: 'keyboard-20-regular',
  sliders: 'options-20-regular',
  textSize: 'text-font-size-20-regular',
  messageThread: 'comment-multiple-20-regular',
  alertTriangle: 'warning-20-regular',
  hardDrive: 'storage-20-regular',
  chevronDown: 'chevron-down-20-regular',
  chevronRight: 'chevron-right-20-regular',
  chevronLeft: 'chevron-left-20-regular',
  chevronUp: 'chevron-up-20-regular',
  inboxEmpty: 'mail-inbox-48-regular',
  collections: 'bookmark-multiple-20-regular',
  beaker: 'beaker-20-regular',
  bug: 'bug-20-regular',
  folderOpen: 'folder-open-20-regular',
  documentText: 'document-text-20-regular',
  export: 'arrow-export-20-regular'
}

function iconOf(name) {
  const direct = set.icons[name]
  if (direct) return direct
  const alias = set.aliases && set.aliases[name]
  if (alias) return set.icons[alias.parent] && Object.assign({}, set.icons[alias.parent], alias)
  throw new Error(`Fluent icon not found: ${name}`)
}

const missing = []
const out = {}
for (const [alias, name] of Object.entries(ICON_NAMES)) {
  try {
    const icon = iconOf(name)
    out[alias] = { name, body: icon.body, w: icon.width || set.width || 20, h: icon.height || set.height || 20 }
  } catch (err) {
    missing.push(err.message)
  }
}
if (missing.length) {
  console.error(missing.join('\n'))
  process.exit(1)
}

const pkgVersion = JSON.parse(
  readFileSync(resolve(appRoot, 'node_modules/@iconify-json/fluent/package.json'), 'utf8')
).version

const header = `/* AUTO-GENERATED by scripts/gen-icons.mjs — do not edit.
   Source: @iconify-json/fluent ${pkgVersion} (Microsoft Fluent UI System Icons, MIT). */\n`
const body =
  header +
  'export const FLUENT_ICONS = ' +
  JSON.stringify(out, null, 2) +
  ';\n\nexport const FLUENT_ICON_NAMES = ' +
  JSON.stringify(ICON_NAMES, null, 2) +
  ';\n'
mkdirSync(resolve(appRoot, 'src/lib'), { recursive: true })
writeFileSync(resolve(appRoot, 'src/lib/icons.generated.js'), body)
console.log(`wrote ${Object.keys(out).length} icons to src/lib/icons.generated.js`)

const sheetFlag = process.argv.indexOf('--sheet')
if (sheetFlag !== -1) {
  const file = process.argv[sheetFlag + 1]
  const cells = Object.entries(out)
    .map(([alias, ic]) => {
      const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${ic.w} ${ic.h}" width="22" height="22">${ic.body}</svg>`
      return `<figure><div class="s">${svg}${svg}${svg}</div><figcaption>${alias}<br><small>${ic.name}</small></figcaption></figure>`
    })
    .join('')
  const extraNames = (process.env.SHEET_EXTRA || '').split(',').filter(Boolean)
  const extra = extraNames
    .map((name) => {
      let icon
      try {
        icon = iconOf(name)
      } catch {
        return `<figure><div class="s">✕</div><figcaption><small>${name}</small></figcaption></figure>`
      }
      const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${icon.width || 20} ${icon.height || 20}" width="22" height="22">${icon.body}</svg>`
      return `<figure><div class="s">${svg}${svg}${svg}</div><figcaption>${name}<br><small>candidate</small></figcaption></figure>`
    })
    .join('')
  writeFileSync(
    file,
    `<!doctype html><meta charset="utf-8"><style>body{font:12px/1.4 "Segoe UI","Microsoft YaHei UI",sans-serif;color:#444;background:#fff;margin:16px;width:1500px}
    main{display:grid;grid-template-columns:repeat(14,1fr);gap:10px}figure{margin:0;border:1px solid #eee;border-radius:8px;padding:8px;text-align:center}
    .s{display:flex;justify-content:center;gap:8px;align-items:center;height:26px}figcaption{margin-top:4px;word-break:break-all}small{color:#999;font-size:10px}</style><main>${cells}${extra}</main>`
  )
  console.log(`wrote preview sheet to ${file}`)
}
