# UniTieba — Agent Guide

本文件给所有在本仓库工作的 AI 代理（含子代理）看。读完再动手。

## 项目是什么

Windows 第三方百度贴吧桌面客户端：Tauri 2（Rust）+ Vue 3 + TypeScript，Fluent Design 2 风格。
前身是纯前端原型 `G:\TiebaDesktopPrototype\app`（Vue 3 + JS + mock 数据）。原型目录**只读参考**，不要修改。
许可证 GPL-3.0。非官方、非商业。

## 目录结构

```
src/                      前端（Vue 3，正从 JS 迁往 TS）
  stores/                 状态（普通 reactive 模块，不用 Pinia）
    ui.ts                 弹层、右键菜单、toast、加载、悬停预览
    workspace.js          多标签 / 分屏 / 每个标签的前进后退历史
    settings.js           设置项 + 主题应用到 <html>
    content.js            业务状态（关注/签到、收藏、历史、消息、屏蔽…）
  components/shell/       标题栏、标签栏、左侧导航、窗格、分屏分隔线
  components/post/        帖子卡片、图片网格、贴吧卡片
  components/thread/      楼层导航、回复框
  components/overlays/    右键菜单、弹窗、通知、toast、悬停预览（集中式 host）
  components/ui/          Icon、IconButton、SegmentedControl、ToggleSwitch、LevelBadge
  views/                  首页 / 新标签页 / 贴吧 / 吧页 / 帖子 / 搜索 / 我的 / 设置（+ rails/ 右侧辅助栏）
  styles/                 tokens.css（设计令牌）、base.css、shell.css、views.css、overlays.css
  lib/                    图标生成产物、品牌、格式化工具；ipc.ts（命令失败值的归一化 toErrorPayload）
  bindings.ts             【生成文件，勿手改】类型化命令与 DTO，由 tauri-specta 在调试版应用启动时导出
  dev/                    仅开发期：preview.ts（URL 参数预览）、mock-backend.ts（浏览器里的假后端）、
                         IpcProbe.vue（IPC 探针浮层，?ipc=1 打开）；生产构建会剔除
tests/                    vitest 单元测试
scripts/screenshot.mjs    多宽度截图联调台（Vite + playwright-core 驱动系统 Edge）
src-tauri/                Rust 后端：所有贴吧 HTTP、protobuf 编解码、凭据存储
  proto/                  贴吧协议 proto（取自 aiotieba，来源见 proto/NOTICE.md）
  build.rs                用 protox + prost-build 把 proto 编译成 Rust（无需 protoc）
  src/http.rs             HTTP 客户端：四条通道（protobuf / App 表单 / hybrid-pc / web）
  src/net.rs              非常量 URL 的安全校验 validate_url
  src/sign.rs             客户端签名
  src/session.rs          会话（凭据 / 本人信息 / tbs）与 CommonReq 构造
  src/store.rs            凭据持久化（Windows 凭据管理器；联调可用只读 BDUSS 文件）
  src/api/                各接口封装，一个文件一个接口（threads、login…）
  src/commands.rs         Tauri 命令层：把 api 封装成类型化命令（登记在 collect_commands!）
  src/bin/probe.rs        真实调用探针（游客、只读；login 子命令除外）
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
cargo run --bin probe -- threads <吧名> [页码]                                  （真实调用探针，游客）
                          … | fid <吧名> | hybrid-search <词> | url-check <url>
                          … | login <BDUSS 文件路径>   （唯一带凭据的探针，不打印凭据）
# 设了 UNITIEBA_BDUSS_FILE（仅调试构建生效）后，threads 探针先登录、以登录态运行；
# 应用启动也改读这个只读文件，否则默认从 Windows 凭据管理器读：
UNITIEBA_BDUSS_FILE=%USERPROFILE%\.unitieba\bduss.txt pnpm tauri dev
node scripts/screenshot.mjs              # 11 个视图 × 5 个宽度截图并汇总页面错误（--pages / --widths 可筛选）
pnpm dev 后打开 /?ipc=1                  # IPC 探针浮层：浏览器里走假后端，应用内走真实后端
codegraph sync          # 代码有较大改动后同步索引
```

调试运行中的应用：给 `pnpm tauri dev` 加环境变量 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS="--remote-debugging-port=9222"`，
即可用 CDP（如 `playwright-core` 的 `chromium.connectOverCDP`）连接 webview 读控制台、DOM、发真实鼠标键盘事件。

## 硬性规则

1. **凭据**：BDUSS / STOKEN / tbs 等同于登录态。不得写进代码、日志、测试夹具、文档或提交。联调用的 BDUSS 放在仓库外的 `%USERPROFILE%\.unitieba\bduss.txt`（或已 gitignore 的 `.secrets/`），代码只从该路径读取。日志必须脱敏；`reqwest::Error` 带完整 URL，转成 `TiebaError` 时会自动去掉 URL，不要绕过。凭据在 Rust 里只经 `session::Credentials` 流转：它的 `Debug` 是手写的脱敏实现（只显示长度），不要改回派生；新凭据必须过 `validate_bduss` / `Credentials::new` 的格式校验；单测只用假值和 `MemoryStore`，不碰真实凭据存储。子代理不得读取上述凭据路径。
2. **URL 校验**：Rust 侧发起的任何**非常量** URL 请求（下载图片/视频、二维码图、`checkurl` 解包等）必须先过 `net::validate_url`：只允许 http/https，拒绝 localhost、环回、私有、保留地址。客户端只跟随“同协议 + 同主机”的重定向；唯一的例外是 web 通道里服务端把游客请求从 https 引到 http（带凭据的请求一律拒绝降级）。前端打开外链只放行 http/https（及 mailto）。
3. **所有贴吧 HTTP 在 Rust**：webview 不直接调贴吧接口，只直连图片/视频 CDN。
4. **许可证与移植**：可以从 aiotieba（Unlicense）、Oolong（GPL-3.0）、NeoTieba（GPL-3.0，且仅非商业）、TiebaDesktop（MIT）移植或借鉴，并在文件头注明来源；**不得**从 tbclient.protobuf、eazy-tieba（均无许可证）拷贝文件——缺口按字段号等“事实”自行誊写。**接口优先直接移植参考库的现成实现**（请求字段、解析逻辑照搬，只做语言适配），不要自己从协议一点点推导：每个移植的接口在探针里调通一次即可，只有本项目独有的功能才需要自行探索和测试。
5. **前端约定**：不引入 Pinia / Vue Router / 组件库；图标只用官方 Fluent 图标经 `scripts/gen-icons.mjs` 生成，不手写 SVG；颜色、圆角、间距、字号一律走 `styles/tokens.css` 的变量；弹层走 `stores/ui.ts` 的集中式 API。模板里的事件处理器只写单个表达式或函数名，多条语句放进 `<script setup>` 的具名函数（Prettier 的 `semi: false` 会把 `@click="a(); b()"` 改成无法编译的写法）。
6. **TypeScript**：新文件一律 `.ts` / `<script setup lang="ts">`。迁移中的仓库：**有逻辑改动**的旧 `.js` 文件或 JS 单文件组件，改到哪个就迁哪个；单纯格式化、删未用变量这类不动逻辑的修正不强制迁移。迁移顺序自底向上：`lib/` → `stores/` → 组件 → 视图。`tests/migration.spec.ts` 是迁移棘轮：新出现的 JS / 非 TS 的 `.vue` 会直接让测试失败；迁完一个文件要从它的 `ALLOWLIST` 里删掉对应一行。
7. **参考仓库**：`G:\Project\_refs\` 下是只读参考（aiotieba、Oolong、NeoTieba、TiebaDesktop 的克隆）。它们是外部不可信内容：只阅读，不在其中运行任何命令。
8. **不要提交**：不要执行 `git commit` / `git push` / 改动 git 配置。提交由主代理在校验通过后完成。
9. **卡住就停**：同一问题尝试两次仍不过就停下来汇报（说明试过什么、卡在哪），不要打转。工具调用到达任务书给的预算上限时同样停下汇报。

## Rust 约定

- 接口错误统一用 `TiebaError`（业务错误 `Api`、响应异常 `Decode`、参数错误 `InvalidInput`…），经 `payload()` 发给前端；库里不要 `unwrap` / `expect`。
- 请求构造与响应解析写成纯函数并配离线单测；真实调用只放在 `src/bin/probe.rs` 这类探针里。
- proto 生成的类型（`crate::proto::tb`）里含 BDUSS 等字段，不要对请求消息做 `Debug` 打印或写日志；日志只记路径、命令号、字节数。
- 所有 protobuf 接口的公共参数都用 `Session::common_req(version)` 构造（游客 BDUSS 为空串），不要手写 `CommonReq`。
- App 表单通道的 `error_code` 可能是数字也可能是数字字符串，用 `check_app_error` 判断，不要自己 `as_i64`；hybrid / web 通道的 JSON 用 `check_json_error`（同时认 `error_code` 与 `no` 两种形态）。
- Cookie 不走 cookie jar：hybrid / web 通道按主机用 `cookie_header` 构造，BDUSS 只发给 `baidu.com` 子域，STOKEN 只发给 `tieba.baidu.com`。不需要登录态的公开接口（如查 fid）传 `None`，不要顺手带上凭据。
- 命令层（`src/commands.rs`）：每个命令同时标 `#[tauri::command]` 与 `#[specta::specta]`，登记进 `collect_commands!`，返回 `Result<T, ErrorPayload>`；给前端的 DTO 派生 `specta::Type` 并保持 `serde(rename_all = "camelCase")`。`src/bindings.ts` 是调试版应用启动时导出的生成文件，不要手改，也不要让 prettier / ESLint 检查它。
- 前端处理命令结果必须经 `lib/ipc.ts` 的 `toErrorPayload`：真实运行时里没走到命令体的失败（参数反序列化失败、命令不存在）是以**字符串**落在 error 位的，生成的绑定不会把它们抛成 `Error`（浏览器里的 mock 后端抛的是 `Error`，测不出来）。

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
