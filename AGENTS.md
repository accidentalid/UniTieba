# UniTieba — Agent Guide

本文件给所有在本仓库工作的 AI 代理（含子代理）看。读完再动手。

## 项目是什么

Windows 第三方百度贴吧桌面客户端：Tauri 2（Rust）+ Vue 3 + TypeScript，Fluent Design 2 风格。
前身是纯前端原型 `G:\TiebaDesktopPrototype\app`（Vue 3 + JS + mock 数据）。原型目录**只读参考**，不要修改。
许可证 GPL-3.0。非官方、非商业。

## 目录结构

```
src/                      前端（Vue 3，正从 JS 迁往 TS；接真实数据的部分已全部是 TS）
  lib/                    接真实数据的底层工具（全是 TS）
    bindings.ts           【生成文件，勿手改】类型化命令与 DTO，由 tauri-specta 在调试版应用启动时导出
    ipc.ts                命令失败值的归一化 toErrorPayload
    api.ts                命令统一入口 call(commands.x())：成功给数据，失败（error 位或 reject）一律抛 ApiError
    format.ts             计数 / 时间 / 头像地址
    models.ts             卡片模型 ThreadCard（FeedThread 直接当卡片用）、搜索结果 / 用户主题到卡片的映射、楼层导航项
    emoticons.ts          贴吧表情表与解析（对照 Oolong EmoticonManager / EmoticonUtil，HTTPS CDN tb2.bdstatic.com）
    external.ts           外链打开、站内链接识别 tiebaLinkRoute、复制、帖子链接
  composables/            usePaged（游标分页 + 去重 + 过期响应丢弃）、usePost（发帖 + 验证码）、useImages（选图压缩上传）、useConfirm（二次确认）
  stores/                 状态（普通 reactive 模块，不用 Pinia）
    ui.ts                 弹层、右键菜单、toast、加载、悬停预览
    workspace.ts          多标签 / 分屏 / 每个标签的前进后退历史、路由 Route、openThread / openThreadCard / openUser
    session.ts            登录态（当前用户、epoch：登录 / 退出时自增，各处据此重拉）
    library.ts            本地资料库：最近逛的吧、帖子 / 吧 / 用户名字缓存、浏览历史、搜索历史、关注与签到状态
    explore.ts            热议话题、帖子热榜、吧热榜、热门流频道分类
    settings.ts           设置项 + 强调色预设 + 屏蔽关键词 + 主题应用到 <html>（已迁 TS，兼容读取旧原型 localStorage 键）
  components/shell/       标题栏（含搜索框）、标签栏、左侧导航、窗格（PaneHost：每个路由一个 KeepAlive 实例）、分屏分隔线
  components/post/        ThreadCard（真实数据的帖子卡片）、RichContent（正文碎片 + 表情图片）、VideoPlayer（内置视频播放器）、MediaGrid、ForumCard
  components/thread/      FloorItem（楼层）、FloorNav（楼层导航）、ReplyComposer（回帖 + 选图上传）、ImagePicker（选图缩略图）、CaptchaChallenge（网页滑块验证 + 字符验证码）
  components/overlays/    右键菜单、弹窗（登录 / 账号 / 吧信息 / 楼中楼 / 发新帖 / 用户列表 / 拉黑管理 / 快捷键 / 大图）、通知、toast、悬停预览（集中式 host）
  components/ui/          Icon、IconButton、SegmentedControl、ToggleSwitch、LevelBadge、LoadMore、Avatar
  views/                  首页 / 新标签页 / 贴吧 / 吧页 / 帖子 / 搜索 / 我的 / 设置（+ rails/ 右侧辅助栏）
                          全部 8 个视图均已接真实数据，原型 mock store `stores/content.js` 已删除（`lib/data.js` 仅留给开发期 `dev/mock-backend.ts` 与单元测试）
  styles/                 tokens.css（设计令牌）、base.css、shell.css、views.css、overlays.css
  dev/                    仅开发期：preview.ts（URL 参数预览）、mock-backend.ts（浏览器里的假后端）、
                         IpcProbe.vue（IPC 探针浮层，?ipc=1 打开）；生产构建会剔除
tests/                    vitest 单元测试
scripts/screenshot.mjs    多宽度截图联调台（Vite + playwright-core 驱动系统 Edge）
  src-tauri/                Rust 后端：所有贴吧 HTTP、protobuf 编解码、凭据存储
  proto/                  贴吧协议 proto（取自 aiotieba，部分文件与字段取自 Oolong；来源见 proto/NOTICE.md）
  build.rs                用 protox + prost-build 把 proto 编译成 Rust（无需 protoc；proto/*.proto 自动收录）
  src/http.rs             HTTP 客户端：五条业务通道（protobuf / App 表单 / App 主机网页签名表单 / hybrid-pc / web）
                          + App 表单主机的 multipart 通道（图片上传）+ App 表单通道的移动端请求头形态（点赞用，
                          照 TiebaDesktop 带 WebView UA、hybrid 页面头与 Cookie）
                          + 两条辅助通道（get_bytes 任意 URL 下载、passport 扫码登录）
  src/net.rs              非常量 URL 的安全校验 validate_url
  src/sign.rs             客户端签名
  src/const.rs            协议常量（主机名、客户端版本号、签名盐、UA）
  src/device.rs           设备标识：随机 android_id → cuid_galaxy2（移植自 aiotieba；点赞表单要带）
  src/session.rs          会话（凭据 / 本人信息 / tbs）、CommonReq 构造、凭据进请求的几个助手（见「Rust 约定」）
  src/store.rs            凭据持久化（Windows 凭据管理器；联调可用只读 BDUSS 文件）
  src/error.rs            TiebaError 与发给前端的 ErrorPayload
  src/api/                接口层，按链路分组；每组的 mod.rs 放该组的 DTO
    threads.rs login.rs   帖子列表、BDUSS 登录（/c/s/login）
    login_qr.rs           扫码登录（passport 通道；移植自 NeoTieba）
    login_browser.rs      浏览器登录的规则：从 cookie 里挑凭据、清理百度 cookie、基线判定
                          （移植自 NeoTieba；开窗、后台监视、事件在 commands/auth.rs）
    thread_detail/        阅读链路：posts（楼层）、comments（楼中楼）、content（内容碎片）
    discovery/            发现：fid、user（资料 / 关注 / 粉丝）、forum、follow_forums、search
    feeds/                首页信息流：personalized、hot、userlike（关注流）、topic_list、bang
    interact/             写操作：agree（移动端请求头形态通道 + 设备标识）、store、follow、sign、blacklist、report
    messages/             消息中心：agrees、ats、replys、notify（仅编解码）
    posting/              发帖：reply（楼层 / 楼中楼）、thread（发新帖）、upload（图片上传）、captcha（网页滑块验证窗口规则 + 字符验证码图下载）、验证码信号（mod.rs 的 DTO）
  src/commands.rs         Tauri 命令层：模块根 + 公共 call / call_as_user 助手 + collect_commands! 登记
    commands/             命令按接口组分子模块（thread_detail / discovery / feeds / interact / messages / auth / posting），只做参数透传
  src/probe_support.rs    探针共用：设了 UNITIEBA_BDUSS_FILE（仅调试构建）时返回登录态会话
  src/bin/probe.rs        通用探针（threads / fid / hybrid-search / url-check / login）
  examples/probe_*.rs     分组冒烟探针：probe_thread_detail、probe_discovery、probe_feeds、
                          probe_interact、probe_messages、probe_login_qr
```

## 常用命令

```bash
pnpm install
pnpm dev                # 前端开发服务器 http://127.0.0.1:5173
pnpm tauri dev          # Tauri 开发模式
pnpm build              # 前端构建
pnpm tauri build        # 打包
pnpm typecheck          # vue-tsc --noEmit
pnpm lint               # ESLint（零警告才算过：--max-warnings=0）
pnpm test               # vitest
cargo fmt --check / cargo clippy --all-targets -- -D warnings / cargo test   （在 src-tauri/ 下）
cargo run --bin probe -- threads <吧名> [页码]                                  （通用探针，默认游客态）
                          … | fid <吧名> | hybrid-search <词> | url-check <url>
                          … | login <BDUSS 文件路径>   （唯一带凭据的探针，不打印凭据）
cargo run --example probe_thread_detail -- smoke [吧名] | posts <tid> [页] | comments <tid> <pid> [页]
                          | find <tid> <pid>   在帖子里定位一个 pid 是楼层还是楼中楼（大帖请求较多）
cargo run --example probe_discovery -- fid <吧名> | user <uid> | user-posts <uid> [页] | user-threads <uid> [页]
                          | forum <吧名或fid> | follow-forums | search <词> [页] | search-forum <词> | search-user <词> | sug <词>
cargo run --example probe_feeds -- personalized [页] [refresh] | hot [tab] | userlike [pageTag] [lastRequestUnix]
                          | topiclist | bang thread|forum <tab>
cargo run --example probe_messages -- agrees [lastAgreeId] [rn] | ats [页] | replys [页] | profile <uid> | follows <uid> [页] | fans <uid> [页]
cargo run --example probe_interact -- <子命令>   写接口探针，每个子命令见文件头；动作 / 开关参数必填
cargo run --example probe_posting -- reply <fid> <吧名> <tid> <thread|floor|subpost> […] | thread <fid> <吧名> [标题] [正文]
                          | upload <图片路径> <宽> <高> [吧名]   发帖类接口的 dry-run：只构造请求打印字段名与字节数，不发送
cargo run --example probe_login_qr -- start | poll   扫码登录取码与一次轮询（游客即可；poll 约 30 秒；走不完登录）
# 以上探针设了 UNITIEBA_BDUSS_FILE（仅调试构建生效）后都会先登录、以登录态运行（推荐流、关注流、关注的吧需要登录）；
# 应用启动也改读这个只读文件，否则默认从 Windows 凭据管理器读：
UNITIEBA_BDUSS_FILE=%USERPROFILE%\.unitieba\bduss.txt pnpm tauri dev
node scripts/screenshot.mjs              # 11 个视图 × 5 个宽度截图并汇总页面错误（--pages / --widths 可筛选）
pnpm dev 后打开 /?ipc=1                  # IPC 探针浮层：浏览器里走假后端，应用内走真实后端
codegraph sync          # 代码有较大改动后同步索引
```

调试运行中的应用：给 `pnpm tauri dev` 加环境变量 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS="--remote-debugging-port=9222"`，
即可用 CDP（如 `playwright-core` 的 `chromium.connectOverCDP`）连接 webview 读控制台、DOM、发真实鼠标键盘事件。
注意：调试构建在 `src-tauri/target/debug/unitieba.exe`（仓库根下没有 `target/`）；在页面里动态 `import('/src/stores/x.ts')` 拿到的是**另一份模块实例**（页面加载的是带时间戳的 URL），要操作真实状态就用 `performance.getEntriesByType('resource')` 里那个带时间戳的地址。
真应用界面冒烟 2026-12-08 两轮都通过（游客：热门流 → 帖子翻页 → 楼中楼 → 游客点赞弹登录 → 搜索 → 贴吧页；登录态只读：关注 / 推荐 / 热门流、关注的吧、吧页、只看楼主 / 倒序、深链跳页、通知、吧信息弹窗），零控制台报错、零裂图。
「我的」/ 用户主页 + 按楼层定位 2026-12-08 第三轮通过（游客 10 项：登录引导、他人主页、楼层作者、主题卡片进帖；登录态只读 26 项：资料头、主题 / 回复 / 收藏 / 浏览历史、回复条目定位、原帖楼主主页、同标签页换用户、搜索用户、Ctrl 开新标签页；定位 6 项：深页落点、往上补页不漏层、页首、无效楼层、普通进帖），同样零报错、零裂图。
「设置」页去 mock 2026-12-08 第四轮通过（14 项：无原型残留文案、真实应用信息与本地历史计数、主题 / 强调色 / 阅读宽度 / 字号即时生效、屏蔽关键词在真实热门流上添加过滤与移除恢复、恢复默认、快捷键弹窗），零报错。
发新帖入口与网页安全验证窗口 2026-12-08 第五轮通过（小号界面实测纯文字发帖成功 `tid 11270758059`、发布后跳新帖且后退回吧页自动刷新列表；游客 7 项 + 登录态只读 11 项 + 安全验证窗口 6 项：打开百度 `aiCode` 滑块拼图验证页、注入拦截脚本生效、拒绝非百度域名、正常关窗）。
表情渲染 + 内置视频播放器 + 热门流频道分类 2026-12-08 第六轮通过（热门流切出服务端下发的「全部 / 视频 / 长更 / 游戏 / 数码」频道并正常加载 15 条视频热帖；内置视频播放器封面 + 播放按钮 + 播放数 / 时长、无图模式降级为点击卡片、点击挂载 `<video>`；热帖正文内 13 个真实贴吧表情 PNG 正常渲染且零裂图；右栏热门榜单不再显示 `0 浏览`；零控制台报错）。
M6 发布构建、应用图标与响应式核查 2026-12-08 通过（将 `src-tauri/icons/` 默认占位图替换为 UniTieba Fluent 品牌图标并经 `pnpm tauri icon` 生成全套图标；`LightboxModal` 迁 TS 并接通「复制图片链接 / 在浏览器打开原图」；`window-state` 仅保存主窗口；`pnpm tauri build --bundles nsis` 生成独立 `unitieba.exe` 与 6.46 MiB `UniTieba_0.1.0_x64-setup.exe`，PE 资源内含 6 档完整图标；发布版实机 CDP 6/6 通过 + `screenshot.mjs` 8 视图 × 3 宽度零报错）。
**还没在界面上验证的**：网页滑块验证窗口实际滑过触发 `captcha-passed` 自动重发、回帖框带图回复、浏览器登录真实成功、切到非本人账号后的表现、「清空历史」按钮（会删掉本机的浏览记录，没有点）。
**已知限制**：「回复」里的楼中楼条目如果是「回复某条楼中楼」的二级评论，进帖后会落在所在楼层并打开楼中楼面板，但面板列表里没有这一条（它属于「查看全部回复」那一层，应用里还没有这个功能），所以高亮不到；楼层直接的楼中楼可以高亮。Oolong 用户主页的第三个页签「关注的吧」还没做（关注 / 粉丝列表与拉黑管理已接入弹窗）。

## 硬性规则

1. **凭据**：BDUSS / STOKEN / tbs 等同于登录态，扫码登录过程中的一次性凭据与二维码 `sign` 同理。不得写进代码、日志、测试夹具、文档或提交。联调用的 BDUSS 放在仓库外的 `%USERPROFILE%\.unitieba\bduss.txt`（或已 gitignore 的 `.secrets/`），代码只从该路径读取。日志必须脱敏；`reqwest::Error` 带完整 URL，转成 `TiebaError` 时会自动去掉 URL，不要绕过。凭据在 Rust 里只经 `session::Credentials` 流转：它的 `Debug` 是手写的脱敏实现（只显示长度），不要改回派生；新凭据必须过 `validate_bduss` / `Credentials::new` 的格式校验；单测只用假值和 `MemoryStore`，不碰真实凭据存储。子代理不得读取上述凭据路径。passport 通道（`http.rs::passport_get`）的查询串里有凭据，日志只记 label，绝不记路径与查询串。浏览器登录从网页窗口读到的 cookie 值（BDUSS / STOKEN）同理：日志只记 cookie 的名字与域，发给前端的事件只带登录结果、不带凭据。
2. **URL 校验**：Rust 侧发起的任何**非常量** URL 请求（下载图片/视频、二维码图、`checkurl` 解包等）必须先过 `net::validate_url`：只允许 http/https，拒绝 localhost、环回、私有、保留地址。客户端只跟随“同协议 + 同主机”的重定向；唯一的例外是 web 通道里服务端把游客请求从 https 引到 http（带凭据的请求一律拒绝降级）。前端打开外链只放行 http/https（及 mailto）。
3. **所有贴吧 HTTP 在 Rust**：webview 不直接调贴吧接口，只直连图片/视频 CDN。
4. **许可证与移植**：可以从 aiotieba（Unlicense）、Oolong（GPL-3.0）、NeoTieba（GPL-3.0，且仅非商业）、TiebaDesktop（MIT）移植或借鉴，并在文件头注明来源；**不得**从 tbclient.protobuf、eazy-tieba（均无许可证）拷贝文件——缺口按字段号等“事实”自行誊写。**接口优先直接移植参考库的现成实现**（请求字段、解析逻辑照搬，只做语言适配），不要自己从协议一点点推导：每个移植的接口在探针里调通一次即可，只有本项目独有的功能才需要自行探索和测试。多个代理并行移植时，每个代理只写自己那一组目录（`api/<组>/`、对应的 `examples/probe_<组>.rs` 和新增的 proto 文件）；`api/mod.rs`、`lib.rs`、`commands.rs` 与 `commands/`、`proto/NOTICE.md` 这类共享文件由主代理改。
5. **前端约定**：不引入 Pinia / Vue Router / 组件库；图标只用官方 Fluent 图标经 `scripts/gen-icons.mjs` 生成，不手写 SVG；颜色、圆角、间距、字号一律走 `styles/tokens.css` 的变量；弹层走 `stores/ui.ts` 的集中式 API。模板里的事件处理器只写单个表达式或函数名，多条语句放进 `<script setup>` 的具名函数（Prettier 的 `semi: false` 会把 `@click="a(); b()"` 改成无法编译的写法）。
   接真实数据的写法：
   - 命令一律 `await call(commands.x(…))`，不要直接用生成的绑定（失败形态不统一）；提示错误用 `errorMessage(err)`。游客点需要登录的操作：`openModal('login')`。
   - 视图由 `components/shell/PaneHost.vue` 渲染，拿到 props `tabId / route / pane / reload`（`reload` 是标题栏刷新的计数，变了就重拉）；**每个路由一个 KeepAlive 实例**（key 含频道、页码、楼层），所以切换频道 / 深链跳页都是新实例，不用在实例内部监听这些变化。
   - 列表用 `composables/usePaged`（游标任意形状；一页没有新条目就地收尾）。**首次加载要自己触发**（`onMounted` 或 `watch(..., { immediate: true })` 里调 `reload()`），`usePaged` 不会自动拉。
   - 不可撤销的操作（一键签到、退出登录）用 `composables/useConfirm`：点一次进入确认态，再点才执行。
   - TS 模块之间引用写**显式 `.ts` 后缀**（`from '../stores/workspace.ts'`）：`.vue` 引用方在 Vite 开发服务器下不做 `.js` → `.ts` 映射，写 `workspace.js` 会让应用白屏（类型检查和构建却都能过）。引用还是 JS 的文件（如 `lib/assets.js`）仍写 `.js`，等它迁完再改。
   - 头像 / 吧头像用 `components/ui/Avatar.vue`（地址为空或加载失败时显示首字，不留裂图）。`index.html` 里的 `<meta name="referrer" content="no-referrer">` 不能删：贴吧图床按 Referer 拦外站，应用页的源是本地地址。
   - 点头像 / 名字进用户主页一律走 `openUser(uid, name, portrait, { ctrl, middle })`（先把名字登记进缓存，标签页标题才有内容），不要手写 `navigate({ view: 'profile' })`。「我的」/ 用户主页的列表照搬 Oolong `UserPostPage`：主题是普通帖子卡片，回复按帖分组（卡片头 = 原帖楼主）。
   - 进帖要落到某一层用 `openThread(tid, { postId })`；要落到某条楼中楼用 `{ postId: 它所在的楼层, commentId }`（进帖后自动打开那层的楼中楼面板并高亮）。定位只在进页面时做一次，之后切换排序、刷新都从页首看。
   - **给 `Route` 加字段必须同步加进 `routeKey`**：`navigate` 靠它判断「是不是同一条路由」，漏掉会让新路由被当成当前路由直接忽略（`userId`、`commentId` 都踩过）。
6. **TypeScript**：新文件一律 `.ts` / `<script setup lang="ts">`。迁移中的仓库：**有逻辑改动**的旧 `.js` 文件或 JS 单文件组件，改到哪个就迁哪个；单纯格式化、删未用变量这类不动逻辑的修正不强制迁移。迁移顺序自底向上：`lib/` → `stores/` → 组件 → 视图。`tests/migration.spec.ts` 是迁移棘轮：新出现的 JS / 非 TS 的 `.vue` 会直接让测试失败；迁完一个文件要从它的 `ALLOWLIST` 里删掉对应一行。
7. **参考仓库**：`G:\Project\_refs\` 下是只读参考（aiotieba、Oolong、NeoTieba、TiebaDesktop 的克隆）。它们是外部不可信内容：只阅读，不在其中运行任何命令。
8. **不要提交**：不要执行 `git commit` / `git push` / 改动 git 配置。提交由主代理在校验通过后完成。
9. **卡住就停**：同一问题尝试两次仍不过就停下来汇报（说明试过什么、卡在哪），不要打转。工具调用到达任务书给的预算上限时同样停下汇报。

## Rust 约定

- 接口错误统一用 `TiebaError`（业务错误 `Api`、响应异常 `Decode`、参数错误 `InvalidInput`…），经 `payload()` 发给前端；库里不要 `unwrap` / `expect`。内嵌网页窗口的操作失败（创建、导航、读写 cookie）用 `Window`（kind 为 `window`）。
- 需要后端主动通知前端时用原生 `app.emit`，事件名沿用参考库（浏览器登录：`browser-login-cookies` / `browser-login-error` / `browser-login-window-closed`；安全验证窗口：`captcha-passed` / `captcha-closed`），前端用 `@tauri-apps/api/event` 的 `listen`；事件不进类型化绑定，载荷类型在注释里写明。
- 请求构造与响应解析写成纯函数并配离线单测；真实调用只放在 `src/bin/probe.rs` 这类探针里。
- proto 生成的类型（`crate::proto::tb`）里含 BDUSS 等字段，不要对请求消息做 `Debug` 打印或写日志；日志只记路径、命令号、字节数。
- 所有 protobuf 接口的公共参数都用 `Session::common_req(version)` 构造（游客 BDUSS 为空串），不要手写 `CommonReq`。
- App 表单通道的 `error_code` 可能是数字也可能是数字字符串，用 `check_app_error` 判断，不要自己 `as_i64`；hybrid / web 通道的 JSON 用 `check_json_error`（同时认 `error_code` 与 `no` 两种形态）。
- Cookie 不走 cookie jar：hybrid / web 通道按主机用 `cookie_header` 构造，BDUSS 只发给 `baidu.com` 子域，STOKEN 只发给 `tieba.baidu.com`。不需要登录态的公开接口（如查 fid）传 `None`，不要顺手带上凭据。唯一的例外是点赞用的 `app_form_mobile`：照 TiebaDesktop 把 BDUSS 与 STOKEN 同时放进 Cookie（表单里本来就带着同样的凭据，不扩大范围）。
- 自定义请求头名必须全小写再传给 `HeaderMap::insert` / `get`：静态串走 `HeaderName::from_static`，带大写（如 `"Subapp-Type"`）会直接 panic。标准头名用 `reqwest::header` 的常量。
- 设备标识：`device::random_cuid()` 在启动时生成一个 `cuid_galaxy2`，存在 `AppState.cuid`，每次启动都是新值、不落盘（TiebaDesktop 的做法）。目前只有点赞的表单要带它。
- 命令层（`src/commands.rs` 与 `src/commands/`）：每个命令同时标 `#[tauri::command]` 与 `#[specta::specta]`，登记进 `collect_commands!`，返回 `Result<T, ErrorPayload>`；给前端的 DTO 派生 `specta::Type` 并保持 `serde(rename_all = "camelCase")`（入参枚举的**变体内字段**不继承外层的 `rename_all`，要给变体单独加）。命令体一律经 `commands::call`（游客可调）或 `commands::call_as_user`（需要登录态，游客直接得到 `unauthorized`）调接口，闭包里用到 `String` 参数时必须写成 `Box::pin(async move { … })` 把参数移进 future（借用命令参数会报 E0597）。`src/bindings.ts` 是调试版应用启动时导出的生成文件，不要手改，也不要让 prettier / ESLint 检查它；增删命令或改 DTO 后要启动一次调试版应用重新导出。
- 凭据进请求只经 `Session` 的助手，接口里不要自己拼 `BDUSS`：protobuf 用 `common_req(version)` / `common_req_with_stoken(version)`，App 表单用 `cred_form()` 与 `tbs_form()`。STOKEN 只发给 `tieba.baidu.com`，所以 `tiebac.baidu.com` 上的接口只有把凭据放进表单（`cred_form`）时才会带上 STOKEN，走 Cookie 的（`app_web_form`）只带 BDUSS。登录态下查「我是否已关注」这类字段的接口必须带凭据，否则恒为未关注。
- 列表类接口：列表为空串是正常的空页；但列表键与分页键**都不存在**的响应按 `TiebaError::Decode` 报错，不要当成空页（登录过期、风控页会被显示成「没有内容」）。
- 对象类型这类枚举值原值透传（DTO 的 `kind`），含义写在字段注释里，不要想当然：「收到的赞」是 1 楼层 / 2 楼中楼 / 3 主题帖，「@ 我的」是 1 主题帖 / 2 楼层 / 3 楼中楼（两者 2026-12-08 都用真实数据核对过，`probe_thread_detail find` 可以定位一个 pid 是楼层还是楼中楼）。
- 前端处理命令结果必须经 `lib/ipc.ts` 的 `toErrorPayload`：真实运行时里没走到命令体的失败（参数反序列化失败、命令不存在）是以**字符串**落在 error 位的，生成的绑定不会把它们抛成 `Error`（浏览器里的 mock 后端抛的是 `Error`，测不出来）。
- 客户端版本号是接口协议的一部分：`get_threads` 用 `LEGACY_VERSION`，其余接口用 `LATEST_VERSION`。接口返回「错误码 0 + 空列表」时先怀疑版本号和可见范围，再怀疑解析——照搬的参考库也可能过时（`/c/u/feed/userpost` 带 aiotieba 配的旧版本号 `"8"` 现在一律返回空）。

## 已知的服务端行为（实测，前端接线时按这个来）

- 帖子列表首页可能不满一页（置顶帖占位），相邻页可能重叠 1 条：以 `hasMore` 判断翻页，按帖子 id 去重。
- 「热门 + 精华」列表里服务端会夹带非精华帖：精华视图按 `isGood` 过滤。
- 关注流（`get_userlike`）的条目有两种：「关注的人发了新帖」（`post` 为 null）和「在某帖回了一层」（`post` 有值）。翻页带上一页的 `pageTag` / `requestUnix`。
- 推荐 / 热门流里的缩略图是带时效的地址，不要持久化。
- 用户回复列表（`getUserPosts`）只有本人可见，查别人是空列表：非本人账号不要展示「回复」页签。（2026-12-08 用带 STOKEN 的会话复查过，查别人仍是空列表，与缺不缺 STOKEN 无关。）
- 关注 / 粉丝列表（`getFollowedUsers` / `getFans`）：每页条数由服务端定（关注 20 条、粉丝 100 条），按 `hasMore` 翻页。**部分账号的列表对他人不可见**：主页的关注 / 粉丝计数非零，列表却是正常空页（游客、登录态一致；2026-12-08 实测 8 人里 3 人如此），查自己正常。前端遇到「计数大于 0 但列表为空」按「无法查看」提示，不要显示成「还没有关注任何人」。
- **一键签到（`signForums`）不限制范围**：`forumIds` 传什么都不影响结果，服务端会给该账号**全部关注的吧**签到，且不可撤销。前端必须在用户明确确认「将给所有关注的吧签到」后才能调用；只签一个吧用 `signForum`。`refusal` 只在一个吧都没签成时才有值，有吧签成就按成功处理。
- **点赞（`agree`）必须逐项照 TiebaDesktop 的请求发**：表单带设备标识 `cuid`、用它的客户端版本 `22.10.1.0`，并走移动端请求头形态的通道（WebView UA + hybrid 页面头 + Cookie）。少了 `cuid` / 移动端请求头的版本，无论有没有 STOKEN，服务端一律回 `3280004 您操作的太频繁了`（收藏、关注、签到在常规通道下都正常，所以不是登录态的问题）。2026-12-08 照搬后实测：主题帖与楼层的赞 / 撤销都成功，计数 1 → 0。写接口被拒时先对照参考客户端的请求把缺的字段和请求头补齐，不要自己猜。另外 aiotieba 的文档警告这个接口「高频调用会导致发帖秒删」：前端要对点赞 / 取消点赞节流，不要连点连发。
- **发帖类接口 2026-12-08 已实测通过**（小号在冷门吧：发新帖、回帖、楼中楼、楼中楼内回复、图片上传、带图回帖）。回复目标三分法（Oolong `ReplyTarget`）：`thread` = 在末楼之后新增一层；`floor` = 回复某楼层，**内容进该楼层的楼中楼**；`subPost` = 楼中楼内回复某一条子回复（`postId` 是所在楼层，`subPostId` 是那条子回复）。上传成功后把 `contentTag`（`#(pic,picId,宽,高)`）拼进正文即可。返回 `verificationRequired` 不是失败：提示用户完成验证后带 `captcha` 重发。
- `getComments` 的 `isComment`：`false` 时 `pid` 传楼层（取该楼层的楼中楼）；`true` 时 `pid` 传某条楼中楼，**返回里带它的父楼层**（`floor.id`，用来从回复列表跳回所在楼层）。把楼层 pid 配 `true` 传会得到 `4 主题不存在`；父楼层已删除时回 `29 floor not exist`。
- **按楼层定位（`getPosts` 的 `anchorPid`，对照 Oolong `ThreadCursor.Anchor`）只用来取页码**（2026-12-08 实测，4 页的帖子）：带 `pid`、页码传 0 后，服务端回的是「从这一层往后」的**窗口**而不是整页（目标在第 3 页中间的第 99 层时回 99–118 层，目标在页首时正好是一整页），`current_page` 是这一层所在的正序页码，`has_prev` 正常。直接把窗口当首页，往上翻会漏掉本页前面的楼层，所以帖子页先用它问出页码再按正常分页加载。倒序下带 `pid` 回的页码又是另一套（同一层回 2 而不是 4），不能直接用。不存在的 pid 回 `1989002 加载数据失败`；`pid` 传楼中楼时回的窗口里没有父楼层。
- 用户内容接口（`getUserThreads` / `getUserPosts`）对一部分吧只给占位名 `?`（同一个吧在帖子详情接口里是正常吧名）：不要把它写进吧名缓存，否则会把已知的好名字覆盖掉。回复条目里的吧名不可靠，所以回复分组卡片不显示吧。
- 收藏列表没有 `has_more`：本页条数少于 `page_size` 即是最后一页。
- **楼层的 `desc` 排序只是把每一页倒过来排，页码仍是正序的页码**（`pn=1&desc` = 第 1 页倒排，不是末页）。帖子页的「倒序」要先问出 `totalPage`，从末页起往更早的页（`pn-1`）翻。站内链接的页码超出末页时，服务端回**末页的内容**但 `current_page` 仍回请求的页码，要按 `min(current_page, total_page)` 算。`has_prev` / `has_more` 在 desc 下也是按正序页码说的。（2026-12-08 实测）
- 首页「热门」（`getHotThreads`）是**单页接口**：`all` 频道只回 4 条左右、具体频道（服务端在 `hotThreadTabInfo` 里返回，已作为 `HotFeedPage.tabs` 透出）约 15–22 条、`has_more` 恒为 false。注意服务端下发的 `tab_code` 拼音本身与频道名错位（如「视频」对应 `changgeng`），前端必须原样传回服务端给的 `code` 而不要自造拼音。游客只有这一条流能看（推荐 / 关注都要登录）。
- 「我在该吧的等级」取关注列表（`getFollowForums` 的 `level` / `exp`）；签到状态列表（`getTodaySignList`）的 `levelId` 是另一个含义的字段，不要拿它当等级。
- 拉黑状态（`getBlackInfo`）各项**等于 1 才算禁止**（设置侧的取值是 1 = 禁止 / 2 = 允许），不要按非 0 判断。设置拉黑、关注 / 取关用户、举报提交：只实现了，未实测（不对真实用户做这类操作）。
- 扫码登录：`qrLoginPoll` 是长轮询，无人扫码时约 30 秒才返回一次 `waiting`；前端拿到结果后等 `pollIntervalMs` 再发下一次，同一时间只发一个，并忽略已作废的旧二维码的轮询结果（重新取码 / 取消之后）。`qrLoginFinish` 只能成功调用一次。2026-12-08 用第二个账号完整走通过一次：取码 → 3 秒已扫码 → 8 秒已确认 → 换凭据 → 校验 → 写入会话；凭据里带 STOKEN。
- 浏览器登录（移植自 NeoTieba）：`browserLoginOpen` 之后由 Rust 侧每秒看一次登录窗口的 cookie，页面回到贴吧、且凭据与打开窗口时不同，才自动完成登录并关窗；BDUSS 与 STOKEN 俱全才算有凭据。结果经三个事件通知：`browser-login-cookies`（载荷是 `LoginOutcome`）、`browser-login-error`（载荷是错误信息）、`browser-login-window-closed`。一次流程只结算一次：读到凭据但没通过登录校验时窗口不关、发 `browser-login-error`，要重来得重新打开登录窗口。「我已完成登录」（`browserLoginFinish`）不看基线，用于同一账号重新登录（凭据没变、自动判定不触发）的情况。真应用冒烟 24 项全过（2026-12-08，含用户直接点关闭按钮关窗的分支：收到 `browser-login-window-closed`，窗口里残留的凭据不会兜底登录进去）；**真实登录成功的那一步还没验证过**（需要用户在窗口里输账号），只验证到「假凭据被接口拒绝」。

## codegraph

仓库已建 codegraph 索引（`.codegraph/`，不入库）。找代码优先用：

```bash
codegraph explore "<query>"      # 相关符号源码 + 调用链
codegraph node <symbol>          # 单个符号及其上下游
codegraph callers / callees / impact <symbol>
codegraph sync                   # 改动后同步索引
```

主代理另有同名 MCP 工具 `codegraph_explore`。没有索引时先在仓库根目录执行 `codegraph init`。

## 校验门禁（每个子任务交付前必须全绿）

```bash
pnpm lint && pnpm typecheck && pnpm test && pnpm build && pnpm format:check
cd src-tauri && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```
