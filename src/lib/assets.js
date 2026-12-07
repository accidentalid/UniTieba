/* ==========================================================================
   Assets — generated avatars, Tieba emoticons & mock artwork (ported from v1)
   ========================================================================== */

export function svgUri(svg) {
  return 'data:image/svg+xml;charset=UTF-8,' + encodeURIComponent(svg.trim())
}

export function escapeXml(str) {
  return String(str).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;')
}

const CJK = 'Microsoft YaHei UI, PingFang SC, sans-serif'
const LATIN = 'Segoe UI, sans-serif'
const MONO = 'Consolas, monospace'

/** Rounded forum badge / user avatar with a soft sheen. */
export function makeAvatar(label, c1, c2, shape = 'circle') {
  const raw = (label || '贴').trim()
  // eslint-disable-next-line no-control-regex -- 刻意的 ASCII 范围判断
  const isAscii = /^[\x00-\x7F]+$/.test(raw)
  const text = escapeXml(isAscii ? raw.slice(0, 4) : raw.slice(0, 2))
  const rx = shape === 'square' ? 26 : 50
  const fontSize = text.length >= 4 ? 23 : text.length === 3 ? 27 : text.length === 2 ? 34 : 42
  const svg = `
    <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">
      <defs>
        <linearGradient id="bg" x1="0.1" y1="0" x2="0.9" y2="1">
          <stop offset="0%" stop-color="${c1}"/>
          <stop offset="100%" stop-color="${c2}"/>
        </linearGradient>
        <radialGradient id="sheen" cx="24%" cy="18%" r="68%">
          <stop offset="0%" stop-color="#ffffff" stop-opacity="0.3"/>
          <stop offset="55%" stop-color="#ffffff" stop-opacity="0.05"/>
          <stop offset="100%" stop-color="#ffffff" stop-opacity="0"/>
        </radialGradient>
      </defs>
      <rect width="100" height="100" rx="${rx}" fill="url(#bg)"/>
      <rect width="100" height="100" rx="${rx}" fill="url(#sheen)"/>
      <rect x="1.5" y="1.5" width="97" height="97" rx="${Math.max(rx - 1.5, 0)}" fill="none" stroke="#ffffff" stroke-opacity="0.2" stroke-width="2"/>
      <text x="50" y="52" text-anchor="middle" dominant-baseline="central" font-family="${LATIN}" font-weight="700" letter-spacing="-0.5" font-size="${fontSize}" fill="#ffffff">${text}</text>
    </svg>`
  return svgUri(svg)
}

export const ARTWORK = {
  tierList: svgUri(`
    <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 420">
      <defs><linearGradient id="tlbg" x1="0" y1="0" x2="1" y2="1"><stop offset="0%" stop-color="#151923"/><stop offset="100%" stop-color="#1e2433"/></linearGradient></defs>
      <rect width="640" height="420" rx="16" fill="url(#tlbg)"/>
      <rect x="18" y="18" width="604" height="384" rx="12" fill="#202636" stroke="#323b50"/>
      <text x="38" y="50" fill="#f1f5f9" font-family="${CJK}" font-size="17" font-weight="700">EDG 六人组本赛段表现 Tier List（从夯到拉）</text>
      <g transform="translate(34, 70)">
        <rect width="84" height="54" rx="7" fill="#dc2626"/><text x="42" y="33" text-anchor="middle" fill="#fff" font-weight="700" font-size="17" font-family="${CJK}">夯</text>
        <rect x="92" width="480" height="54" rx="7" fill="#352329"/>
        <circle cx="128" cy="27" r="18" fill="#ef4444"/><text x="128" y="32" text-anchor="middle" fill="#fff" font-size="12" font-weight="700">康康</text>
        <rect x="158" y="13" width="128" height="28" rx="6" fill="#4c2c34"/><text x="222" y="31" text-anchor="middle" fill="#fecaca" font-size="12">ACS 268 · 唯一真核</text>
      </g>
      <g transform="translate(34, 132)">
        <rect width="84" height="54" rx="7" fill="#ea580c"/><text x="42" y="33" text-anchor="middle" fill="#fff" font-weight="700" font-size="15.5" font-family="${CJK}">顶级</text>
        <rect x="92" width="480" height="54" rx="7" fill="#362a23"/>
        <circle cx="128" cy="27" r="18" fill="#f97316"/><text x="128" y="32" text-anchor="middle" fill="#fff" font-size="12" font-weight="700">球球</text>
        <rect x="158" y="13" width="112" height="28" rx="6" fill="#4b382c"/><text x="214" y="31" text-anchor="middle" fill="#fed7aa" font-size="12">残局兜底王</text>
      </g>
      <g transform="translate(34, 194)">
        <rect width="84" height="54" rx="7" fill="#ca8a04"/><text x="42" y="33" text-anchor="middle" fill="#fff" font-weight="700" font-size="15" font-family="${CJK}">人上人</text>
        <rect x="92" width="480" height="54" rx="7" fill="#343022"/>
        <circle cx="128" cy="27" r="18" fill="#eab308"/><text x="128" y="32" text-anchor="middle" fill="#1e222b" font-size="11" font-weight="700">Smog</text>
      </g>
      <g transform="translate(34, 256)">
        <rect width="84" height="54" rx="7" fill="#64748b"/><text x="42" y="33" text-anchor="middle" fill="#f8fafc" font-weight="700" font-size="15.5" font-family="${LATIN}">NPC</text>
        <rect x="92" width="480" height="54" rx="7" fill="#2a303f"/>
        <circle cx="128" cy="27" r="18" fill="#94a3b8"/><text x="128" y="32" text-anchor="middle" fill="#0f172a" font-size="11" font-weight="700">Nobody</text>
      </g>
      <g transform="translate(34, 318)">
        <rect width="84" height="54" rx="7" fill="#334155"/><text x="42" y="33" text-anchor="middle" fill="#cbd5e1" font-weight="700" font-size="15" font-family="${CJK}">拉完了</text>
        <rect x="92" width="480" height="54" rx="7" fill="#232836"/>
        <circle cx="128" cy="27" r="18" fill="#475569"/><text x="128" y="32" text-anchor="middle" fill="#fff" font-size="11" font-weight="700">Stew</text>
        <circle cx="174" cy="27" r="18" fill="#475569"/><text x="174" y="32" text-anchor="middle" fill="#fff" font-size="11" font-weight="700">教练</text>
        <text x="560" y="45" text-anchor="end" fill="#64748b" font-size="11">@vct赛事吧</text>
      </g>
    </svg>`),

  csMarket: svgUri(`
    <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360">
      <defs>
        <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1"><stop offset="0%" stop-color="#111722"/><stop offset="100%" stop-color="#1a2436"/></linearGradient>
        <linearGradient id="area" x1="0" y1="0" x2="0" y2="1"><stop offset="0%" stop-color="#ef4444" stop-opacity="0.34"/><stop offset="100%" stop-color="#ef4444" stop-opacity="0.01"/></linearGradient>
      </defs>
      <rect width="640" height="360" rx="14" fill="url(#bg)"/>
      <text x="28" y="42" fill="#f1f5f9" font-family="${CJK}" font-size="17" font-weight="700">蝴蝶刀（★）| 渐变之色 · 近 30 日饰品指数</text>
      <text x="28" y="70" fill="#f87171" font-family="${MONO}" font-size="24" font-weight="700">¥ 5,840.00  (-14.6%)</text>
      <g stroke="#293548" stroke-dasharray="4 4" stroke-width="1">
        <line x1="28" y1="112" x2="612" y2="112"/><line x1="28" y1="176" x2="612" y2="176"/>
        <line x1="28" y1="240" x2="612" y2="240"/><line x1="28" y1="304" x2="612" y2="304"/>
      </g>
      <path d="M36 136 L110 124 L180 148 L260 140 L330 176 L410 212 L485 204 L550 264 L604 282 L604 308 L36 308 Z" fill="url(#area)"/>
      <path d="M36 136 L110 124 L180 148 L260 140 L330 176 L410 212 L485 204 L550 264 L604 282" fill="none" stroke="#ef4444" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>
      <circle cx="604" cy="282" r="5" fill="#ef4444" stroke="#fff" stroke-width="2"/>
      <rect x="444" y="254" width="144" height="32" rx="8" fill="#7f1d1d" stroke="#ef4444"/>
      <text x="516" y="275" text-anchor="middle" fill="#fecaca" font-family="${CJK}" font-size="12" font-weight="700">跌破 6000 关口</text>
      <text x="610" y="340" text-anchor="end" fill="#64748b" font-size="11">csgo吧 · 饰品大盘速报</text>
    </svg>`),

  climbCos: svgUri(`
    <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 420 520">
      <defs><linearGradient id="wall" x1="0" y1="0" x2="0" y2="1"><stop offset="0%" stop-color="#e2e8f0"/><stop offset="100%" stop-color="#cbd5e1"/></linearGradient></defs>
      <rect width="420" height="520" rx="14" fill="url(#wall)"/>
      <polygon points="0,0 190,0 130,520 0,520" fill="#cbd5e1" opacity="0.5"/>
      <polygon points="270,0 420,0 420,520 320,520" fill="#b4c2d4" opacity="0.45"/>
      <circle cx="110" cy="110" r="14" fill="#ef4444"/><circle cx="290" cy="90" r="16" fill="#10b981"/>
      <circle cx="165" cy="215" r="13" fill="#eab308"/><circle cx="265" cy="245" r="15" fill="#3b82f6"/>
      <circle cx="135" cy="365" r="14" fill="#ec4899"/><circle cx="275" cy="390" r="14" fill="#f97316"/>
      <g transform="translate(210, 260)">
        <circle cx="0" cy="-58" r="24" fill="#1e293b"/>
        <path d="M-24 -26 Q0 -36 24 -26 L36 44 L-36 44 Z" fill="#0f172a"/>
        <path d="M-18 -18 L-62 -64" stroke="#1e293b" stroke-width="14" stroke-linecap="round"/>
        <path d="M18 -18 L64 -52" stroke="#1e293b" stroke-width="14" stroke-linecap="round"/>
        <path d="M-16 40 L-46 105" stroke="#334155" stroke-width="16" stroke-linecap="round"/>
        <path d="M16 40 L48 92" stroke="#334155" stroke-width="16" stroke-linecap="round"/>
      </g>
      <rect x="20" y="458" width="380" height="42" rx="10" fill="#0f172a" opacity="0.78"/>
      <text x="210" y="484" text-anchor="middle" fill="#f8fafc" font-family="${CJK}" font-size="13.5" font-weight="600">全套礼服直上 V6 抱石线路 · 体育吧现场实拍</text>
    </svg>`),

  lolMeme: svgUri(`
    <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360">
      <defs><linearGradient id="lbg" x1="0" y1="0" x2="1" y2="1"><stop offset="0%" stop-color="#1e1b4b"/><stop offset="55%" stop-color="#312e81"/><stop offset="100%" stop-color="#7c2d12"/></linearGradient></defs>
      <rect width="640" height="360" rx="14" fill="url(#lbg)"/>
      <rect x="26" y="26" width="124" height="34" rx="8" fill="#dc2626"/>
      <text x="88" y="48" text-anchor="middle" fill="#fff" font-family="${CJK}" font-weight="800" font-size="15">零分钟暴毙</text>
      <circle cx="320" cy="175" r="76" fill="#fde68a" opacity="0.16"/>
      <text x="320" y="166" text-anchor="middle" fill="#fef08a" font-family="${CJK}" font-size="34" font-weight="800">帝国指令寒冰</text>
      <text x="320" y="210" text-anchor="middle" fill="#e0e7ff" font-family="${CJK}" font-size="17">鼠标悬停看装备描述真的很难吗？</text>
      <rect x="44" y="286" width="552" height="44" rx="10" fill="#09090b" opacity="0.65"/>
      <text x="320" y="313" text-anchor="middle" fill="#fb923c" font-family="${CJK}" font-size="14.5" font-weight="700">大乱斗出装鉴定中心 · 抗压背锅吧热议</text>
    </svg>`),

  spiritBanner: svgUri(`
    <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 340">
      <defs><linearGradient id="sp" x1="0" y1="0" x2="1" y2="1"><stop offset="0%" stop-color="#065f46"/><stop offset="100%" stop-color="#0f766e"/></linearGradient></defs>
      <rect width="640" height="340" rx="14" fill="url(#sp)"/>
      <circle cx="520" cy="70" r="120" fill="#34d399" opacity="0.14"/>
      <circle cx="110" cy="290" r="100" fill="#2dd4bf" opacity="0.12"/>
      <text x="320" y="142" text-anchor="middle" fill="#a7f3d0" font-family="${LATIN}" font-size="21" font-weight="800" letter-spacing="6">TEAM SPIRIT</text>
      <text x="320" y="206" text-anchor="middle" fill="#ffffff" font-family="${CJK}" font-size="42" font-weight="800">周年快乐</text>
      <text x="320" y="252" text-anchor="middle" fill="#d1fae5" font-family="${CJK}" font-size="14">赛前低调庆生 · 绿龙官博整活</text>
    </svg>`),

  linuxDesk: svgUri(`
    <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360">
      <defs><linearGradient id="lx" x1="0" y1="0" x2="1" y2="1"><stop offset="0%" stop-color="#0f172a"/><stop offset="100%" stop-color="#1e293b"/></linearGradient></defs>
      <rect width="640" height="360" rx="14" fill="url(#lx)"/>
      <rect x="28" y="24" width="584" height="30" rx="8" fill="#334155" opacity="0.7"/>
      <circle cx="48" cy="39" r="5" fill="#f87171"/><circle cx="64" cy="39" r="5" fill="#fbbf24"/><circle cx="80" cy="39" r="5" fill="#34d399"/>
      <text x="320" y="43" text-anchor="middle" fill="#cbd5e1" font-family="${MONO}" font-size="12">Proton 9.0-4 · SteamOS / Arch Linux — 144 FPS</text>
      <rect x="28" y="70" width="280" height="260" rx="10" fill="#111827" stroke="#334155"/>
      <text x="46" y="104" fill="#38bdf8" font-family="${MONO}" font-size="13">$ neofetch --gaming</text>
      <text x="46" y="132" fill="#a7f3d0" font-family="${MONO}" font-size="12">OS: Arch Linux x86_64</text>
      <text x="46" y="156" fill="#e2e8f0" font-family="${MONO}" font-size="12">GPU: RX 7900 XTX (RADV)</text>
      <text x="46" y="180" fill="#e2e8f0" font-family="${MONO}" font-size="12">DXVK: 2.5.1 / VKD3D</text>
      <text x="46" y="204" fill="#fbbf24" font-family="${MONO}" font-size="12">Cyberpunk 2077: 118 fps</text>
      <text x="46" y="228" fill="#fbbf24" font-family="${MONO}" font-size="12">CS2 Native: 310 fps</text>
      <rect x="326" y="70" width="286" height="260" rx="10" fill="#0b1220" stroke="#334155"/>
      <text x="469" y="182" text-anchor="middle" fill="#60a5fa" font-family="${CJK}" font-size="22" font-weight="700">Linux 玩游戏真香了</text>
      <text x="469" y="216" text-anchor="middle" fill="#94a3b8" font-family="${CJK}" font-size="13">实测 20 款 3A 帧率对比汇总</text>
    </svg>`),

  gtaNews: svgUri(`
    <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 420 280">
      <defs><linearGradient id="gt" x1="0" y1="0" x2="1" y2="1"><stop offset="0%" stop-color="#db2777"/><stop offset="50%" stop-color="#7c3aed"/><stop offset="100%" stop-color="#0284c7"/></linearGradient></defs>
      <rect width="420" height="280" rx="12" fill="url(#gt)"/>
      <text x="210" y="128" text-anchor="middle" fill="#fff" font-family="${LATIN}" font-size="42" font-weight="900">VICE CITY</text>
      <text x="210" y="170" text-anchor="middle" fill="#fce7f3" font-family="${CJK}" font-size="15.5" font-weight="700">贴吧热议 · 全网 259 万围观</text>
    </svg>`),

  liveScreen: svgUri(`
    <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 420 560">
      <rect width="420" height="560" rx="14" fill="#131622"/>
      <rect x="18" y="18" width="384" height="220" rx="12" fill="#232840"/>
      <text x="210" y="122" text-anchor="middle" fill="#c4b5fd" font-family="${CJK}" font-size="22" font-weight="700">直播间连麦名场面</text>
      <text x="210" y="156" text-anchor="middle" fill="#94a3b8" font-family="${CJK}" font-size="13">弹幕密度拉满 · 实时人气 12.4万</text>
      <rect x="24" y="256" width="372" height="58" rx="10" fill="#1f2937" stroke="#374151"/>
      <text x="40" y="280" fill="#fbbf24" font-family="${CJK}" font-size="13" font-weight="700">SC 醒目留言 · 500 电池</text>
      <text x="40" y="302" fill="#e5e7eb" font-family="${CJK}" font-size="13">这谁这么能串呀，把主播都整不会了哈哈哈哈</text>
      <rect x="24" y="330" width="372" height="206" rx="10" fill="#181c2b"/>
      <text x="40" y="362" fill="#93c5fd" font-family="${CJK}" font-size="13">吧友A：这波节目效果直接满分</text>
      <text x="40" y="392" fill="#86efac" font-family="${CJK}" font-size="13">吧友B：哈哈哈哈哈哈我破防了</text>
      <text x="40" y="422" fill="#fca5a5" font-family="${CJK}" font-size="13">吧友C：录像组快干活！切片预定！</text>
      <text x="40" y="452" fill="#fde68a" font-family="${CJK}" font-size="13">吧友D：千黛official吧每日一乐</text>
      <rect x="40" y="480" width="140" height="32" rx="16" fill="#7c3aed"/>
      <text x="110" y="501" text-anchor="middle" fill="#fff" font-family="${CJK}" font-size="12" font-weight="700">热梗切片合集</text>
    </svg>`),

  cyberpunk: svgUri(`
    <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360">
      <defs><linearGradient id="cp" x1="0" y1="0" x2="1" y2="1"><stop offset="0%" stop-color="#facc15"/><stop offset="65%" stop-color="#eab308"/><stop offset="100%" stop-color="#06b6d4"/></linearGradient></defs>
      <rect width="640" height="360" rx="14" fill="#111319"/>
      <rect x="20" y="20" width="600" height="320" rx="10" fill="url(#cp)" opacity="0.14"/>
      <text x="320" y="156" text-anchor="middle" fill="#facc15" font-family="${LATIN}" font-size="40" font-weight="900" letter-spacing="4">NIGHT CITY 2077</text>
      <text x="320" y="206" text-anchor="middle" fill="#22d3ee" font-family="${CJK}" font-size="17" font-weight="600">光追超速画质 · 义体配装与拍照打卡分享</text>
    </svg>`),

  // 新增配图：让各吧的帖子流更接近真实比例
  crosshair: svgUri(`
    <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 400">
      <defs><linearGradient id="ch" x1="0" y1="0" x2="1" y2="1"><stop offset="0%" stop-color="#10151d"/><stop offset="100%" stop-color="#1b2330"/></linearGradient></defs>
      <rect width="640" height="400" rx="14" fill="url(#ch)"/>
      <g stroke="#2d3849" stroke-width="1"><path d="M0 200H640M320 0V400"/></g>
      <g stroke="#3ef07a" stroke-width="2.4" stroke-linecap="square">
        <path d="M320 150V184M320 216V250M270 200H304M336 200H370"/>
      </g>
      <circle cx="320" cy="200" r="2.4" fill="#3ef07a"/>
      <rect x="28" y="316" width="584" height="56" rx="10" fill="#0c1016" opacity="0.82"/>
      <text x="48" y="340" fill="#cbd5e1" font-family="${MONO}" font-size="13">cl_crosshairstyle 4 · gap -2 · size 2.2 · thickness 1 · dot 1 · outline 1</text>
      <text x="48" y="360" fill="#64748b" font-family="${CJK}" font-size="12">绿色准星在荒漠迷城 / 沙二的对比度最好，远处架点不糊</text>
    </svg>`),

  deckOled: svgUri(`
    <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360">
      <defs><linearGradient id="dk" x1="0" y1="0" x2="1" y2="1"><stop offset="0%" stop-color="#1e293b"/><stop offset="100%" stop-color="#0f172a"/></linearGradient></defs>
      <rect width="640" height="360" rx="14" fill="url(#dk)"/>
      <rect x="150" y="70" width="340" height="190" rx="16" fill="#0b0f17" stroke="#334155" stroke-width="3"/>
      <rect x="176" y="94" width="288" height="142" rx="8" fill="#111827"/>
      <text x="320" y="160" text-anchor="middle" fill="#7dd3fc" font-family="${LATIN}" font-size="26" font-weight="800">HDR · 90Hz</text>
      <text x="320" y="190" text-anchor="middle" fill="#94a3b8" font-family="${CJK}" font-size="13">OLED 屏在暗场里的黑位是真的黑</text>
      <circle cx="112" cy="165" r="26" fill="#1f293b" stroke="#475569"/><circle cx="528" cy="165" r="26" fill="#1f293b" stroke="#475569"/>
      <circle cx="96" cy="214" r="11" fill="#334155"/><circle cx="128" cy="236" r="11" fill="#334155"/>
      <circle cx="512" cy="236" r="11" fill="#334155"/><circle cx="544" cy="214" r="11" fill="#334155"/>
      <text x="320" y="318" text-anchor="middle" fill="#cbd5e1" font-family="${CJK}" font-size="14" font-weight="600">Steam Deck OLED · 一年使用小结</text>
    </svg>`),

  photoNight: svgUri(`
    <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 400">
      <defs>
        <linearGradient id="pn" x1="0" y1="0" x2="0" y2="1"><stop offset="0%" stop-color="#12081f"/><stop offset="60%" stop-color="#3b0f4f"/><stop offset="100%" stop-color="#f0abfc"/></linearGradient>
        <linearGradient id="neon" x1="0" y1="0" x2="1" y2="0"><stop offset="0%" stop-color="#22d3ee"/><stop offset="100%" stop-color="#f0abfc"/></linearGradient>
      </defs>
      <rect width="640" height="400" rx="14" fill="url(#pn)"/>
      <g fill="#0b0511"><rect x="40" y="190" width="90" height="210"/><rect x="150" y="130" width="70" height="270"/><rect x="420" y="150" width="96" height="250"/><rect x="530" y="210" width="80" height="190"/></g>
      <rect x="150" y="130" width="70" height="270" fill="none" stroke="url(#neon)" stroke-width="3"/>
      <rect x="420" y="150" width="96" height="250" fill="none" stroke="#f472b6" stroke-width="3"/>
      <rect x="60" y="250" width="46" height="12" fill="#22d3ee"/><rect x="452" y="196" width="30" height="10" fill="#f0abfc"/>
      <circle cx="320" cy="86" r="26" fill="#fde68a" opacity="0.9"/>
      <rect x="28" y="330" width="584" height="46" rx="10" fill="#0b0511" opacity="0.7"/>
      <text x="320" y="359" text-anchor="middle" fill="#f5f3ff" font-family="${CJK}" font-size="13.5" font-weight="600">光追超速 · 摄影模式 2.5D 透视 · 夜之城摄影大赛第 12 期</text>
    </svg>`),

  chipReport: svgUri(`
    <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360">
      <defs><linearGradient id="cr" x1="0" y1="0" x2="1" y2="1"><stop offset="0%" stop-color="#f8fafc"/><stop offset="100%" stop-color="#e2e8f0"/></linearGradient></defs>
      <rect width="640" height="360" rx="14" fill="url(#cr)"/>
      <text x="32" y="46" fill="#0f172a" font-family="${CJK}" font-size="17" font-weight="700">旗舰 SoC 半年实测 · 原神须弥城跑图 30 分钟</text>
      <g font-family="${CJK}" font-size="12" fill="#475569">
        <text x="32" y="92">帧率</text><text x="32" y="150">功耗</text><text x="32" y="208">机身最高温</text><text x="32" y="266">电量消耗</text>
      </g>
      <g>
        <rect x="110" y="78" width="470" height="18" rx="9" fill="#cbd5e1"/><rect x="110" y="78" width="423" height="18" rx="9" fill="#3b82f6"/>
        <rect x="110" y="136" width="470" height="18" rx="9" fill="#cbd5e1"/><rect x="110" y="136" width="273" height="18" rx="9" fill="#8b5cf6"/>
        <rect x="110" y="194" width="470" height="18" rx="9" fill="#cbd5e1"/><rect x="110" y="194" width="259" height="18" rx="9" fill="#f97316"/>
        <rect x="110" y="252" width="470" height="18" rx="9" fill="#cbd5e1"/><rect x="110" y="252" width="324" height="18" rx="9" fill="#10b981"/>
      </g>
      <g font-family="${MONO}" font-size="12" font-weight="700" fill="#0f172a">
        <text x="590" y="92" text-anchor="end">59.4 fps</text><text x="590" y="150" text-anchor="end">4.6 W</text>
        <text x="590" y="208" text-anchor="end">41.8 ℃</text><text x="590" y="266" text-anchor="end">-14%</text>
      </g>
      <text x="32" y="320" fill="#64748b" font-family="${CJK}" font-size="12">室温 24℃ · 亮度 50% · 数据为三台机器平均值</text>
    </svg>`),

  valoClip: svgUri(`
    <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360">
      <defs><linearGradient id="vl" x1="0" y1="0" x2="1" y2="1"><stop offset="0%" stop-color="#0f0f1a"/><stop offset="100%" stop-color="#2a1030"/></linearGradient></defs>
      <rect width="640" height="360" rx="14" fill="url(#vl)"/>
      <g stroke="#ff4655" stroke-width="3" fill="none" stroke-linejoin="round">
        <path d="M320 60 L400 96 L400 180 Q400 260 320 300 Q240 260 240 180 L240 96 Z"/>
      </g>
      <text x="320" y="176" text-anchor="middle" fill="#ff4655" font-family="${LATIN}" font-size="64" font-weight="900">1v3</text>
      <text x="320" y="206" text-anchor="middle" fill="#ece8e1" font-family="${CJK}" font-size="14">康康 · 残局三杀 · 森寒冬港 B 点</text>
      <rect x="36" y="300" width="568" height="36" rx="18" fill="#0b0b12" opacity="0.8"/>
      <circle cx="56" cy="318" r="6" fill="#ff4655"/><text x="74" y="323" fill="#9ca3af" font-family="${MONO}" font-size="12">KANGKANG_POV_round24_clutch.mp4 · 00:18</text>
    </svg>`),

  winterSale: svgUri(`
    <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360">
      <defs><linearGradient id="ws" x1="0" y1="0" x2="1" y2="1"><stop offset="0%" stop-color="#1b3a5b"/><stop offset="100%" stop-color="#0f1f38"/></linearGradient></defs>
      <rect width="640" height="360" rx="14" fill="url(#ws)"/>
      <g fill="#ffffff" opacity="0.9">
        <circle cx="90" cy="70" r="3"/><circle cx="190" cy="40" r="2"/><circle cx="300" cy="84" r="2.5"/><circle cx="450" cy="52" r="3"/><circle cx="560" cy="96" r="2"/><circle cx="120" cy="160" r="2"/><circle cx="530" cy="200" r="2.5"/>
      </g>
      <text x="320" y="150" text-anchor="middle" fill="#7dd3fc" font-family="${LATIN}" font-size="44" font-weight="900" letter-spacing="2">WINTER SALE</text>
      <text x="320" y="196" text-anchor="middle" fill="#e0f2fe" font-family="${CJK}" font-size="17" font-weight="600">2026 冬季特卖 · 第一天你都买了啥？</text>
      <g font-family="${CJK}" font-size="13" font-weight="700">
        <rect x="150" y="236" width="100" height="36" rx="18" fill="#2563eb"/><text x="200" y="260" text-anchor="middle" fill="#fff">-75% 真香</text>
        <rect x="270" y="236" width="100" height="36" rx="18" fill="#dc2626"/><text x="320" y="260" text-anchor="middle" fill="#fff">-30% 避雷</text>
        <rect x="390" y="236" width="100" height="36" rx="18" fill="#16a34a"/><text x="440" y="260" text-anchor="middle" fill="#fff">喜 +1</text>
      </g>
    </svg>`),

  antiCheat: svgUri(`
    <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 340">
      <rect width="640" height="340" rx="14" fill="#0f1419"/>
      <rect x="28" y="26" width="584" height="288" rx="10" fill="#151b23" stroke="#26303c"/>
      <text x="52" y="66" fill="#e2e8f0" font-family="${MONO}" font-size="14">$ protoncheck --list</text>
      <g font-family="${CJK}" font-size="14">
        <text x="52" y="108" fill="#f87171">✕  某战术射击网游</text><text x="588" y="108" text-anchor="end" fill="#64748b" font-family="${MONO}" font-size="12">kernel-level</text>
        <text x="52" y="142" fill="#f87171">✕  某大逃杀</text><text x="588" y="142" text-anchor="end" fill="#64748b" font-family="${MONO}" font-size="12">kernel-level</text>
        <text x="52" y="176" fill="#fbbf24">△  某足球网游</text><text x="588" y="176" text-anchor="end" fill="#64748b" font-family="${MONO}" font-size="12">部分可用</text>
        <text x="52" y="210" fill="#4ade80">✓  某开源世界 RPG</text><text x="588" y="210" text-anchor="end" fill="#64748b" font-family="${MONO}" font-size="12">Gold / Proton</text>
        <text x="52" y="244" fill="#4ade80">✓  某单机大作</text><text x="588" y="244" text-anchor="end" fill="#64748b" font-family="${MONO}" font-size="12">Gold / Proton</text>
      </g>
      <rect x="52" y="268" width="536" height="26" rx="8" fill="#0b0f14"/>
      <text x="66" y="286" fill="#94a3b8" font-family="${MONO}" font-size="12">5 / 42 checked · 2 blocked on Linux</text>
    </svg>`)
}

/** 贴吧经典表情 */
export const EMOJIS = {
  '[滑稽]': {
    name: '滑稽',
    uri: svgUri(
      `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 40"><defs><radialGradient id="eg" cx="35%" cy="28%" r="70%"><stop offset="0%" stop-color="#fff099"/><stop offset="70%" stop-color="#ffd23f"/><stop offset="100%" stop-color="#f2aa1d"/></radialGradient></defs><circle cx="20" cy="20" r="18" fill="url(#eg)" stroke="#d98c00" stroke-width="1.3"/><ellipse cx="12" cy="18" rx="4.5" ry="2.6" fill="#fff"/><circle cx="14.2" cy="18" r="1.6" fill="#2b1d0e"/><ellipse cx="28" cy="18" rx="4.5" ry="2.6" fill="#fff"/><circle cx="30.2" cy="18" r="1.6" fill="#2b1d0e"/><path d="M9 14 Q13 11 16 14" stroke="#5a3908" stroke-width="1.6" fill="none" stroke-linecap="round"/><path d="M24 14 Q28 11 31 14" stroke="#5a3908" stroke-width="1.6" fill="none" stroke-linecap="round"/><ellipse cx="9" cy="23" rx="3.2" ry="1.8" fill="#ff7a6b" opacity="0.65"/><ellipse cx="31" cy="23" rx="3.2" ry="1.8" fill="#ff7a6b" opacity="0.65"/><path d="M12 24 Q20 31.5 28 24" stroke="#5a3908" stroke-width="1.9" fill="none" stroke-linecap="round"/></svg>`
    )
  },
  '[怒]': {
    name: '怒',
    uri: svgUri(
      `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 40"><circle cx="20" cy="20" r="18" fill="#ff8c6b" stroke="#c2410c" stroke-width="1.3"/><path d="M9 13 L17 17 M31 13 L23 17" stroke="#450a0a" stroke-width="2.1" stroke-linecap="round"/><circle cx="13" cy="19" r="2.1" fill="#450a0a"/><circle cx="27" cy="19" r="2.1" fill="#450a0a"/><rect x="13" y="25" width="14" height="6" rx="2" fill="#fff" stroke="#450a0a" stroke-width="1.4"/><path d="M17.5 25v6M22.5 25v6" stroke="#450a0a" stroke-width="1.2"/></svg>`
    )
  },
  '[笑眼]': {
    name: '笑眼',
    uri: svgUri(
      `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 40"><circle cx="20" cy="20" r="18" fill="#ffe066" stroke="#d99a00" stroke-width="1.3"/><path d="M10 17 Q14 12 18 17" stroke="#5a3908" stroke-width="2" fill="none" stroke-linecap="round"/><path d="M22 17 Q26 12 30 17" stroke="#5a3908" stroke-width="2" fill="none" stroke-linecap="round"/><path d="M12 23 Q20 31 28 23" stroke="#5a3908" stroke-width="1.9" fill="#fff" stroke-linecap="round"/></svg>`
    )
  },
  '[阴险]': {
    name: '阴险',
    uri: svgUri(
      `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 40"><circle cx="20" cy="20" r="18" fill="#facc15" stroke="#a16207" stroke-width="1.3"/><path d="M10 16 L17 18 L10 19 M30 16 L23 18 L30 19" stroke="#422006" stroke-width="1.8" fill="none"/><path d="M13 26 Q20 29 28 24" stroke="#422006" stroke-width="1.9" fill="none" stroke-linecap="round"/></svg>`
    )
  },
  '[委屈]': {
    name: '委屈',
    uri: svgUri(
      `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 40"><circle cx="20" cy="20" r="18" fill="#fde047" stroke="#ca8a04" stroke-width="1.3"/><circle cx="13" cy="18" r="2.3" fill="#422006"/><circle cx="27" cy="18" r="2.3" fill="#422006"/><circle cx="14" cy="23" r="1.8" fill="#38bdf8"/><path d="M15 28 Q20 24 25 28" stroke="#422006" stroke-width="1.9" fill="none" stroke-linecap="round"/></svg>`
    )
  },
  '[喷]': {
    name: '喷',
    uri: svgUri(
      `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 40"><circle cx="20" cy="20" r="18" fill="#ffd966" stroke="#b45309" stroke-width="1.3"/><path d="M10 15 L16 18 L10 21 M30 15 L24 18 L30 21" stroke="#422006" stroke-width="1.9" fill="none" stroke-linecap="round"/><ellipse cx="20" cy="27" rx="5" ry="4" fill="#991b1b"/></svg>`
    )
  },
  '[doge]': {
    name: 'doge',
    uri: svgUri(
      `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 40"><defs><radialGradient id="dg" cx="40%" cy="30%" r="75%"><stop offset="0%" stop-color="#fde68a"/><stop offset="100%" stop-color="#ca8a04"/></radialGradient></defs><circle cx="20" cy="20" r="18" fill="url(#dg)" stroke="#92400e" stroke-width="1.2"/><path d="M9 15 L7 6 L15 10 Z M31 15 L33 6 L25 10 Z" fill="#b45309"/><circle cx="14" cy="17" r="1.8" fill="#1c1004"/><circle cx="26" cy="17" r="1.8" fill="#1c1004"/><ellipse cx="20" cy="24" rx="4.2" ry="3" fill="#3f2a0c"/><path d="M14 29 Q20 33 26 29" stroke="#3f2a0c" stroke-width="1.6" fill="none" stroke-linecap="round"/></svg>`
    )
  },
  '[茶]': {
    name: '茶',
    uri: svgUri(
      `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 40"><circle cx="20" cy="20" r="18" fill="#bbf7d0" stroke="#15803d" stroke-width="1.3"/><path d="M10 16 Q14 13 18 16 M22 16 Q26 13 30 16" stroke="#14532d" stroke-width="1.9" fill="none" stroke-linecap="round"/><path d="M12 25 Q20 30 28 25" stroke="#14532d" stroke-width="1.9" fill="none" stroke-linecap="round"/><path d="M22 9 q4 -3 6 0" stroke="#15803d" stroke-width="1.4" fill="none" stroke-linecap="round"/></svg>`
    )
  }
}

/** 将文本中的 [表情] 码替换为内联图片（文本先做 XML 转义）。 */
export function richText(text) {
  let safe = escapeXml(text || '')
  Object.keys(EMOJIS).forEach((code) => {
    const e = EMOJIS[code]
    safe = safe.split(code).join(`<img class="rich-emoji" src="${e.uri}" alt="${e.name}" title="${e.name}">`)
  })
  return safe
}

export function levelTier(level) {
  if (level >= 16) return 'tier-purple'
  if (level >= 10) return 'tier-gold'
  if (level >= 4) return 'tier-blue'
  return 'tier-green'
}
