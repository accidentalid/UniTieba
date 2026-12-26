<div align="center">

<img src="src-tauri/icons/128x128.png" width="96" height="96" alt="UniTieba Logo" />

# UniTieba

Windows 第三方百度贴吧桌面客户端，采用 **Tauri 2 + Rust + Vue 3 + TypeScript** 构建，遵循 **Fluent Design 2** 桌面交互风格。

![Platform](<https://img.shields.io/badge/Platform-Windows%2010%2F11%20(x64)-0078D4?style=flat-square>)
![Tech](https://img.shields.io/badge/Built%20With-Tauri%202%20%2B%20Vue%203%20%2B%20Rust-F74C00?style=flat-square)
![License](https://img.shields.io/badge/License-GPL--3.0-blue?style=flat-square)
[![Release](https://img.shields.io/github/v/release/accidentalid/UniTieba?style=flat-square)](https://github.com/accidentalid/UniTieba/releases/latest)

</div>

> [!NOTE]
> [下载 Windows 正式版](https://github.com/accidentalid/UniTieba/releases/latest) · [查看全部版本与更新记录](../../releases)

---

## 主要特性

### Fluent 桌面体验与工作区管理

- **现代桌面视觉**：自适应无边框窗口与自定义标题栏、浅色 / 深色 / 跟随系统主题切换（支持圆形扩散与收缩过渡动画）、分层 / 一体面板风格、多组强调色以及可调阅读宽度与正文字号。
- **多标签页与左右分屏** 默认在新标签页打开帖子，后退可回到原列表。可在「设置 → 浏览与互动 → 帖子打开方式」改为当前页或分屏。分屏会保留列表，连续点帖时复用另一侧阅读页。升级时保留已保存的打开偏好。
- **本地记录** 游客与各账号分别保存浏览历史、最近逛过的吧和搜索词。无痕模式保留已有记录，暂停新增与重排。旧版记录可在「设置 → 存储与历史」确认迁入或清除。
- **数据展示与过滤** 首页自动过滤带广告标记的帖子、商品与游戏推广卡、直播卡。推荐流还会过滤缺少所属吧的卡片。支持无图模式、悬停大图预览和本地关键词屏蔽。

### 贴吧内容与阅读增强

- **链接直达** 顶栏搜索图标、新标签页和 `Ctrl + K` 打开同一个浮窗。可搜索关键词、粘贴贴吧地址或确认剪贴板中的链接。帖子预览显示吧名、标题和可确认的楼层。回复编号优先于页码，目标已删除时可从头看。
- **阅读中心** 游客可以查看本机历史和续读进度，登录后还可从收藏位置接着读。帖头的「复制内容」只复制主帖正文的纯文本。右键点击某一楼回复，选择「复制本楼为 Markdown」可复制该条回复，附带作者、楼层和原帖链接。
- **消息浮窗** 从左栏进入回复、@我和赞。点击消息后浮窗收起，按看帖偏好打开原帖并短暂高亮对应回复。
- **发现与信息流**：首页支持推荐流、关注流、热门流（含服务端热门频道分类）、热议话题、帖子热榜与吧热榜；支持吧页面（多排序与吧信息详情）、贴吧/帖子/用户综合搜索与联想建议。
- **读帖沉浸优化**：支持只看楼主、倒序浏览、按楼层与楼中楼深链跳页高亮、右侧实时楼层导览、官方贴吧表情解析与内置视频播放器。
- **帖内搜索与排版** 在帖子里按 `Ctrl + F` 搜索标题和已加载的楼层正文。可在「设置 → 外观」选择默认、暖纸、柔和灰或深夜底色，预览字号、行距和阅读宽度。
- **看图** 长图适宽并从顶部开始显示，滚轮上下阅读。普通图片滚轮缩放，长图按住 `Ctrl` 滚轮缩放。双击切换原始尺寸与自适应显示。可以展开缩略图、切换当前回复和全部已加载图片，或右键复制、保存原图。
- **个人中心** 从「我的」进入阅读中心续读、查看收藏和历史。可以筛选已加载的主题、本人回复和关注的吧，查看关注与粉丝列表。

### 登录安全与实验室功能

- **多方式登录**：支持 **扫码登录**、**内置浏览器网页登录** 与 **BDUSS 导入**；凭据统一由 Rust 侧托管并持久化至 Windows 凭据管理器，WebView 不直接请求贴吧 API。
- **MCP 只读服务（实验性）** 登录后可在「设置 → 实验室 → MCP 只读服务」打开连接设置，复制 Claude Code 命令、Codex 配置或通用 JSON。本机服务仅支持搜帖、读取楼层和楼中楼，默认关闭，仅本次开启。
- **发帖实验室（默认关闭）**：可在「设置 → 实验室」手动开启，体验主帖发布（吧分区选择、求助贴、内容声明等）与帖子底部自动隐藏浮动回帖栏，支持表情选择、剪贴板粘贴 / 拖拽传图、基于文件魔数的 EXIF 旋正脱敏上传与网页安全滑块验证。
- **日志与异常诊断**：内置本地滚动日志（默认脱敏处理）、崩溃与非预期异常记录、支持自定义日志存储目录，并可在「设置 → 日志与诊断」一键导出脱敏 `.zip` 诊断包。

---

## 安装与使用

### 1. 下载正式版安装包

在[最新正式版页面](https://github.com/accidentalid/UniTieba/releases/latest)下载 Windows x64 安装包。更新前先关闭正在运行的 UniTieba，可直接覆盖安装。

| 安装包类型                         | 说明                                                                                 |
| ---------------------------------- | ------------------------------------------------------------------------------------ |
| `UniTieba_<version>_x64-setup.exe` | **推荐**。NSIS 安装向导，支持首次安装与覆盖升级（升级前请先关闭正在运行的 UniTieba） |
| `UniTieba_<version>_x64_en-US.msi` | 标准 Windows Installer（MSI）安装包                                                  |

> 客户端依赖 Microsoft Edge WebView2 运行时（Windows 11 与主流 Windows 10 系统已预装；如启动提示缺失，请安装 [WebView2 Evergreen Bootstrapper](https://developer.microsoft.com/en-us/microsoft-edge/webview2/)）。

### 2. 首次使用

首次打开需要确认第三方客户端声明。旧版升级后没有同意记录的用户也会看到一次。登录窗口右上角的「不想登录，先逛逛」可直接进入热门。确认记录与版本、百度账号分开保存，保留本机应用数据的覆盖升级不会重复提示。

打开搜索时默认读取一次剪贴板文本，在本机识别贴吧链接。识别到帖子后会用帖子编号、页码或回复编号向贴吧请求预览。不会将剪贴板原文写入搜索历史。可在首次声明中取消勾选，或在「设置 → 浏览与互动」关闭识别，手动粘贴仍然可用。

### 3. 选择更新通道

新安装默认使用「正式版」通道。覆盖升级保留已保存的通道选择。两个通道都能收到正式版更新，「预览版」还会提示 Beta 等测试版本。可在「设置 → 关于 → 更新通道」切换。

---

## 常用快捷键

| 快捷键 / 操作                 | 功能                                        |
| ----------------------------- | ------------------------------------------- |
| `Ctrl + T` / `Ctrl + W`       | 新建 / 关闭当前标签页                       |
| `Ctrl + R`                    | 刷新当前窗格                                |
| `Ctrl + \`                    | 开启 / 关闭左右分屏（双击分隔线恢复 50/50） |
| `Ctrl + 1 … 8` / `Ctrl + Tab` | 切换到同侧第 N 个 / 循环切换标签页          |
| `Alt + ← / →`                 | 当前窗格后退 / 前进                         |
| `Ctrl + K`                    | 打开搜索浮窗                                |
| `Ctrl + F`                    | 查找当前帖标题和已加载的楼层正文            |
| `Enter` / `Shift + Enter`     | 帖内搜索时移到下一个 / 上一个匹配项         |
| `←` / `→` / `R`               | 看图时切换上一张 / 下一张 / 旋转            |
| `Ctrl + B`                    | 展开 / 收起左侧导航栏                       |
| `Shift + 点击` / 鼠标中键     | 在另一侧分屏窗格打开帖子                    |
| `Ctrl + 点击`                 | 在新标签页打开帖子                          |
| `Ctrl + Enter`                | 发送回帖、楼中楼回复或发布帖子（实验室）    |
| `?` / `Esc`                   | 打开快捷键帮助 / 关闭当前弹层               |

回帖及楼中楼的文字草稿按账号和回复对象保存，最多保留 30 条，不含图片。发送成功后会清除已发送的文字。无痕模式的草稿只在当前账号的本次会话内保留。可在「设置 → 存储与历史」清空当前模式的回复草稿。

---

## 本地开发与构建

### 环境要求

- **操作系统**：Windows 10 / 11（x64）
- **Node.js**：`>= 22.13.0` 与 **pnpm** `10.x`
- **Rust 工具链**：`>= 1.92`（Rust 2024 edition），配套 Windows MSVC 生成工具（Visual Studio Build Tools）
- **注意**：贴吧 `.proto` 通过 `protox` + `prost-build` 在编译期自动处理，**无需额外安装 `protoc`**

### 常用命令

```bash
# 安装前端依赖
pnpm install

# 启动 Tauri 桌面端开发模式（热重载）
pnpm tauri dev

# 构建 Release 安装包（NSIS + MSI）
pnpm tauri build
# 仅构建 NSIS 安装包
pnpm tauri build --bundles nsis
```

### 代码校验与测试

```bash
# 前端格式、ESLint、TypeScript 类型检查、Vitest 单元测试
pnpm format:check
pnpm lint
pnpm typecheck
pnpm test

# Rust 格式、Clippy 严格检查与单元测试（在 src-tauri 目录下执行）
cd src-tauri
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

> [!IMPORTANT]
> **凭据安全提示**：开发或运行 `src-tauri/examples/probe_*.rs` 时如需登录态，可通过环境变量 `UNITIEBA_BDUSS_FILE`（仅 Debug 构建生效）指向**仓库目录之外**的只读 BDUSS 文件，切勿将任何个人 BDUSS / STOKEN / `tbs` 写入代码、日志或 Git 提交历史。

---

## 版本发布

推送版本标签后，GitHub Actions 的 [Release 工作流](.github/workflows/release.yml) 会检查代码、构建 Windows 安装包并发布。带预发布后缀的标签和 `v0.x` 标签默认标记为 Pre-release。如需发布 `v0.x` 正式版，可手动运行工作流并取消勾选 Pre-release。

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
│   ├── stores/              # UI、多标签/分屏工作区、会话、资料库、设置
│   └── views/               # 首页、贴吧、吧页、读帖、搜索、个人主页、设置等视图
├── src-tauri/               # Rust 后端与 Tauri 2 壳层
│   ├── proto/               # 贴吧协议 .proto 定义（protox + prost-build 编译）
│   ├── src/api/             # 按链路划分的贴吧协议实现（信息流/阅读/发现/互动/消息/发帖）
│   ├── src/commands/        # 类型化 Tauri IPC 命令层（tauri-specta 导出 src/bindings.ts）
│   ├── diagnostics.rs       # 日志脱敏轮转、Panic/异常捕获与诊断包导出
│   └── store.rs / net.rs    # Windows 凭据库封装与外链 URL 安全校验
└── tests/                   # Vitest 单元测试与 TypeScript 迁移棘轮
```

---

## 致谢与参考项目

本项目在协议字段整理、交互逻辑与图标资源上参考或使用了以下开源项目与资源：

- [lumina37/aiotieba](https://github.com/lumina37/aiotieba)
- [HuanCheng65/Oolong](https://github.com/HuanCheng65/Oolong)
- [Vkango/NeoTieba](https://github.com/Vkango/NeoTieba)
- [clb-128258/TiebaDesktop](https://github.com/clb-128258/TiebaDesktop)
- [Microsoft Fluent UI System Icons](https://github.com/microsoft/fluentui-system-icons)

---

## 开源协议与免责声明

本项目基于 [GPL-3.0-only](./LICENSE) 协议开源。

本项目为**非官方**第三方客户端，与百度公司及百度贴吧官方无任何关联；仅供个人技术学习与交流使用，严禁用于任何商业用途或自动化批量刷量行为，使用过程中产生的一切风险由使用者自行承担。
