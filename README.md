<div align="center">

<img src="src-tauri/icons/128x128.png" width="96" height="96" alt="UniTieba Logo" />

# UniTieba

**简体中文** · [English](./README.en.md)

非官方百度贴吧桌面客户端。用多标签页同时追几个帖子，或分屏把帖子列表留在一侧，在另一侧接着读。

![Windows](<https://img.shields.io/badge/Windows-10%2F11%20(x64)-0078D4?style=flat-square>)
![macOS and Linux Beta](https://img.shields.io/badge/macOS%20%26%20Linux-Beta-805AD5?style=flat-square)
![Tech](https://img.shields.io/badge/Built%20With-Tauri%202%20%2B%20Vue%203%20%2B%20Rust-F74C00?style=flat-square)
![License](https://img.shields.io/badge/License-GPL--3.0-blue?style=flat-square)
[![Release](https://img.shields.io/github/v/release/accidentalid/UniTieba?style=flat-square)](https://github.com/accidentalid/UniTieba/releases/latest)

[下载正式版](https://github.com/accidentalid/UniTieba/releases/latest) · [测试版与更新记录](https://github.com/accidentalid/UniTieba/releases) · [安装与使用](#安装与使用) · [常用快捷键](#常用快捷键)

</div>

> [!NOTE]
> [v1.1.1 正式版](https://github.com/accidentalid/UniTieba/releases/tag/v1.1.1) 新增英文界面和 Windows 迷你窗。中文系统继续显示中文，其他语言环境默认显示英文。

---

## 主要特性

### Fluent 桌面体验与工作区管理

- **外观与阅读** 界面采用 Fluent Design 2 风格，支持浅色、深色或跟随系统。可选择分层或一体面板，自定义强调色、阅读宽度和正文字号。
- **多标签页与左右分屏** 默认在新标签页打开帖子，后退可回到原列表。左右窗格合计最多同时打开 20 个帖子标签页，首页、设置等页面不占名额。可在「设置 → 浏览与互动 → 帖子打开方式」改为当前页或分屏。选择当前页后，从列表进入帖子时，正文左侧有足够空间就会显示返回箭头。分屏会保留列表，连续点帖时复用另一侧阅读页。升级时保留已保存的打开偏好。
- **本地记录** 游客与各账号分别保存浏览历史、最近逛过的吧和搜索词。无痕模式保留已有记录，暂停新增与重排。旧版记录可在「设置 → 存储与历史」确认迁入或清除。
- **数据展示与过滤** 首页自动过滤带广告标记的帖子、商品与游戏推广卡、直播卡。推荐流还会过滤缺少所属吧的卡片。支持无图模式、悬停大图预览和本地关键词屏蔽。

### Windows 迷你窗

在首页、吧页或帖子页点击标题栏的「用迷你窗阅读」，也可以右键点击帖子打开迷你窗。迷你窗支持多标签、调整大小和置顶。配图默认折叠，贴吧表情随正文显示。

- **贴边收起** 取消置顶后，把窗口拖到屏幕左侧或右侧。移开鼠标，窗口会收成一个小把手。把鼠标移回把手即可继续阅读。
- **隐身模式** 鼠标移出窗口时隐藏内容，移回原区域时恢复显示。
- **快速回复** 在「设置 → 实验室」开启「发帖与回帖功能」后，可直接回复文字和贴吧表情。草稿与主窗口同步，登录和验证在主窗口完成。

### 贴吧内容与阅读增强

- **链接直达** 顶栏搜索图标、新标签页和 `Ctrl + K` 打开同一个浮窗。可搜索关键词、粘贴贴吧地址或确认剪贴板中的链接。帖子预览显示吧名、标题和可确认的楼层。回复编号优先于页码，目标已删除时可从头看。
- **我的贴吧** 关注的吧和吧热榜每行最多显示三张卡片，窄窗口和分屏会自动减少列数。悬停可查看完整吧名，也可切换为列表。
- **阅读中心** 游客可以查看本机历史和续读进度，登录后还可从收藏位置接着读。帖头的「复制内容」只复制主帖正文的纯文本。右键点击某一楼回复，选择「复制本楼为 Markdown」可复制该条回复，附带作者、楼层和原帖链接。
- **消息浮窗** 从左栏进入回复、@我和赞。点击消息后浮窗收起，按看帖偏好打开原帖并短暂高亮对应回复。
- **发现与信息流** 游客可以浏览热门频道、热议话题、帖子热榜与吧热榜。登录后还可查看推荐和关注。支持在吧内切换排序、查看吧信息，也可以搜索吧、帖子和用户。
- **楼层与多媒体** 支持只看楼主、倒序浏览、跳转并高亮楼层或楼中楼回复。右侧可查看楼层导览，正文支持贴吧表情和内置视频播放。
- **帖内搜索与排版** 在帖子里按 `Ctrl + F` 搜索标题和已加载的楼层正文。可在「设置 → 外观」选择阅读底色，预览字号、行距和阅读宽度。「默认」「暖纸」和「柔和灰」随主题切换明暗，「深夜」始终保持深色。
- **看图** 读帖时普通截图按原比例展示，高度超过宽度 4 倍的长图可以原地展开和收起。进入看图器后，长图适宽并从顶部开始显示，滚轮上下阅读。普通图片滚轮缩放，长图按住 `Ctrl` 滚轮缩放。双击切换原始尺寸与自适应显示。放大后仍可用左右箭头或缩略图切图。想跨楼看图时，点击「当前回复」切换为「全部已加载」。右键可复制或保存原图。
- **个人中心** 从「我的」进入阅读中心续读、查看收藏和历史。可以筛选已加载的主题、本人回复和关注的吧，查看关注与粉丝列表。

### 登录安全与实验室功能

- **登录方式** 支持扫码、内置浏览器网页登录和 BDUSS 导入。Rust 后端负责请求贴吧 API，并通过 Windows 凭据管理器、macOS 钥匙串或 Linux Secret Service 保存登录凭据。
- **MCP 只读服务（实验性）** 登录后可在「设置 → 实验室 → MCP 只读服务」打开连接设置，复制 Claude Code 命令、Codex 配置或通用 JSON。本机服务仅支持搜帖、读取楼层和楼中楼，默认关闭，仅本次开启。
- **发帖与回帖（默认关闭）** 在「设置 → 实验室」开启后，可发新帖、回帖和回复楼中楼。支持选择吧分区、发布求助帖、添加内容声明、插入表情、粘贴或拖入图片以及网页滑块验证。上传 JPEG 时会校正方向并移除 EXIF 信息。部分 PNG 和 GIF 会原样上传，可能保留元数据。
- **日志与异常诊断** 在「设置 → 日志与诊断」可更改本地日志目录，或导出包含运行日志和异常记录的脱敏 `.zip` 诊断包。

---

## 安装与使用

### 1. 下载安装包

**Windows x64** 可下载[最新正式版](https://github.com/accidentalid/UniTieba/releases/latest)，或在[全部版本](https://github.com/accidentalid/UniTieba/releases)中选择标记为 Pre-release 的测试版。

| 安装包类型                         | 说明                                                                                 |
| ---------------------------------- | ------------------------------------------------------------------------------------ |
| `UniTieba_<version>_x64-setup.exe` | **推荐**。NSIS 安装向导，支持首次安装与覆盖升级（升级前请先关闭正在运行的 UniTieba） |
| `UniTieba_<version>_x64_en-US.msi` | 标准 Windows Installer（MSI）安装包                                                  |

> Windows 版依赖 Microsoft Edge WebView2 运行时（Windows 11 与主流 Windows 10 系统已预装；如启动提示缺失，请安装 [WebView2 Evergreen Bootstrapper](https://developer.microsoft.com/en-us/microsoft-edge/webview2/)）。

**macOS 和 Linux 版本仍在测试中，部分功能可能存在兼容性问题。** 在[全部版本](https://github.com/accidentalid/UniTieba/releases)中展开对应版本的 Assets，按下表选择安装包。

| 平台               | 选择安装包                                                                         |
| ------------------ | ---------------------------------------------------------------------------------- |
| macOS · Apple 芯片 | `*_aarch64.dmg`                                                                    |
| macOS · Intel      | `*_x64.dmg`                                                                        |
| Linux · x64        | `*_amd64.AppImage` 或 `*_amd64.deb`。保存登录状态需要桌面环境提供 Secret Service。 |

**macOS 首次打开**　打开 DMG，将 UniTieba 拖入「应用程序」，然后启动。测试包采用临时签名，尚未经过 Apple 公证。如果系统提示无法验证开发者，请先确认安装包来自本项目的 GitHub Releases 且未被篡改。确认可信后，可在「系统设置 → 隐私与安全性」中为 UniTieba 选择「仍要打开」。如系统提示检测到恶意软件，请停止安装。详见 [Apple 官方说明](https://support.apple.com/zh-cn/102445)。

**Linux 首次使用**　使用 AppImage 时，在文件属性中允许作为程序执行，再打开文件。Debian 或 Ubuntu 用户也可选择 DEB 安装包。

### 2. 首次使用

**界面语言**　启动时自动跟随系统的首选语言。简体和繁体中文环境均使用中文界面，其他语言或无法识别的环境使用英文。Linux 下的 `LC_ALL=C` 或 `LC_ALL=C.UTF-8` 也会显示英文。帖子、回复和用户名保留原文。

**游客浏览**　首次打开需要确认第三方客户端声明。旧版升级后没有同意记录的用户也会看到一次。登录窗口右上角的「不想登录，先逛逛」可直接进入热门。确认记录与版本、百度账号分开保存，保留本机应用数据的覆盖升级不会重复提示。

**剪贴板链接**　打开搜索时默认读取一次剪贴板文本，在本机识别贴吧链接。识别到帖子后会用帖子编号、页码或回复编号向贴吧请求预览。不会将剪贴板原文写入搜索历史。可在首次声明中取消勾选，或在「设置 → 浏览与互动」关闭识别，手动粘贴仍然可用。

### 3. 选择更新通道

新安装默认使用「正式版」通道。覆盖升级保留已保存的通道选择。两个通道都能收到正式版更新，「预览版」还会提示 Beta 等测试版本。可在「设置 → 关于 → 更新通道」切换。

客户端默认在启动时通过 GitHub 检查所选通道。有新版时，侧栏底部会显示更新提醒。侧栏收起时，悬停或点击「更新」即可查看。点击「立即更新」可先阅读更新说明，再选择下载安装包。客户端不会自动下载或安装更新。

关闭卡片可在本次启动忽略该版本。「不再提醒」会关闭启动检查，可在「设置 → 关于」重新开启，关闭期间仍可手动检查。

---

## 常用快捷键

| 快捷键 / 操作                       | 功能                                          |
| ----------------------------------- | --------------------------------------------- |
| `Ctrl + T` / `Ctrl + W`             | 新建 / 关闭当前标签页                         |
| `Ctrl + R`                          | 刷新当前窗格                                  |
| `Ctrl + \`                          | 开启 / 关闭左右分屏（双击分隔线恢复 50/50）   |
| `Ctrl + 1 … 8` / `Ctrl + 9`         | 切换到当前窗格的第 1 至 8 个 / 最后一个标签页 |
| `Ctrl + Tab` / `Ctrl + Shift + Tab` | 切换到当前窗格的下一个 / 上一个标签页         |
| `Alt + ← / →`                       | 当前窗格后退 / 前进                           |
| `Ctrl + K`                          | 打开搜索浮窗                                  |
| `Ctrl + F`                          | 查找当前帖标题和已加载的楼层正文              |
| `Enter` / `Shift + Enter`           | 帖内搜索时移到下一个 / 上一个匹配项           |
| `←` / `→` / `R`                     | 看图时切换上一张 / 下一张 / 旋转              |
| `Ctrl + B`                          | 展开 / 收起左侧导航栏                         |
| `Shift + 点击` / 鼠标中键           | 在另一侧分屏窗格打开帖子                      |
| `Ctrl + 点击`                       | 在新标签页打开帖子                            |
| `Ctrl + Enter`                      | 发送回帖、楼中楼回复或发布帖子（实验室）      |
| `?` / `Esc`                         | 打开快捷键帮助 / 关闭当前弹层                 |

在 macOS 主窗口中，新建和关闭标签页、刷新、分屏及打开搜索也可使用 `⌘` 代替 `Ctrl`。

回帖及楼中楼的文字草稿按账号和回复对象保存，最多保留 30 条，不含图片。发送成功后会清除已发送的文字。无痕模式的草稿只在当前账号的本次会话内保留。可在「设置 → 存储与历史」清空当前模式的回复草稿。

---

## 本地开发与构建

桌面端使用 **Tauri 2 和 Rust**，前端使用 **Vue 3 和 TypeScript**。

### 环境要求

- **操作系统**　Windows 10 / 11（x64），或测试中的 macOS（Apple 芯片 / Intel）、Linux（x64）
- **Node.js** `>= 22.13.0` 与 **pnpm** `10.x`
- **Rust 工具链**　`>= 1.92`（Rust 2024 edition）。按 [Tauri 环境准备指南](https://v2.tauri.app/start/prerequisites/)安装对应平台的构建依赖，Windows 使用 MSVC，macOS 使用 Xcode 命令行工具，Linux 需要 WebKitGTK 4.1 等开发包。
- **协议编译** 构建时由 `protox` 和 `prost-build` 自动处理贴吧 `.proto` 文件，无需额外安装 `protoc`。

### 常用命令

```bash
# 安装前端依赖
pnpm install

# 启动 Tauri 桌面端开发模式（热重载）
pnpm tauri dev

# 在对应系统上构建当前架构的安装包，三行任选其一
pnpm tauri build --bundles nsis,msi    # Windows
pnpm tauri build --bundles dmg         # macOS
pnpm tauri build --bundles deb,appimage # Linux
```

### 代码校验与测试

```bash
# 前端格式、ESLint、TypeScript 类型检查、Vitest 单元测试与构建
pnpm format:check
pnpm lint
pnpm typecheck
pnpm test
pnpm build

# Rust 格式、Clippy 严格检查与单元测试（在 src-tauri 目录下执行）
cd src-tauri
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

> [!IMPORTANT]
> **凭据安全提示**　开发或运行 `src-tauri/examples/probe_*.rs` 时如需登录态，可通过环境变量 `UNITIEBA_BDUSS_FILE`（仅 Debug 构建生效）指向**仓库目录之外**的只读 BDUSS 文件。切勿将个人登录凭据写入代码、日志或 Git 提交历史。

---

## 版本发布

推送版本标签后，GitHub Actions 的 [Release 工作流](.github/workflows/release.yml) 会检查代码，在 Windows、macOS 和 Linux 上分别打包，六个安装包全部通过检查后再统一发布。手动运行时勾选「仅构建和校验安装包」可在 Actions 下载测试产物，不创建标签或 Release。带预发布后缀的标签和 `v0.x` 标签默认标记为 Pre-release。如需发布 `v0.x` 正式版，可手动运行工作流并取消勾选 Pre-release。

发版前在 `.github/release-notes/<版本标签>.md` 写好本版更新内容，随代码一起提交。[首个 Beta](.github/release-notes/v0.1.1-beta.1.md) 只介绍软件。若未提供对应文件，工作流会列出上个版本以来的提交标题。

---

## 目录概览

```text
UniTieba/
├── .github/workflows/       # GitHub Actions CI 检查与版本发布工作流
├── scripts/                 # Fluent 图标生成与多宽度截图校验脚本
├── src/                     # 前端源码（Vue 3 + TypeScript，Fluent 界面与工作区状态）
│   ├── components/          # Shell 框架、卡片/富文本/视频、楼层/回帖器、弹层/Lightbox
│   ├── composables/         # 分页、发帖验证码流、图片预处理上传、二次确认
│   ├── lib/i18n.ts          # 界面语言选择与中英文文案
│   ├── mini/                # Windows 迷你窗
│   ├── stores/              # UI、多标签/分屏工作区、会话、资料库、设置
│   └── views/               # 首页、贴吧、吧页、读帖、搜索、个人主页、设置等视图
├── src-tauri/               # Rust 后端与 Tauri 2 壳层
│   ├── proto/               # 贴吧协议 .proto 定义（protox + prost-build 编译）
│   ├── src/api/             # 按链路划分的贴吧协议实现（信息流/阅读/发现/互动/消息/发帖）
│   ├── src/commands/        # 类型化 Tauri IPC 命令层（tauri-specta 导出 src/bindings.ts）
│   ├── src/diagnostics.rs   # 日志脱敏轮转、异常捕获与诊断包导出
│   ├── src/locale.rs        # 启动时为原生窗口和 WebView 选择界面语言
│   ├── src/mcp/             # 本机只读 MCP 服务
│   ├── src/net.rs           # 外链 URL 安全校验
│   └── src/store.rs         # 系统凭据服务封装
└── tests/                   # Vitest 单元测试与 TypeScript 迁移棘轮
```

---

## 致谢与参考项目

感谢以下项目在贴吧协议、交互设计和图标资源方面提供的帮助。

- [lumina37/aiotieba](https://github.com/lumina37/aiotieba)
- [HuanCheng65/Oolong](https://github.com/HuanCheng65/Oolong)
- [Vkango/NeoTieba](https://github.com/Vkango/NeoTieba)
- [clb-128258/TiebaDesktop](https://github.com/clb-128258/TiebaDesktop)
- [Microsoft Fluent UI System Icons](https://github.com/microsoft/fluentui-system-icons)

---

## 开源协议与免责声明

本项目基于 [GPL-3.0-only](./LICENSE) 协议开源。

本项目为**非官方**第三方客户端，与百度公司及百度贴吧官方无任何关联。仅供个人技术学习与交流使用，严禁用于任何商业用途或自动化批量刷量行为。使用过程中产生的一切风险由使用者自行承担。
