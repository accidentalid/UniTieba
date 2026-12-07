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
