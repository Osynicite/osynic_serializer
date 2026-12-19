# Contributing to Osynic Serializer

感谢你愿意改进这个项目。本文覆盖开发环境、质量门禁和提交要求；使用编码 Agent 时也请先读
[AGENTS.md](AGENTS.md)。

## 开发环境

- Rust 1.85.0 或更高版本（项目 MSRV 为 1.85.0，edition 2024）。
- 可选：Node.js 仅用于你自行运行文档/平台脚本，本仓库构建不依赖 Node.js。
- 本 crate 没有 WASM 绑定目标；不要为本项目添加不存在的 `wasm/` 命令或目录。

```bash
git clone https://github.com/Osynicite/osynic_serializer.git
cd osynic_serializer
git switch -c fix/short-description
```

## 提交前检查

在仓库根目录执行，CI 使用同一组命令：

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo doc --no-deps --all-features --locked
cargo +1.85.0 test --all-features --locked
```

`cargo test --all-features --locked` 已包含单元测试、集成测试、真实 CLI 子进程测试与 README doctest。
如果修改了 `README_EN.md` 的 Rust 示例，请保持代码块为 `rust,no_run` 并实际运行 doctest。

## 测试与夹具

- 新功能或 bug 修复必须带测试；优先在 `tests/` 用临时目录与合成数据构造最小场景，或使用 `OsuDB::save` 写出的
  小型合成数据库。
- 不依赖真实 `osu!.db`、本机 osu! 安装、网络、当前日期或私人成绩。`#[ignore]` 的真实数据库测试不再接受。
- 真实数据库可能包含玩家名、本地路径和成绩，**不要**把它作为 Issue 附件、测试夹具或提交内容。
- 需要报告解析问题时，请提供最小合成字节序列、文件名或脱敏步骤，并说明复现命令。
- folder 命名、mapper 提取、JSON 校验、差量与 storage 的边界都要有具体断言；不要只写打印结果的测试。

## 报告 Issue

使用仓库的 [Issue 表单](https://github.com/Osynicite/osynic_serializer/issues/new/choose)，尽量包含：

1. crate 版本 / commit SHA、rustc 版本与操作系统；
2. 使用的模式（`osudb` / `folder`）、JSON 类型（`songs` / `sets`）与差量输入形状；
3. 最小可复现的目录/文件名或合成步骤；
4. 预期结果与实际错误、退出码。

不要提供真实数据库、带主机名/用户名的导出文件、Token 或其他敏感信息。

## Pull Request

- 一个 PR 聚焦一个主题，并在描述中写 `Fixes #<issue>` / `Closes #<issue>`。
- 说明行为变化、兼容性影响、MSRV 与你实际执行过的验证命令。
- 保持现有 JSON 字段、CLI 参数与库入口兼容；如必须改变行为，明确写在 PR 描述与
  [CHANGELOG.md](CHANGELOG.md) 中。
- 等待 `Format, lint, test and docs`、`Test (windows-latest)`、`Test (macos-15-intel)` 与
  `Minimum supported Rust version (1.85.0)` 全部成功后再合并。
- 文档统一改造单独成 PR，不与正确性/依赖修改混在一起；README 中英文保持同序、同表、同代码块数。

## 发布版本

版本号、CHANGELOG 发布日期、Tag 与 GitHub Release 由维护者决定。`v*` Tag 触发的 `release.yml`
只构建并附加各平台二进制，不会自动发布到 crates.io；普通 PR 不会发布。未经维护者明确要求，不要推送 Tag、
改写版本号或执行 `cargo publish`。

## 代码风格

- 运行 `cargo fmt`，保持 `clippy --all-targets --all-features --locked -- -D warnings` 通过，不加全局 allow。
- 面向不可信输入返回 `Error`，避免 panic 和静默回退为空路径/空内容；文件写入必须具备不覆盖语义。
- 新增公开类型/函数应有简洁 rustdoc；注释解释原因而非复述代码。
- 不提交性能数字，除非附带可复现的方法与环境；不写没有夹具支持的“完全兼容”。

## License

提交贡献即表示你同意按仓库的 [MIT License](LICENSE) 授权你的贡献。上游依赖
[osynic_osudb](https://github.com/Osynicite/osynic_osudb) 以 MIT License 发布，其解析实现源自 osu-db。
