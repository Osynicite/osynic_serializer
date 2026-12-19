## 摘要

<!-- 这个 PR 解决了什么问题？有哪些关键实现选择？ -->

## 关联 Issue

<!-- 使用 Fixes #123 / Closes #123 让合并后自动关闭。 -->

Fixes #

## 改动类型

- [ ] Bug 修复
- [ ] 新功能
- [ ] 测试或开发基础设施
- [ ] 文档 / Agent 适配
- [ ] 依赖或构建更新

## 验证

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --all-targets --all-features --locked -- -D warnings`
- [ ] `cargo test --all-features --locked`
- [ ] `cargo doc --no-deps --all-features --locked`
- [ ] `cargo +1.85.0 test --all-features --locked`（MSRV 变更或依赖变更时必选）
- [ ] 修改文档时：本地链接、YAML 与中英文 README 的标题/表格/代码块数量已核对

补充验证或无法运行的项目：

## 兼容性与文档

- [ ] 已说明公共 API、CLI 行为、JSON 字段/文件格式或 MSRV 的兼容性影响
- [ ] 已同步相关 README / rustdoc / `CHANGELOG.md`
- [ ] 没有提交 `osu!.db`、`songs/`、`output/`、`target/` 或其他生成物 / 私人数据
