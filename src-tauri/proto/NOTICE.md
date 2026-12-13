# proto/ 来源与维护约定

- 来源：[lumina37/aiotieba](https://github.com/lumina37/aiotieba)，commit `29d2aa2`，
  取自 `src/aiotieba/api/`（`_protobuf/` 共享消息 + 各接口目录下的 `protobuf/*.proto`），
  许可证 The Unlicense（可任意使用，无需署名；此处仅作事实说明）。
- 复制日期：2026-12-07。64 个 `.proto` 平铺拷贝，内容原样未改动
  （proto 无 package，`import` 使用裸文件名，平铺即可相互解析）。
- 生成方式：`src-tauri/build.rs` 用纯 Rust 编译器 `protox` 编译为
  `FileDescriptorSet`，再由 `prost-build` 生成 Rust 代码（本机无需 protoc）。

## 维护约定

贴吧协议新增字段导致生成代码缺字段时：

1. 只按字段号、类型等可核实的协议事实自行誊写补充；
   **不得**从无许可证的仓库（tbclient.protobuf、eazy-tieba）拷贝文件。
2. 每次变更在下方登记：日期 + 文件 + 变更内容。

## 2026-12-08 新增：首页信息流相关 proto（取自 Oolong，GPL-3.0）

- 来源：[HuanCheng65/Oolong](https://github.com/HuanCheng65/Oolong)，
  `core/network/src/main/proto/` 下 9 个文件，为配合首页信息流接口
  （`src/api/feeds/`，移植自 Oolong 的 explore 模块）而拷入。
- 复制日期：2026-12-08。
- 新增文件：
  - `Personalized.proto`（原 `Personalized.proto`）
  - `HotThreadList.proto`（原 `HotThreadList/HotThreadList.proto`）
  - `UserLike.proto`（原 `UserLike/UserLike.proto`）
  - `TopicList.proto`（原 `TopicList/TopicList.proto`）
  - `RecommendTopicList.proto`、`AppPosInfo.proto`、`AppTransmitData.proto`、
    `Toast.proto`、`ToastContent.proto`（上述响应消息的依赖消息）
- 改动：
  1. 去掉 `package` 行与 `option java_package` 行，保持本目录平铺、无 package 的风格；
  2. `import "CommonRequest.proto"` 改为 `import "CommonReq.proto"`，
     字段类型 `CommonRequest` 相应改为仓库已有的 `CommonReq`；
  3. 去掉字段上的 `optional` 关键字（proto3 显式存在性），与本目录 aiotieba
     来源文件的风格一致（未设值字段序列化行为：缺省即零值，语义不变）；
  4. Oolong 的 `ThreadInfo.proto`、`FrsTabInfo.proto`、`Error.proto`、`PbContent.proto`、
     `User.proto`、`Media.proto`、`VideoInfo.proto` 未拷贝（避免与已有文件重名），
     改用仓库已有的同名消息；
  5. 新增消息名已核对，与既有 proto 的消息无重名。
- 仓库已有的 `ThreadInfo` 原先缺少信息流需要的字段，已在下方「补字段」一节补齐，
  由 `src/api/feeds/mod.rs` 取用。

## 2026-12-08 补字段：ThreadInfo / SimpleForum（取自 Oolong，GPL-3.0）

- 来源：[HuanCheng65/Oolong](https://github.com/HuanCheng65/Oolong) `core/network/src/main/proto/`
  下的 `ThreadInfo.proto` 与 `SimpleForum.proto`，按字段号誊写进 aiotieba 来源的同名文件
  （同一服务器消息，字段号一致；字段名沿用本目录的 snake_case 风格）。
- 只补首版用得上的字段，广告 / 直播 / 游戏推广等一律不加。
- `ThreadInfo.proto` 新增：`thread_id = 2`、`comment_num = 20`、`media = 22`、
  `is_no_title = 38`、`collect_status = 50`、`is_member_top = 54`、`rich_title = 111`、
  `rich_abstract = 112`、`agree_num = 124`、`forum_info = 155`、`tab_name = 176`、
  `hot_num = 182`（并新增 `import "SimpleForum.proto"`）。
- `SimpleForum.proto` 新增：`avatar = 4`。

## 2026-12-08 新增：消息中心 proto（取自 Oolong，GPL-3.0）

- 来源：[HuanCheng65/Oolong](https://github.com/HuanCheng65/Oolong) `core/network/src/main/proto/`，
  为配合消息中心的「收到的赞」接口（`src/api/messages/agrees.rs`）而拷入。
- 复制日期：2026-12-08。
- 新增文件：
  - `AgreeMeReqIdl.proto`（原 `AgreeMe/AgreeMeRequest.proto`）
  - `AgreeMeResIdl.proto`（原 `AgreeMe/AgreeMeResponse.proto`）
- 改动：去掉 `package` 行；`import "CommonRequest.proto"` 改为 `import "CommonReq.proto"`，
  字段类型相应改为 `CommonReq`；`ThreadInfo` / `User` / `Post` / `Error` 用仓库已有的同名消息。
  请求里只保留首版用得到的字段，响应原样誊写。
- 新增消息名已核对，与既有 proto 的消息无重名。

## 2026-12-08 补字段：ProfileReqIdl / User（取自 Oolong，GPL-3.0）

- 来源：Oolong `core/network/src/main/proto/Profile/ProfileRequestData.proto` 与 `User.proto`，
  按字段号誊写进 aiotieba 来源的同名文件（同一服务器消息，字段号一致）。
- 用途：用户主页资料与「关注的人 / 粉丝」列表（`src/api/discovery/user.rs`）。
- `ProfileReqIdl.proto` 新增：`friend_uid = 3`、`is_guest = 4`、`st_type = 5`、`rn = 7`、
  `has_plist = 8`、`scr_w = 10`、`scr_h = 11`、`q_type = 12`、`scr_dip = 13`、
  `is_from_usercenter = 14`、`history_forum_ids = 17`、`history_forum_names = 18`、
  `need_usergrowth_task = 19`。
- `User.proto` 新增：`has_concerned = 35`、`birthday_info = 96`、`new_god_data = 101`、
  `bazhu_grade = 105`、`total_agree_num = 118`、`level_name = 125`
  （及内嵌消息 `BirthdayInfo`、`NewGodInfo`、`BazhuSign`）。

## 2026-12-08 新增：发帖类 proto（TiebaDesktop MIT / Oolong GPL-3.0）

- 用途：发帖类接口 `src/api/posting/`（回帖、发新帖、图片上传的验证码信号），
  各文件头部注释写明来源与适配。
- 取自 TiebaDesktop `src/resf/protobuf/proto/`（MIT），字段号照搬，去掉 `package`：
  - `AddPostReqIdl.proto`、`AddPostResIdl.proto`（回帖；与 Oolong 的 AddPost 请求 / 响应字段号一致）
  - `AddThreadReqIdl.proto`、`AddThreadResIdl.proto`（发新帖）
  - `PostAntiInfo.proto`（发帖响应里的风控信息）
  - `Anti.proto`（发帖响应的 `anti_stat`：换发的 tbs 与验证码要求）
- 取自 Oolong `core/network/src/main/proto/`（GPL-3.0），字段号照搬，去掉 `package` / `java_package`：
  - `VcodeInfo.proto`、`VcodeExtra.proto`（验证码信息与滑块验证配置）
- 适配与改动：
  1. 请求的 `common` 复用本项目的 `CommonReq`，业务字段嵌进 `data`（本项目其他 ReqIdl 的写法）；
  2. 只保留本项目会填 / 会解析的字段，未用字段省略（proto3 里未知字段不影响解析）；
  3. `AddPostReqIdl.proto` 补 `is_twzhibo_thread = 47`（Oolong 回帖请求里带的字段，值为 `"0"`）。

## 2026-12-08 补字段：FrsTabInfo（取自 Oolong，GPL-3.0）

- `FrsTabInfo.proto` 补 `tab_code = 8`，供首页热门流 `hot_thread_tab_info` 返回频道分类代码。

## 2026-12-09 补字段：Media（取自 Oolong，GPL-3.0）

- `Media.proto` 补 `src_pic = 8` 与 `dynamic_pic = 18`，供信息流与主题帖列表在大图预览/看图器中优先取高清原图。

## 2026-12-13 首页信息流推广卡识别

- 对照 [Oolong 的 ThreadInfo.proto](https://github.com/HuanCheng65/Oolong/blob/3f1257e/core/network/src/main/proto/ThreadInfo.proto)（GPL-3.0），在 `ThreadInfo.proto` 中补充 `ala_info = 113` 和 `game_card = 237`。
- `AlaLiveInfo` 仅保留消息存在性，内部未使用的直播字段按 protobuf 未知字段跳过。
