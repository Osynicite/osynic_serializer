# AGENTS.md

本文件面向在该仓库中工作的编码 Agent 和自动维护工具。开始修改前先读完本文件；
面向人的贡献流程见 [CONTRIBUTING.md](CONTRIBUTING.md)。

## 项目概览

- `src/commands.rs`：面向使用者的库入口（按目录或 `osu!.db` 序列化、计算差量）。
- `src/functions/serialize.rs`：`Songs/` 目录与 `OsuDB` 到 `Song` / `SongWithMapper` 的转换。
- `src/functions/check.rs`：目录、数据库与差量 JSON 校验，以及 Windows 默认 osu! 路径检测。
- `src/functions/diff.rs`：按 ID 计算集合/歌曲差量；`src/functions/parse.rs`：字段映射与 ID 提取。
- `src/functions/storage.rs`、`mark.rs`、`walker.rs`：不覆盖写入、时间戳文件名与确定性目录遍历。
- `src/main.rs`：`osynic-sl` CLI，仅在 `cli` feature 下构建；`Cargo.toml` 用 `required-features` 约束该二进制。
- `tests/`：离线单元/集成/CLI 子进程测试与临时目录辅助代码。
- `README_EN.md` 通过 `#![doc = include_str!("../README_EN.md")]` 成为 crate 文档，其中 Rust 示例必须是可编译的
  `rust,no_run` doctest。

## 必须遵守的不变量

1. **JSON 字段与形状是公开契约。** 保持 `song_id`、`artist_name`、`mapper_name`、`song_name`、`no_video`
   以及 `{"beatmapset_ids":[...]}` 不变；改变字段或大小写必须更新测试、README 与 CHANGELOG。
2. **转换规则要成对且有确定性。** OsuDB 与 folder 模式都按 `song_id` 去重并保留首次出现；
   folder 模式按字典序扫描，畸形/不完整目录跳过，mapper 缺失时不得猜整段文件名。
3. **公开入口不 panic。** 路径使用 `Path`/`PathBuf` 和 `impl AsRef<Path>`，不得用 `to_str().unwrap_or_default()`
   静默变空；文件系统里的非 UTF-8 名称返回错误；不信任外部 JSON、文件名与数字输入。
4. **差量方向不能反转。** `diff_sets(old, new)` / `diff_songs(old, new)` 返回 `new` 中不在 `old` 的项；
   `check_*` 必须与真实 serde 反序列化类型一致，空集合合法。
5. **输出不能静默丢失。** 新文件使用 `create_new` 原子创建；同名时 `marked_save_to_path` 追加序号并返回实际路径，
   CLI 打印的必须是该路径。`save_file_in_if_not_exists` 对已存在文件返回 `AlreadyExists`。
6. **CLI 非交互调用不能阻塞。** 所有必需参数齐全时永不提示；stdin/stdout 不是终端且缺参时立即非零退出。
   只有真实终端允许交互提示。
7. **测试与夹具规则。** 不依赖真实 `osu!.db`、本机 osu! 安装、网络、当前时间或私人存档；用临时目录和合成的
   `OsuDB`/`.osu` 文件名重建最小场景。新增缺陷先写失败回归，测试中保留行为断言而非只打印。
8. **禁止提交私人数据与生成物。** 不提交 `osu!.db`、生成的 `songs/`、`output/`、带主机名的导出 JSON、
   `target/`、`test_output/`、凭据或本机绝对路径。真实元数据只用于本地只读冒烟。
9. **文档服从组织规范。** 纯 Markdown，无装饰性 emoji、HTML 居中、无依据的性能/兼容性承诺；中英文 README
   同序同表同代码块；新增事实以代码、测试或上游文档为依据。

## 常用命令

从仓库根目录运行，与 CI 保持一致：

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo doc --no-deps --all-features --locked
cargo +1.85.0 test --all-features --locked
```

仓库声明的 MSRV 是 Rust 1.85.0；只维护根目录单一 `Cargo.lock`，依赖变化后运行 `cargo update -p <crate> --precise <version>`
并保持 `--locked` 命令通过。不要新增嵌套锁文件。Windows 本地验证也要跑完整测试；最低版本测试用已安装的
`1.85.0` 工具链。

## 测试策略

- `tests/common/mod.rs` 提供唯一临时目录和合成 `Songs/<id> Artist - Title/...osu`；Drop 时清理。
- `tests/library.rs` 覆盖跨平台路径、去重、跳过畸形/不完整目录、合成 `OsuDB::save` 后读回；Unix 下额外覆盖
  非 UTF-8 目录名不 panic。
- `tests/diff_and_validation.rs` 用表驱动/具体断言覆盖空集合、完全重叠、顺序、重复项与错误形状。
- `tests/storage.rs` 覆盖不覆盖已有文件与连续保存返回不同真实路径。
- `tests/cli.rs` 通过 `CARGO_BIN_EXE_osynic-sl` 启动真实子进程并设置 20 秒超时，覆盖 songs/sets 导出、非 TTY
  缺参、非法差量与空差量；不得用人工演示替代。

## 工作方式

- 先检查 `git status`；不要覆盖未提交改动，只暂存本任务文件。
- 一个逻辑改动一个提交，使用 Conventional Commits 并在正文引用 `Refs:` / `Fixes:`。
- 提交前查看 `git diff --check` 与完整 diff；推送后等待并检查 CI 的每个 job 与 annotations。
- 文档以实际公开 API、CLI 参数和可复现命令为准；不要手改生成物或加入无证据结论。
- 版本号、Tag 和发布由维护者决定；普通 PR 不发布，未经明确授权不要推送 Tag 或执行 `cargo publish`。
