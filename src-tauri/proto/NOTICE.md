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
