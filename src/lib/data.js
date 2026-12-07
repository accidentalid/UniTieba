/* ==========================================================================
   Mock dataset — forums, threads, hot boards, messages (ported from v1 + extended
   so every forum page has a believable thread list)
   ========================================================================== */
import { makeAvatar, ARTWORK } from './assets.js'

export const CURRENT_USER = {
  name: '扎布多德楽',
  id: 'kyotakii',
  avatar: makeAvatar('扎', '#0ea5e9', '#6366f1'),
  age: '11.7年',
  posts: 599,
  likes: 476,
  gender: '♂',
  ip: '湖南',
  bio: '理性吃瓜，佛系水贴，常驻电竞与数码区。'
}

export const ACCENT_PRESETS = [
  { id: 'tieba', name: '贴吧蓝', rgb: '70, 108, 236', darkRgb: '126, 156, 250', hex: '#466cec' },
  { id: 'oolong', name: '乌龙青', rgb: '13, 148, 136', darkRgb: '80, 210, 196', hex: '#0d9488' },
  { id: 'amber', name: '琥珀', rgb: '190, 108, 10', darkRgb: '240, 164, 62', hex: '#be6c0a' },
  { id: 'violet', name: '鸢尾紫', rgb: '122, 70, 220', darkRgb: '182, 142, 248', hex: '#7a46dc' },
  { id: 'rose', name: '绯红', rgb: '216, 56, 84', darkRgb: '248, 122, 144', hex: '#d83854' },
  { id: 'ink', name: '墨岩', rgb: '55, 58, 66', darkRgb: '214, 216, 224', hex: '#373a42' }
]

export const FORUMS = [
  {
    id: 'csgo',
    name: 'csgo',
    displayName: 'csgo吧',
    level: 13,
    title: '深红之网',
    xp: 14841,
    xpMax: 18000,
    signed: true,
    members: '482万',
    postTotal: '1.9亿',
    accentRgb: '217, 119, 6',
    avatar: makeAvatar('CS', '#f59e0b', '#b45309', 'square'),
    slogan: '全球最大的 CS:GO / CS2 中文交流社区，赛事、饰品、DEMO 与开黑。',
    rules: [
      '禁止发布饰品诈骗、虚假代充与诱导站外交易信息。',
      '赛事讨论请保持理性，禁止人身攻击与无端引战。',
      '求鉴定磨损/模板请附带检视链接或清晰截图。'
    ],
    pinned: [
      { threadId: 't-csgo-pin1', title: 'CSGO吧 官方水楼（日常签到、找队友、闲聊专用）' },
      { threadId: 't-csgo-pin2', title: 'CSGO吧 导航贴（吧规 / 申诉 / 饰品防骗指南）' }
    ]
  },
  {
    id: 'vct',
    name: 'vct赛事',
    displayName: 'vct赛事吧',
    level: 11,
    title: '赋能战魂',
    xp: 6420,
    xpMax: 9000,
    signed: false,
    members: '118万',
    postTotal: '3620万',
    accentRgb: '225, 29, 72',
    avatar: makeAvatar('VCT', '#f43f5e', '#9f1239', 'square'),
    slogan: '无畏契约 VCT CN 与国际联赛讨论聚集地，赛后复盘与整活。',
    rules: ['赛后评分与复盘允许合理锐评，禁止开盒及造谣选手隐私。', '搬运外网赛果或采访请注明出处。'],
    pinned: [{ threadId: 't-vct-schedule', title: '【赛事讨论】大师赛每日赛程与直播讨论集中帖' }]
  },
  {
    id: 'steam',
    name: 'steam',
    displayName: 'steam吧',
    level: 13,
    title: '信使饲主',
    xp: 13200,
    xpMax: 18000,
    signed: true,
    members: '635万',
    postTotal: '2.4亿',
    accentRgb: '29, 78, 216',
    avatar: makeAvatar('ST', '#2563eb', '#1e3a8a', 'square'),
    slogan: 'Steam 游戏打折情报、喜加一、硬件配置与单机评测分享。',
    rules: ['禁止倒卖黑卡/共享离线号广告。', '史低情报帖建议附带价格区间与好评率。'],
    pinned: [{ threadId: 't-steam-sale', title: '2026 冬季特卖史低推荐汇总与避坑指南' }]
  },
  {
    id: 'kangya',
    name: '抗压背锅',
    displayName: '抗压背锅吧',
    level: 12,
    title: '峡谷老油条',
    xp: 9850,
    xpMax: 12000,
    signed: false,
    members: '389万',
    postTotal: '4.1亿',
    accentRgb: '99, 102, 241',
    avatar: makeAvatar('抗', '#6366f1', '#4338ca', 'square'),
    slogan: 'LOL 电竞赛事吃瓜、大乱斗整活与老哥日常吹水。',
    rules: ['理性观赛，禁止无底线人身攻击。', '搬运二创视频请标明原作者。'],
    pinned: []
  },
  {
    id: 'cyberpunk',
    name: '赛博朋克2077',
    displayName: '赛博朋克2077吧',
    level: 13,
    title: '规划总局',
    xp: 15610,
    xpMax: 18000,
    signed: true,
    members: '92万',
    postTotal: '1890万',
    accentRgb: '202, 138, 4',
    avatar: makeAvatar('2077', '#eab308', '#ca8a04', 'square'),
    slogan: '夜之城传奇雇佣兵集结地：Mod 分享、义体配装与拍照摄影。',
    rules: ['剧透请标注主线/往日之影进度。'],
    pinned: []
  },
  {
    id: 'qiandai',
    name: '千黛official',
    displayName: '千黛official吧',
    level: 9,
    title: '切片狂魔',
    xp: 2180,
    xpMax: 3000,
    signed: false,
    members: '26万',
    postTotal: '412万',
    accentRgb: '147, 51, 234',
    avatar: makeAvatar('千黛', '#a855f7', '#7e22ce', 'square'),
    slogan: '直播切片、整活弹幕与每日快乐源泉。',
    rules: ['文明玩梗，拒绝恶意节奏。'],
    pinned: []
  },
  {
    id: 'whut',
    name: '武汉理工大学',
    displayName: '武汉理工大学吧',
    level: 13,
    title: '追求卓越',
    xp: 12400,
    xpMax: 18000,
    signed: true,
    members: '54万',
    postTotal: '1280万',
    accentRgb: '2, 132, 199',
    avatar: makeAvatar('理工', '#0284c7', '#0369a1', 'square'),
    slogan: '厚德博学，追求卓越。校园生活、选课攻略与考研交流。',
    rules: ['校园二手交易注意当面验货。'],
    pinned: []
  },
  {
    id: 'whu',
    name: '武汉大学',
    displayName: '武汉大学吧',
    level: 13,
    title: '凌波听涛',
    xp: 14110,
    xpMax: 18000,
    signed: true,
    members: '68万',
    postTotal: '1540万',
    accentRgb: '5, 150, 105',
    avatar: makeAvatar('武大', '#10b981', '#047857', 'square'),
    slogan: '珞珈山下，凌波听涛。樱花季资讯与校园日常。',
    rules: ['友好交流，尊重校友。'],
    pinned: []
  },
  {
    id: 'hust',
    name: '华中科技大学',
    displayName: '华中科技大学吧',
    level: 13,
    title: '图书馆',
    xp: 13900,
    xpMax: 18000,
    signed: false,
    members: '61万',
    postTotal: '1320万',
    accentRgb: '14, 116, 144',
    avatar: makeAvatar('华科', '#06b6d4', '#0e7490', 'square'),
    slogan: '明德厚学，求是创新。喻家山下的工科与生活社区。',
    rules: ['禁止商业推广刷屏。'],
    pinned: []
  },
  {
    id: 'phone',
    name: '手机',
    displayName: '手机吧',
    level: 13,
    title: '无处不在',
    xp: 15200,
    xpMax: 18000,
    signed: true,
    members: '215万',
    postTotal: '6420万',
    accentRgb: '234, 88, 12',
    avatar: makeAvatar('机', '#f97316', '#c2410c', 'square'),
    slogan: '数码购机建议、芯片实测、续航对比与系统体验交流。',
    rules: ['理性讨论各品牌优缺点，拒绝水军互相扣帽。'],
    pinned: []
  },
  {
    id: 'linuxgame',
    name: 'linux游戏',
    displayName: 'linux游戏吧',
    level: 10,
    title: '企鹅玩家',
    xp: 4520,
    xpMax: 6000,
    signed: false,
    members: '18万',
    postTotal: '260万',
    accentRgb: '15, 118, 110',
    avatar: makeAvatar('LX', '#14b8a6', '#0f766e', 'square'),
    slogan: 'Proton / Wine / SteamOS / Wayland 桌面游戏折腾与实测。',
    rules: ['提问请尽量附上发行版、显卡型号与 Proton 版本。'],
    pinned: []
  },
  {
    id: 'apex',
    name: 'apex英雄',
    displayName: 'apex英雄吧',
    level: 13,
    title: '克雷贝尔',
    xp: 13680,
    xpMax: 18000,
    signed: true,
    members: '142万',
    postTotal: '4230万',
    accentRgb: '220, 38, 38',
    avatar: makeAvatar('AP', '#ef4444', '#b91c1c', 'square'),
    slogan: '捍卫者集结，枪法教学、身法演示与排位车队。',
    rules: ['严禁任何外挂/宏宣传，一经发现永久封禁。'],
    pinned: []
  },
  {
    id: 'gwy',
    name: '公务员',
    displayName: '公务员吧',
    level: 8,
    title: '行测达人',
    xp: 1620,
    xpMax: 2000,
    signed: true,
    members: '245万',
    postTotal: '5100万',
    accentRgb: '37, 99, 235',
    avatar: makeAvatar('公', '#3b82f6', '#1d4ed8', 'square'),
    slogan: '国考省考备考经验、岗位分析与上岸历程分享。',
    rules: ['禁止卖课广告与焦虑营销。'],
    pinned: []
  },
  {
    id: 'sports',
    name: '体育',
    displayName: '体育吧',
    level: 7,
    title: '运动健将',
    xp: 1120,
    xpMax: 1500,
    signed: false,
    members: '175万',
    postTotal: '3200万',
    accentRgb: '22, 163, 74',
    avatar: makeAvatar('体', '#22c55e', '#15803d', 'square'),
    slogan: '攀岩、跑步、篮球、羽毛球与各种神奇运动名场面。',
    rules: ['分享精彩瞬间，鼓励科学健身。'],
    pinned: []
  },
  {
    id: 'ruozhi',
    name: '弱智',
    displayName: '弱智吧',
    level: 13,
    title: '颠覆医院',
    xp: 16200,
    xpMax: 18000,
    signed: true,
    members: '198万',
    postTotal: '2860万',
    accentRgb: '124, 58, 237',
    avatar: makeAvatar('弱', '#8b5cf6', '#6d28d9', 'square'),
    slogan: '中文互联网哲学高地与顶级文字脑筋急转弯。',
    rules: ['原创新鲜段子优先，少搬运远古冷笑话。'],
    pinned: []
  },
  {
    id: 'mihoyo',
    name: 'mihoyo',
    displayName: 'mihoyo吧',
    level: 13,
    title: '路人看戏',
    xp: 13100,
    xpMax: 18000,
    signed: true,
    members: '156万',
    postTotal: '4900万',
    accentRgb: '59, 130, 246',
    avatar: makeAvatar('米', '#38bdf8', '#2563eb', 'square'),
    slogan: '崩坏、原神、星铁与绝区零综合讨论区。',
    rules: ['理性讨论剧情与玩法。'],
    pinned: []
  }
]

/* ---------- 用户与帖子构造器 ---------- */
const U = {}
function user(key, name, id, c1, c2, level) {
  U[key] = {
    name,
    id,
    // eslint-disable-next-line no-control-regex -- 刻意的 ASCII 范围判断
    avatar: makeAvatar(/^[\x00-\x7F]+$/.test(name) ? name.slice(0, 2) : name.slice(0, 1), c1, c2),
    level
  }
  return U[key]
}
const S = (id, u, text, time, replyTo) => ({
  id,
  author: u.name,
  avatar: u.avatar,
  level: u.level,
  replyToId: replyTo ? replyTo.id : undefined,
  replyToAuthor: replyTo ? replyTo.author : undefined,
  text,
  time
})

function F(n, u, isOp, time, ip, likes, text, images, subposts) {
  return {
    floor: n,
    author: u.name,
    authorId: u.id,
    avatar: u.avatar,
    level: u.level,
    isOp,
    time,
    ip,
    likes,
    text,
    images,
    subposts
  }
}

function T(def) {
  const op = def.op
  const replies = def.replies || []
  const floors = [
    F(1, op, true, def.time, def.ip, def.likes ?? 0, def.text ?? def.excerpt, def.images || [], def.subposts || []),
    ...replies.map((r, i) => F(i + 2, r.u, false, r.time, r.ip, r.likes ?? 0, r.text, r.images || [], r.subposts || []))
  ]
  for (const f of floors) {
    f.isGood = Boolean(def.isGood)
    for (const s of f.subposts) s.isOp = s.author === op.name
  }
  return {
    id: def.id,
    forumId: def.forumId,
    feedChannel: def.feedChannel || [],
    isGood: Boolean(def.isGood),
    isPinned: Boolean(def.isPinned),
    title: def.title,
    excerpt: def.excerpt,
    author: op.name,
    authorId: op.id,
    authorAvatar: op.avatar,
    authorLevel: op.level,
    time: def.time,
    ip: def.ip,
    views: def.views,
    likes: def.likes ?? 0,
    replyCount: def.replyCount ?? floors.length,
    images: def.images || [],
    floors
  }
}

const nagasaki = user('nagasaki', 'NagasaKi', 'nagasaki_vct', '#f43f5e', '#fb923c', 8)
nagasaki.isOpFlag = true
const bronze = user('bronze', '青铜守门员', 'bronze_gate', '#a16207', '#78350f', 9)
const valo007 = user('valo007', '瓦学弟007', 'valo_007', '#2563eb', '#1d4ed8', 7)
const dataNerd = user('dataNerd', '电竞数据控', 'esports_data', '#0d9488', '#0f766e', 11)
const tactic = user('tactic', '战术板大师', 'tactic_master', '#7c3aed', '#4c1d95', 10)
const hlOnly = user('hlOnly', '只看集锦', 'hl_only', '#0891b2', '#0e7490', 6)
const nightowl = user('nightowl', 'VCT熬夜冠军', 'nightowl_cn', '#0ea5e9', '#2563eb', 12)
const fpsOld = user('fpsOld', '老牌FPS玩家', 'old_fps', '#475569', '#1e293b', 13)
const headshot = user('headshot', '路过的爆头哥', 'headshot_99', '#10b981', '#047857', 14)
const tiebaGame = user('tiebaGame', '贴吧游戏', 'tieba_game_off', '#ef4444', '#f97316', 15)
const marketWatcher = user('marketWatcher', '饰品大盘观察员', 'buff_watcher', '#d97706', '#92400e', 13)
const dust2 = user('dust2', 'A大白给专家', 'dust2_rushb', '#3b82f6', '#1d4ed8', 11)
const skinParty = user('skinParty', '原皮战神', 'skinless', '#22c55e', '#15803d', 10)
const bagHolder = user('bagHolder', '高点接盘侠', 'bag_holder_6900', '#f97316', '#c2410c', 8)
const coser = user('coser', '爱国中登001', 'zhongdeng_001', '#ef4444', '#991212', 9)
const climber = user('climber', '抱石初学者', 'boulder_new', '#14b8a6', '#0f766e', 5)
const pullup = user('pullup', '引体向上零个', 'pullup_zero', '#16a34a', '#166534', 6)
const fire = user('fire', '火魔斩427', 'huomozhan427', '#4f46e5', '#312e81', 11)
const aram = user('aram', '大乱斗常驻民', 'aram_king', '#7c3aed', '#4c1d95', 13)
const rrtyui = user('rrtyui', 'rrtyui', 'rrtyui_osu', '#059669', '#0f766e', 10)
const gt3d = user('gt3d', '贴吧用户_Gt3DySQ', 'gt3dysq', '#a855f7', '#ec4899', 7)
const yang = user('yang', '杨胖子呵呵呵', 'yang_he', '#f59e0b', '#d97706', 9)
const realOne = user('realOne', '万一当真了', 'real_one', '#0ea5e9', '#0284c7', 8)
const clipMan = user('clipMan', '切片狂人', 'clip_man', '#14b8a6', '#0f766e', 11)
const nightSnack = user('nightSnack', '夜宵选手', 'night_snack', '#6366f1', '#4338ca', 6)
const kazi = user('kazi', '卡子观察员', 'kazi_obs', '#ec4899', '#be185d', 10)
const melon = user('melon', '路过吃瓜', 'melon_pass', '#22c55e', '#15803d', 5)
const repeat = user('repeat', '复读机008', 'repeat_08', '#f97316', '#c2410c', 9)
const penguin = user('penguin', '837373', 'penguin_837', '#14b8a6', '#0d9488', 12)
penguin.isOpFlag = true
const wayland = user('wayland', 'Wayland受害者', 'wayland_victim', '#64748b', '#334155', 9)
const tauriFan = user('tauriFan', 'Tauri折腾党', 'rust_lover', '#ea580c', '#9a3412', 10)
const spring = user('spring', '春', 'spring_exam', '#38bdf8', '#0284c7', 9)
const admin = user('admin', 'CSGO吧务组', 'csgo_admin', '#f59e0b', '#b45309', 16)
const luka = user('luka', '卢卡077东契奇', 'luka077', '#2563eb', '#1d4ed8', 12)
const anon97 = user('anon97', '187******97', 'anon_187', '#64748b', '#1e293b', 7)

const rushB = user('rushB', 'RushB不回头', 'rushb_forever', '#ef4444', '#b91c1c', 12)
const crosshair = user('crosshair', '准星搬运工', 'crosshair_porter', '#22d3ee', '#0e7490', 8)
const statKid = user('statKid', '数据不会说谎', 'stats_kid', '#a3e635', '#4d7c0f', 9)
const leak = user('leak', '转会口风', 'roster_leak', '#f43f5e', '#be123c', 7)
const skeptic = user('skeptic', '理性吃瓜员', 'melon_skeptic', '#facc15', '#a16207', 11)
const saleHunter = user('saleHunter', '史低猎手', 'sale_hunter', '#34d399', '#047857', 13)
saleHunter.isOpFlag = true
const wallet = user('wallet', '钱包已阵亡', 'wallet_dead', '#fb7185', '#be123c', 6)
const deckFan = user('deckFan', '掌机党的胜利', 'deck_winner', '#38bdf8', '#0369a1', 10)
const aramQQ = user('aramQQ', '胜率队克星', 'aram_qq', '#c084fc', '#7e22ce', 9)
const acVictim = user('acVictim', '内核反作弊受害者', 'ac_victim', '#94a3b8', '#334155', 8)
const chipGeek = user('chipGeek', '跑分小王子', 'chip_geek', '#fbbf24', '#b45309', 10)
const photoDog = user('photoDog', '夜之城摄影师', 'nc_photographer', '#e879f9', '#a21caf', 11)
const padPlayer = user('padPlayer', '手柄玩家本人', 'pad_player', '#f87171', '#b91c1c', 7)
const philosopher = user('philosopher', '哲学带师', 'ruozhi_master', '#8b5cf6', '#5b21b6', 15)
const eventUser = user('eventUser', '赛事速报员', 'match_flash', '#f97316', '#ea580c', 12)

export const THREADS = [
  T({
    id: 't-edg',
    forumId: 'vct',
    feedChannel: ['following', 'recommended'],
    isGood: true,
    title: 'EDG分六根从夯到拉排名（谁在裸游）',
    excerpt:
      '结合近三场 BO3 的真实 ACS、首杀率与关键局决策，把六位成员和教练组重新排个梯度，一楼自占楼下细说，理性讨论别急眼[滑稽]',
    op: nagasaki,
    time: '13小时前',
    ip: '山东',
    views: '4.2万',
    likes: 126,
    replyCount: 84,
    images: [ARTWORK.tierList],
    text: '结合近三场 BO3 的真实 ACS、首杀率与关键局决策，自己做了张本赛段梯度图。不看名气只看最近表现，看看谁是真的在兜底，谁在悄悄裸游[滑稽]',
    subposts: [
      S('sp-101', bronze, '康康给到夯没毛病，但这把球球也能再高半档吧？', '12小时前'),
      S('sp-102', nagasaki, '球球已经放「顶级」了，残局处理确实稳，但图二防守端有两个关键转点慢了半拍。', '12小时前', {
        id: 'sp-101',
        author: bronze.name
      }),
      S('sp-103', valo007, '笑死，教练组怎么也给塞进「拉完了」里面了[笑眼]', '11小时前'),
      S('sp-104', bronze, '这么说也是，图二森寒冬港那波 B 点回防太拖沓了，语音肯定没统一。', '11小时前', {
        id: 'sp-102',
        author: nagasaki.name
      }),
      S(
        'sp-105',
        nagasaki,
        '对！就是那回合直接把经济打崩了，后面连丢四分，点我这条可以看到咱俩整条对话叙事线。',
        '10小时前',
        { id: 'sp-104', author: bronze.name }
      )
    ],
    replies: [
      {
        u: nagasaki,
        time: '13小时前',
        ip: '山东',
        likes: 8,
        text: '一楼自占，楼下逐个结合数据细说。先说好只聊赛场表现不带节奏。'
      },
      {
        u: nagasaki,
        time: '13小时前',
        ip: '山东',
        likes: 54,
        text: '1. 炖大哥（Stew）\nstew在四区兄弟全部跑路之后在队里当起了大哥位，目前战绩 41/32/9 正九的数据，自身实力完全足够。目前只是队里配合磨合有点多，算不上完全裸游，但决胜局隐身那几回合太伤士气，先暂定拉完了档位观察两场。',
        subposts: [
          S('sp-301', dataNerd, '其实他的 FK/FD 是正的，只是残局 1v2 胜率这周掉了不少。', '11小时前'),
          S('sp-302', tactic, '主要默认控图给的道具太少，让他干拉很难不掉点。', '10小时前', {
            id: 'sp-301',
            author: dataNerd.name
          }),
          S('sp-303', hlOnly, '楼上两位说得在理，BP 阶段就不该放对面强图。', '9小时前')
        ]
      },
      {
        u: nightowl,
        time: '10小时前',
        ip: '上海',
        likes: 41,
        text: '最离谱的其实是教练组的暂停时机，连丢 5 分了手里攥着两个暂停舍不得叫，非要等赛点再叫出来喝口水[怒]',
        subposts: [
          S('sp-401', fpsOld, '经典暂停留着下把用[滑稽]', '9小时前'),
          S('sp-402', nightowl, '真给我看红温了，那波 Eco 翻盘之后直接不叫暂停稳军心。', '8小时前', {
            id: 'sp-401',
            author: fpsOld.name
          })
        ]
      },
      {
        u: nagasaki,
        time: '8小时前',
        ip: '山东',
        likes: 69,
        text: '2. 康康与球球\n这两位没什么好争议的，尤其图三加时赛那一波双人交叉火力，硬生生把局势拽回来了。如果辅助位的信息沟通能跟上，今年国际赛依然很有希望。'
      },
      {
        u: headshot,
        time: '5小时前',
        ip: '广东',
        likes: 19,
        text: '桌面客户端用居中排版+右侧分段目录看这种长复盘帖舒服多了，之前老版本全挤在左边看着好累[笑眼]'
      }
    ]
  }),

  T({
    id: 't-csgo-butterfly',
    forumId: 'csgo',
    feedChannel: ['following', 'recommended'],
    isGood: true,
    title: '蝴蝶刀正式下6000，导购都撤了，这市场还有得救吗？17日晚8点救市峰会',
    excerpt:
      '马上 600 点保卫战……好好的市场，咋被更新搅成这样了？[怒] 12月17日20点，邀请饰品分析师聊聊这一轮到底发生了什么，普通玩家该怎么拿捏手里的自用饰品。',
    op: tiebaGame,
    time: '2小时前',
    ip: '北京',
    views: '6.8万',
    likes: 238,
    replyCount: 312,
    images: [ARTWORK.csMarket],
    text: '马上 600 点保卫战...\n\n好好的市场，咋被游戏更新搞成这样了？[怒][怒]\n12月17日20点，我们请到了资深饰品玩家、市场周期观察者来到讨论帖，从宏观环境到盘面情绪，聊聊这一轮到底发生了什么，普通自用党该怎么处理手里的饰品[笑眼]\n\n————————\n现场只聊逻辑、周期和心态，各抒己见。\n至于怎么操作，还得各位自己拿主意，绝不给上车建议！',
    subposts: [
      S('sp-c1', skinParty, '我是自用原皮党，大盘跌到 0 跟我有什么关系[滑稽]', '1小时前'),
      S('sp-c2', bagHolder, '求求你别说了，上周刚 6900 买的蝴蝶刀，现在已经不敢打开 Buff 了[委屈]', '55分钟前', {
        id: 'sp-c1',
        author: skinParty.name
      }),
      S('sp-c3', skinParty, '不卖就不亏，只要一直自用，它就永远值 6900！', '48分钟前', {
        id: 'sp-c2',
        author: bagHolder.name
      })
    ],
    replies: [
      {
        u: marketWatcher,
        time: '1小时前',
        ip: '浙江',
        likes: 94,
        text: '核心就两点：\n1. 新武器箱传闻加上年底现金回流需求，倒爷集中出货；\n2. 租借市场压低了中高端刀的真实购买意愿。\n自用党真不用焦虑，早买早享受，等企稳再补手套就行。'
      },
      {
        u: dust2,
        time: '42分钟前',
        ip: '江苏',
        likes: 47,
        text: '再跌一千我就圆梦蝴蝶多普勒了，请倒爷加大抛售力度[阴险]'
      }
    ]
  }),

  T({
    id: 't-coser',
    forumId: 'sports',
    feedChannel: ['recommended'],
    title: '这个coser很牛逼，穿着全套礼服直上 V6 抱石线路',
    excerpt:
      '昨天去岩馆偶遇一位硬核大佬，原以为只是拍完照就下来，结果人家核心稳得离谱，动态飞跃一把过完赛线，旁边光膀子大哥都看傻了。',
    op: coser,
    time: '13小时前',
    ip: '北京',
    views: '3.1万',
    likes: 184,
    replyCount: 168,
    images: [ARTWORK.climbCos],
    text: '昨天去岩馆偶遇一位硬核大佬，原以为只是摆拍打卡，结果脚法极其干净，指力直接拉满，动态起步丝滑登顶！',
    subposts: [S('sp-s1', climber, '这鞋居然还是标准攀岩鞋，是真练家子！', '10小时前')],
    replies: [
      { u: pullup, time: '9小时前', ip: '四川', likes: 52, text: '我穿速干衣爬 V2 都喘得像风箱，大佬穿礼服爬 V6[委屈]' }
    ]
  }),

  T({
    id: 't-lol-mandate',
    forumId: 'kangya',
    feedChannel: ['recommended', 'following'],
    title: '帝国指令是不是最大的云玩家鉴定器？',
    excerpt:
      '改版老长时间了，峡谷一堆辅助寒冰女枪还在闭眼出，海斗也是，点他提醒换一个还不乐意，问就是不知道，鼠标悬停装备上看描述是不会的。',
    op: fire,
    time: '4分钟前',
    ip: '湖北',
    views: '1.2万',
    likes: 65,
    replyCount: 41,
    images: [ARTWORK.lolMeme],
    text: '改版老长时间了，大乱斗和匹配一堆辅助寒冰女枪还在无脑第一件出帝国指令，提醒一句还要反过来问号你，看一眼装备说明很难吗[喷]',
    replies: [
      {
        u: aram,
        time: '2分钟前',
        ip: '安徽',
        likes: 23,
        text: '主要推荐出装页有时候还在推，很多人根本不看补丁日志，肌肉记忆闭眼点[滑稽]'
      }
    ]
  }),

  T({
    id: 't-spirit',
    forumId: 'csgo',
    feedChannel: ['recommended'],
    title: '绿龙比赛前官方都不敢说自己今天是周年庆',
    excerpt:
      '哈哈哈哈，要是输了是不是今天直接装死不发了？赢了之后两分钟光速放出周年庆海报，官方也是懂半场开香槟玄学的。',
    op: rrtyui,
    time: '今天 00:32',
    ip: '辽宁',
    views: '2.4万',
    likes: 97,
    replyCount: 53,
    images: [ARTWORK.spiritBanner],
    text: '哈哈哈哈，要是输了是不是直接就不发周年庆贺图了？官博美工估计做了一赢一输两版方案[滑稽]'
  }),

  T({
    id: 't-qiandai-live',
    forumId: 'qiandai',
    feedChannel: ['following'],
    title: '耀[笑眼]直播：我破绷了呀这谁这么能串呀，笑死我了',
    excerpt: '昨晚连麦那条 500 电池 SC 直接把直播间节奏整飞了，十楼全是哈哈哈，大家快来品品这段名场面。',
    op: gt3d,
    time: '17小时前',
    ip: '甘肃',
    views: '1.9万',
    likes: 45,
    replyCount: 10,
    images: [ARTWORK.liveScreen],
    text: '我破绷了呀这谁这么能串呀，笑死我了，全程高能！',
    replies: [
      { u: yang, time: '17小时前', ip: '河南', likes: 12, text: '哈哈哈哈哈哈哈哈哈哈' },
      {
        u: realOne,
        time: '16小时前',
        ip: '福建',
        likes: 18,
        text: '哈哈哈哈哈哈哈哈哈哈 万一当真了 把她看愣住那三秒简直是艺术'
      },
      {
        u: clipMan,
        time: '16小时前',
        ip: '上海',
        likes: 22,
        text: '哈哈哈哈哈哈哈哈哈哈，我已经录屏剪好切片了，一会儿发链接'
      },
      { u: nightSnack, time: '15小时前', ip: '湖南', likes: 7, text: '@一下执着哥 出来挨夸[滑稽]' },
      {
        u: kazi,
        time: '14小时前',
        ip: '广东',
        likes: 15,
        text: '回了吗这条，看爽了继续接多几个名场面，昨晚弹幕都要笑抽了。'
      },
      { u: melon, time: '13小时前', ip: '山东', likes: 5, text: '回的啥啊我没听清，有没有课代表文字版总结一下？' },
      { u: repeat, time: '12小时前', ip: '重庆', likes: 4, text: '哈哈哈哈哈哈哈哈哈哈，建议直接进年度集锦！' }
    ]
  }),

  T({
    id: 't-linux-game',
    forumId: 'linuxgame',
    feedChannel: ['following', 'recommended'],
    isGood: true,
    title: '【实测汇总】2026 年在 Arch Linux + Proton 9 下玩 3A 与网游体验报告（多图对比）',
    excerpt:
      '趁周末把手里 20 款 Steam 常玩游戏全在 Linux 下跑了一遍帧率与 1% Low，顺带附上赛博朋克 2077 光追实测图，多图帖刚好可以试试设置里的「图片网格」与「悬停预览」！',
    op: penguin,
    time: '6小时前',
    ip: '浙江',
    views: '2.8万',
    likes: 162,
    replyCount: 79,
    images: [ARTWORK.linuxDesk, ARTWORK.cyberpunk, ARTWORK.csMarket],
    text: '趁周末把手里常玩的游戏都在 Arch Linux + Wayland + Proton 9.0-4 下跑了一遍。A 卡开源驱动 RADV 的表现真的惊艳，除了极少数内核反作弊网游，单机基本开箱即玩！\n\n（小提示：本楼含 3 张测试图，可在设置里体验「图片网格」「悬停预览大图」以及「无图模式」的实时效果）',
    subposts: [
      S('sp-l1', wayland, 'N 卡 565 驱动下显式同步修好了没？之前打游戏老闪烁。', '5小时前'),
      S('sp-l2', penguin, '已经完全稳了！KDE Plasma 6.2 搭配 565+ 驱动基本零闪烁。', '4小时前', {
        id: 'sp-l1',
        author: wayland.name
      })
    ],
    replies: [
      {
        u: tauriFan,
        time: '3小时前',
        ip: '湖南',
        likes: 34,
        text: '太强了，如果能把桌面贴吧客户端也用 Tauri 顺带编译个 Linux 版就彻底不用切 Windows 了[笑眼]'
      }
    ]
  }),

  T({
    id: 't-gwy-plan',
    forumId: 'gwy',
    feedChannel: ['following'],
    title: '新公告出了，讲讲鼠鼠去年备考三个月逆袭上岸的真实历程吧',
    excerpt:
      '资料分析和判断推理一定要掐表刷真题，不要把时间全耗在常识上。整理了一份行测各模块时间分配表和复盘错题模板，希望能帮到今年备考的吧友。',
    op: spring,
    time: '11月30日 17:19',
    ip: '江苏',
    views: '1.6万',
    likes: 86,
    replyCount: 50,
    text: '看到新公告出了，想起来去年这个时候自己也在焦虑。把去年三个月脱产备考的真实作息和资料分析提速方法整理在下面，祝大家都能顺利上岸！'
  }),

  /* ---------- 置顶 ---------- */
  T({
    id: 't-csgo-pin1',
    forumId: 'csgo',
    isPinned: true,
    title: 'CSGO吧 官方水楼（日常签到、找队友、闲聊专用）',
    excerpt: '欢迎各位 CSer 在本帖签到水经验、寻找完美/5E/官匹开黑队友，严禁发布商业广告。',
    op: admin,
    time: '置顶',
    ip: '上海',
    views: '38.4万',
    likes: 1204,
    replyCount: 8420,
    text: '欢迎各位 CSer 在本帖日常签到、交流枪法设置与寻找开黑车队！[笑眼]'
  }),
  T({
    id: 't-csgo-pin2',
    forumId: 'csgo',
    isPinned: true,
    title: 'CSGO吧 导航贴（吧规 / 申诉 / 饰品防骗指南）',
    excerpt: '入吧必看：Steam API 劫持防范、私聊报价核验以及吧务申诉通道汇总。',
    op: admin,
    time: '置顶',
    ip: '上海',
    views: '19.2万',
    likes: 830,
    replyCount: 412,
    text: '1. 切勿点击任何陌生人发来的“投票/领皮肤”钓鱼网站；\n2. 交易前务必在手机令牌核对对方注册时间与等级；\n3. 遇到误删帖可在本帖楼中楼留下贴号申诉。'
  }),
  T({
    id: 't-vct-schedule',
    forumId: 'vct',
    isPinned: true,
    title: '【赛事讨论】大师赛每日赛程与直播讨论集中帖',
    excerpt: '今日 15:00 开赛，讨论请集中在本帖，赛后复盘请另开帖并附上数据来源。',
    op: eventUser,
    time: '置顶',
    ip: '上海',
    views: '9.6万',
    likes: 402,
    replyCount: 2380,
    text: '今日赛程：\n15:00 EDG vs TL\n18:00 PRX vs FNC\n讨论请集中在本帖，文明观赛[笑眼]'
  }),

  /* ---------- csgo吧 ---------- */
  T({
    id: 't-csgo-prime',
    forumId: 'csgo',
    feedChannel: ['following', 'recommended'],
    title: '完美平台优先匹配到底是不是玄学？连跪五把后我做了个统计',
    excerpt:
      '把最近 60 把的队友 rating 和对手 rating 全部拉出来对比，结论可能和你想的不太一样：连胜之后系统大概率会给你塞一两把“校正局”。',
    op: rushB,
    time: '3小时前',
    ip: '天津',
    views: '1.1万',
    likes: 58,
    replyCount: 97,
    text: '把最近 60 把的队友 rating 和对手 rating 全部拉出来对比，结论可能和你想的不太一样：连胜之后系统大概率会给你塞一两把“校正局”，连跪时反而不太会[阴险]',
    subposts: [
      S('sp-p1', statKid, '样本量 60 把还是太少，建议拉到 300 把再看分布。', '2小时前'),
      S('sp-p2', rushB, '是这个理，不过校正局的体感实在太明显了，赢一把必配两个摆烂哥。', '2小时前', {
        id: 'sp-p1',
        author: statKid.name
      })
    ],
    replies: [
      {
        u: dust2,
        time: '2小时前',
        ip: '江苏',
        likes: 31,
        text: '所以连胜之后我会主动去打一把死斗降降温，亲测下一把队友正常多了[滑稽]'
      },
      { u: skinParty, time: '1小时前', ip: '广东', likes: 12, text: '匹配机制是玄学，我只信我自己的枪法（虽然也很玄）' }
    ]
  }),
  T({
    id: 't-csgo-crosshair',
    forumId: 'csgo',
    feedChannel: ['recommended'],
    isGood: true,
    title: '分享一套用了三年的准星参数，适合刚入坑的兄弟',
    excerpt: '绿色、静态、中心点，三个原则。动态准星看着帅但对急停没有任何帮助，附上参数直接复制进控制台就能用。',
    op: crosshair,
    time: '昨天 21:08',
    ip: '陕西',
    views: '8642',
    likes: 121,
    replyCount: 46,
    images: [ARTWORK.crosshair],
    text: '绿色、静态、中心点，三个原则。动态准星看着帅但对急停没有任何帮助，附上参数直接复制进控制台就能用。'
  }),
  T({
    id: 't-csgo-demo',
    forumId: 'csgo',
    feedChannel: ['following'],
    title: '有没有一起看 Demo 的，森寒冬港 B 点默认到底该怎么打',
    excerpt: '五排路人局 B 点默认十把有八把要出事，想找几个固定队友一起逐回合复盘，最好有指挥位的兄弟。',
    op: fpsOld,
    time: '昨天 19:40',
    ip: '北京',
    views: '4210',
    likes: 22,
    replyCount: 35,
    text: '五排路人局 B 点默认十把有八把要出事，想找几个固定队友一起逐回合复盘，最好有指挥位的兄弟。'
  }),

  /* ---------- vct赛事吧 ---------- */
  T({
    id: 't-vct-clip',
    forumId: 'vct',
    feedChannel: ['following', 'recommended'],
    title: '康康这波 1v3 残局值得反复观看（含第一视角）',
    excerpt: '第 24 回合 B 点只剩他一个人，先是一个穿箱爆头，再转身甩枪收掉绕后，最后残血 1v1 稳到离谱。',
    op: hlOnly,
    time: '5小时前',
    ip: '四川',
    views: '2.2万',
    likes: 143,
    replyCount: 38,
    images: [ARTWORK.valoClip],
    text: '第 24 回合 B 点只剩他一个人，先是一个穿箱爆头，再转身甩枪收掉绕后，最后残血 1v1 稳到离谱。',
    replies: [
      { u: valo007, time: '4小时前', ip: '浙江', likes: 27, text: '最后那枪我慢放看了十遍，准星就没动过[笑眼]' }
    ]
  }),
  T({
    id: 't-vct-roster',
    forumId: 'vct',
    feedChannel: ['recommended'],
    title: '口风：某支 CN 队伍休赛期要换指挥，但不一定是大家猜的那队',
    excerpt: '只说这么多，信不信随意。等官宣了记得回来考古，别到时候又说我带节奏。',
    op: leak,
    time: '8小时前',
    ip: '上海',
    views: '1.8万',
    likes: 36,
    replyCount: 164,
    text: '只说这么多，信不信随意。等官宣了记得回来考古，别到时候又说我带节奏。',
    subposts: [
      S('sp-r1', skeptic, '又是“不一定”三个字，进可攻退可守[阴险]', '7小时前'),
      S('sp-r2', bronze, '蹲一个官宣，最好别是我主队。', '6小时前')
    ]
  }),

  /* ---------- steam吧 ---------- */
  T({
    id: 't-steam-sale',
    forumId: 'steam',
    feedChannel: ['following', 'recommended'],
    isGood: true,
    isPinned: true,
    title: '2026 冬季特卖史低推荐汇总与避坑指南（持续更新）',
    excerpt: '只收真史低和口碑过硬的，捆绑包套路、“先涨后降”的重灾区也一并列出来，评论区可以自荐但请附好评率。',
    op: saleHunter,
    time: '4小时前',
    ip: '广东',
    views: '5.3万',
    likes: 268,
    replyCount: 412,
    images: [ARTWORK.winterSale],
    text: '只收真史低和口碑过硬的，捆绑包套路、“先涨后降”的重灾区也一并列出来，评论区可以自荐但请附好评率。',
    replies: [
      { u: wallet, time: '3小时前', ip: '福建', likes: 74, text: '我不看推荐，我只负责买单[委屈]' },
      { u: deckFan, time: '2小时前', ip: '辽宁', likes: 39, text: '求推荐几个掌机上体验好的独立游戏，最好能躺着玩。' }
    ]
  }),
  T({
    id: 't-steam-deck',
    forumId: 'steam',
    feedChannel: ['following'],
    title: 'Steam Deck OLED 用满一年：它替代了我 80% 的游戏时间',
    excerpt:
      '不是它性能有多强，而是“随时能拿起放下”这件事太致命了。说说这一年我觉得最适合掌机的十个游戏，以及几个避雷点。',
    op: deckFan,
    time: '昨天 22:15',
    ip: '辽宁',
    views: '1.4万',
    likes: 96,
    replyCount: 58,
    images: [ARTWORK.deckOled],
    text: '不是它性能有多强，而是“随时能拿起放下”这件事太致命了。说说这一年我觉得最适合掌机的十个游戏，以及几个避雷点。'
  }),

  /* ---------- 抗压背锅吧 ---------- */
  T({
    id: 't-lol-aram',
    forumId: 'kangya',
    feedChannel: ['recommended'],
    title: '大乱斗胜率队是不是毁了这个模式？',
    excerpt: '十个人里六个是胜率队，剩下四个是陪玩。现在进大乱斗跟排位没区别，想娱乐的普通人体验极差。',
    op: aramQQ,
    time: '1小时前',
    ip: '湖南',
    views: '9230',
    likes: 44,
    replyCount: 187,
    text: '十个人里六个是胜率队，剩下四个是陪玩。现在进大乱斗跟排位没区别，想娱乐的普通人体验极差。',
    replies: [{ u: aram, time: '50分钟前', ip: '安徽', likes: 21, text: '所以我只玩匹配，大乱斗的戾气比排位还重[喷]' }]
  }),

  /* ---------- linux游戏吧 ---------- */
  T({
    id: 't-linux-anti',
    forumId: 'linuxgame',
    feedChannel: ['recommended'],
    isGood: true,
    title: '盘点 2026 年还在用内核级反作弊的网游，Linux 玩家避雷清单',
    excerpt: '写了个小脚本每周自动检测 ProDB 的状态，目前 42 款热门网游里有 2 款完全锁死、1 款部分可用，其余都能跑。',
    op: acVictim,
    time: '昨天 16:20',
    ip: '江苏',
    views: '6740',
    likes: 88,
    replyCount: 29,
    images: [ARTWORK.antiCheat],
    text: '写了个小脚本每周自动检测 ProDB 的状态，目前 42 款热门网游里有 2 款完全锁死、1 款部分可用，其余都能跑。'
  }),

  /* ---------- 手机吧 ---------- */
  T({
    id: 't-phone-chip',
    forumId: 'phone',
    feedChannel: ['recommended'],
    isGood: true,
    title: '旗舰 SoC 半年使用报告：发热和续航到底怎么样',
    excerpt:
      '不跑分，只讲日常：通勤刷视频、午休打游戏、晚上拍照。数据是三台机器的平均值，结论是调度比峰值性能重要得多。',
    op: chipGeek,
    time: '7小时前',
    ip: '湖北',
    views: '1.9万',
    likes: 71,
    replyCount: 63,
    images: [ARTWORK.chipReport],
    text: '不跑分，只讲日常：通勤刷视频、午休打游戏、晚上拍照。数据是三台机器的平均值，结论是调度比峰值性能重要得多。'
  }),

  /* ---------- 赛博朋克2077吧 ---------- */
  T({
    id: 't-cp-photo',
    forumId: 'cyberpunk',
    feedChannel: ['recommended'],
    isGood: true,
    title: '夜之城摄影大赛第 12 期：光追超速下的 2.5D 拍照心得',
    excerpt: '把 FOV 拉到最低、人物贴到镜头前，再开一点景深，出来的效果就像手绘海报。附参数和机位，欢迎跟帖交作业。',
    op: photoDog,
    time: '昨天 20:02',
    ip: '重庆',
    views: '1.2万',
    likes: 132,
    replyCount: 44,
    images: [ARTWORK.photoNight, ARTWORK.cyberpunk],
    text: '把 FOV 拉到最低、人物贴到镜头前，再开一点景深，出来的效果就像手绘海报。附参数和机位，欢迎跟帖交作业。'
  }),

  /* ---------- apex英雄吧 ---------- */
  T({
    id: 't-apex-aim',
    forumId: 'apex',
    feedChannel: ['recommended'],
    title: '辅助瞄准是不是该从排位里移除？',
    excerpt: '手柄玩家别急，我就是手柄玩家。只是最近被同胞的粘性瞄准打得有点破防，想来理性讨论一下。',
    op: padPlayer,
    time: '昨天 18:30',
    ip: '山东',
    views: '8870',
    likes: 29,
    replyCount: 221,
    text: '手柄玩家别急，我就是手柄玩家。只是最近被同胞的粘性瞄准打得有点破防，想来理性讨论一下。',
    replies: [
      { u: headshot, time: '昨天 17:10', ip: '广东', likes: 33, text: '键鼠玩家表示：你们先吵，我去练枪了[滑稽]' }
    ]
  }),

  /* ---------- 弱智吧 ---------- */
  T({
    id: 't-ruozhi-1',
    forumId: 'ruozhi',
    feedChannel: ['recommended'],
    title: '生鱼片就是死鱼片，为什么没人说生鱼片是尸体',
    excerpt: '如题。而且为什么叫“刺身”，明明是鱼被刺了又不是我被刺。',
    op: philosopher,
    time: '2小时前',
    ip: '天津',
    views: '3.6万',
    likes: 210,
    replyCount: 188,
    text: '如题。而且为什么叫“刺身”，明明是鱼被刺了又不是我被刺。',
    subposts: [
      S('sp-z1', melon, '因为你吃的不是鱼，是“生”这个概念[滑稽]', '1小时前'),
      S('sp-z2', philosopher, '醍醐灌顶，但我感觉你在胡说', '1小时前', { id: 'sp-z1', author: melon.name })
    ],
    replies: [
      {
        u: nightSnack,
        time: '1小时前',
        ip: '湖南',
        likes: 87,
        text: '盲生鱼片是死鱼片，聋生鱼片也是死鱼片，合着鱼没有活路[笑眼]'
      }
    ]
  }),
  T({
    id: 't-ruozhi-2',
    forumId: 'ruozhi',
    feedChannel: ['following'],
    title: '既然厕所是公共的，那为什么还要我自己冲',
    excerpt: '我冲的是公家的水，用的是我的力气，这笔账怎么算。',
    op: melon,
    time: '昨天 23:12',
    ip: '山东',
    views: '2.1万',
    likes: 96,
    replyCount: 74,
    text: '我冲的是公家的水，用的是我的力气，这笔账怎么算。'
  })
]

/** 贴吧取色用的柔和色（浅色主题） */
export const HOT_TOPICS = [
  { rank: 1, title: 'GTA6 新预告细节深度逐帧解析', badge: '新', badgeType: 'new', heat: '259万', query: 'GTA6' },
  {
    rank: 2,
    title: 'CS2 蝴蝶刀饰品大盘跌破6000引发热议',
    badge: '热',
    badgeType: 'hot',
    heat: '239万',
    threadId: 't-csgo-butterfly'
  },
  {
    rank: 3,
    title: 'VCT 赛后复盘：从夯到拉如何评价本赛季',
    badge: '热',
    badgeType: 'hot',
    heat: '180万',
    threadId: 't-edg'
  },
  {
    rank: 4,
    title: '2026 桌面开源生态：Tauri 客户端为何越来越香',
    badge: '新',
    badgeType: 'new',
    heat: '165万',
    threadId: 't-linux-game'
  },
  {
    rank: 5,
    title: '大乱斗帝国指令寒冰到底谁还在出',
    badge: '沸',
    badgeType: 'boil',
    heat: '127万',
    threadId: 't-lol-mandate'
  },
  {
    rank: 6,
    title: '全套礼服直上 V6 抱石线路惊呆岩馆',
    badge: '新',
    badgeType: 'new',
    heat: '98万',
    threadId: 't-coser'
  },
  {
    rank: 7,
    title: '冬季特卖第一天你的钱包还好吗',
    badge: '沸',
    badgeType: 'boil',
    heat: '86万',
    threadId: 't-steam-sale'
  },
  { rank: 8, title: '夜之城摄影大赛第 12 期开启', badge: '热', badgeType: 'hot', heat: '61万', threadId: 't-cp-photo' }
]

export const HOT_THREADS = {
  views: [
    {
      rank: 1,
      threadId: 't-csgo-butterfly',
      tag: '# 饰品大盘',
      forum: 'csgo吧',
      stat: '6.8万人看过',
      cover: ARTWORK.csMarket
    },
    { rank: 2, threadId: 't-edg', tag: '# 赛事复盘', forum: 'vct赛事吧', stat: '4.2万人看过', cover: ARTWORK.tierList },
    {
      rank: 3,
      threadId: 't-coser',
      tag: '# 运动名场面',
      forum: '体育吧',
      stat: '3.1万人看过',
      cover: ARTWORK.climbCos
    },
    {
      rank: 4,
      threadId: 't-linux-game',
      tag: '# 技术干货',
      forum: 'linux游戏吧',
      stat: '2.8万人看过',
      cover: ARTWORK.linuxDesk
    },
    {
      rank: 5,
      threadId: 't-spirit',
      tag: '# 官博整活',
      forum: 'csgo吧',
      stat: '2.4万人看过',
      cover: ARTWORK.spiritBanner
    }
  ],
  likes: [
    {
      rank: 1,
      threadId: 't-steam-sale',
      tag: '# 史低情报',
      forum: 'steam吧',
      stat: '268 次点赞',
      cover: ARTWORK.winterSale
    },
    {
      rank: 2,
      threadId: 't-csgo-butterfly',
      tag: '# 自用党胜利',
      forum: 'csgo吧',
      stat: '238 次点赞',
      cover: ARTWORK.csMarket
    },
    { rank: 3, threadId: 't-ruozhi-1', tag: '# 今日哲学', forum: '弱智吧', stat: '210 次点赞', cover: ARTWORK.gtaNews },
    { rank: 4, threadId: 't-coser', tag: '# 硬核大佬', forum: '体育吧', stat: '184 次点赞', cover: ARTWORK.climbCos },
    {
      rank: 5,
      threadId: 't-linux-game',
      tag: '# 技术干货',
      forum: 'linux游戏吧',
      stat: '162 次点赞',
      cover: ARTWORK.linuxDesk
    }
  ]
}

export const INITIAL_MESSAGES = {
  replies: [
    {
      id: 'm1',
      unread: true,
      author: '卢卡077东契奇',
      avatar: luka.avatar,
      threadId: 't-edg',
      threadTitle: 'EDG分六根从夯到拉排名（谁在裸游）',
      content: '可以提前准备明年的模板了，图二那波暂停确实没看懂[滑稽]',
      time: '12分钟前'
    },
    {
      id: 'm2',
      unread: true,
      author: '饰品大盘观察员',
      avatar: marketWatcher.avatar,
      threadId: 't-csgo-butterfly',
      threadTitle: '蝴蝶刀正式下6000，导购都撤了，这市场还有得救吗？',
      content: '自用党完全不用慌，早买早享受，倒爷清库存反而是好事。',
      time: '2小时前'
    },
    {
      id: 'm3',
      unread: false,
      author: '187******97',
      avatar: anon97.avatar,
      threadId: 't-edg',
      threadTitle: '反正他以后的职业路不会成功了，少不了阴阳怪气',
      content: '前两年看他在队里我就和朋友聊过节奏问题，不过今年赛区整体竞争力确实上来了……',
      time: '2026/10/02 19:17'
    }
  ],
  mentions: [
    {
      id: 'at1',
      unread: true,
      author: '夜宵选手',
      avatar: nightSnack.avatar,
      threadId: 't-qiandai-live',
      threadTitle: '耀[笑眼]直播：我破绷了呀这谁这么能串呀',
      content: '@扎布多德楽 快来看 4 楼刚剪出来的名场面切片！',
      time: '昨天 22:14'
    }
  ],
  likes: [
    {
      id: 'lk1',
      unread: false,
      author: '837373 等 14 人',
      avatar: penguin.avatar,
      threadId: 't-linux-game',
      threadTitle: '【实测汇总】2026 年在 Arch Linux + Proton 9 下玩 3A',
      content: '赞了你的回复：“如果能把桌面贴吧客户端也用 Tauri 顺带编译个 Linux 版…”',
      time: '3小时前'
    }
  ]
}

export const INITIAL_FAVORITES = [
  { threadId: 't-linux-game', savedAt: '2026/12/06 18:14', updateHint: '楼主更新到了 20 楼', hasNew: true },
  { threadId: 't-edg', savedAt: '2026/12/05 22:40', updateHint: '楼主更新到了 5 楼', hasNew: true },
  { threadId: 't-csgo-butterfly', savedAt: '2026/12/04 09:12', updateHint: '暂无新更新', hasNew: false }
]

export const INITIAL_ARCHIVES = [
  { threadId: 't-edg', archivedAt: '2026/12/06 21:05', size: '2.4 MB（含离线图片）' },
  { threadId: 't-linux-game', archivedAt: '2026/12/05 14:22', size: '4.1 MB（含离线图片）' }
]

export const INITIAL_COLLECTIONS = [
  { id: 'col-1', title: 'CS2 饰品观察', forumId: 'csgo', threadId: 't-csgo-butterfly', avatar: FORUMS[0].avatar },
  { id: 'col-2', title: 'VCT 赛后复盘', forumId: 'vct', threadId: 't-edg', avatar: FORUMS[1].avatar },
  { id: 'col-3', title: 'Linux 折腾收藏', forumId: 'linuxgame', threadId: 't-linux-game', avatar: FORUMS[10].avatar }
]

export const MOCK_USERS = [
  {
    name: 'NagasaKi',
    id: 'nagasaki_vct',
    avatar: nagasaki.avatar,
    bio: 'VCT 赛事深度复盘博主，数据分析爱好者',
    fans: '1.2万'
  },
  { name: '837373', id: 'penguin_837', avatar: penguin.avatar, bio: 'Arch Linux / Steam Deck 折腾玩家', fans: '3,840' },
  { name: '贴吧游戏', id: 'tieba_game_off', avatar: tiebaGame.avatar, bio: '官方认证游戏内容资讯号', fans: '89.5万' },
  { name: '扎布多德楽', id: 'kyotakii', avatar: CURRENT_USER.avatar, bio: CURRENT_USER.bio, fans: '214' }
]

export const HOME_CHANNELS = [
  { value: 'following', label: '关注' },
  { value: 'recommended', label: '推荐' },
  { value: 'hot', label: '热门' }
]
