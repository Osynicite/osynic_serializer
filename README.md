# Osynic Serializer

[![CI](https://github.com/Osynicite/osynic_serializer/actions/workflows/ci.yml/badge.svg)](https://github.com/Osynicite/osynic_serializer/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/osynic_serializer)](https://crates.io/crates/osynic_serializer)
[![docs.rs](https://img.shields.io/docsrs/osynic_serializer)](https://docs.rs/osynic_serializer)
[![MIT License](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

[English](README_EN.md) · 中文

`osynic_serializer` 是一个读取本地 osu! 谱面元数据、导出 songs/sets JSON 并计算差量的 Rust 库与命令行工具，
基于 [osynic_osudb](https://github.com/Osynicite/osynic_osudb) 解析 `osu!.db`。本项目不是 osu! 官方产品，
不修改 osu! 安装目录中的数据库，也不负责下载谱面。

## 支持范围

| 能力 | Rust | CLI | WebAssembly | 说明 |
| --- | --- | --- | --- | --- |
| 读取 `osu!.db` | 支持 | `--algorithm osudb` | 未提供 | 委托 `osynic_osudb` 解析；每个 beatmapset 取首个谱面 |
| 扫描 `Songs/` | 支持 | `--algorithm folder` | 未提供 | 依赖目录与 `.osu` 文件命名约定，不读取 `.osu` 文件内容 |
| 导出 songs JSON | 支持 | `-t songs` | 未提供 | 数组，每项含 `song_id`、`artist_name`、`mapper_name`、`song_name`、`no_video` |
| 导出 sets JSON | 支持 | `-t sets` | 未提供 | 写成 `{"beatmapset_ids":[...]}` |
| JSON 差量 | `diff_songs`、`diff_sets` | `--diff` | 未提供 | 输出新集合中旧集合没有的项 |
| 写回 `osu!.db` | 不支持 | 不支持 | 未提供 | 本 crate 只做读取、转换与差量 |

`osu!.db` 的格式版本支持由上游 `osynic_osudb 0.1.7` 决定；上游显式处理 `20140609`、`20191106`、
`20250107` 变更点，但未由测试夹具覆盖的客户端版本或私有扩展不保证可读。`FOLDER` 模式是命名启发式：
目录名应为 `<beatmapset_id> <artist> - <title> [no video]`，以第一个 ` - ` 分隔 artist 和 title，
因此 artist 自身含 ` - ` 时可能解析错误；需要准确元数据时优先使用 OsuDB 模式。文本字段缺失时输出空字符串。

## 安装

`crates.io` 当前最新发布为 `0.1.3`；仓库 `master` 上的修复尚未发布新版本。要使用当前源码，请克隆后执行：

```bash
cargo install --path . --locked
```

发布新版本后可改用 `cargo install osynic_serializer --locked`。要求 Rust 1.85.0 及以上（edition 2024）。
仅作为库使用时可以关闭默认 CLI 依赖：

```toml
[dependencies]
osynic_serializer = { version = "0.1.3", default-features = false }
```

## Rust 快速开始

下面的示例读取包含 `osu!.db` 的目录，并打印前三个 beatmapset。它不会修改数据库文件。

```rust,no_run
use osynic_serializer::commands::serialize_by_osu_db;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let songs = serialize_by_osu_db("C:/osu!")?;
    println!("{} beatmap sets", songs.songs.len());
    for song in songs.songs.iter().take(3) {
        println!(
            "{} - {} ({})",
            song.artist_name, song.song_name, song.mapper_name
        );
    }
    Ok(())
}
```

请把示例路径替换为实际的 osu! 安装目录；使用 `Songs/` 目录时调用 `serialize_by_folder`。
真实数据库可能包含玩家名、本地路径和成绩，不应作为 Issue 附件或测试夹具提交。

## 命令行工具

二进制名称为 `osynic-sl`。所有必需参数齐全时命令行不会提问，适合脚本与 Agent 使用；
在真实终端中省略参数会进入交互提示，stdin 或 stdout 不是终端时缺参则立即报错退出。

```bash
# 从 osu!.db 导出 songs
cargo run --release -- -t songs -a osudb -p "C:/osu!" -o "./output"

# 从 Songs/ 目录导出 sets，并与远程列表做差量
osynic-sl -t sets -a folder -p "./osu" -d "./remote-sets.json" -o "./missing"

# 交互模式：仅在真实终端中可用
osynic-sl
```

| 参数 | 简写 | 非交互调用 | 说明 |
| --- | --- | --- | --- |
| `--algorithm` | `-a` | 必需 | `osudb`（读取 `osu!.db`）或 `folder`（扫描 `Songs/`） |
| `--json-type` | `-t` | 必需 | `songs`（详细元数据数组）或 `sets`（beatmapset ID 包装对象） |
| `--path` | `-p` | 必需 | osu! 安装根目录，其下含 `osu!.db` 或 `Songs/` |
| `--diff` | `-d` | 可选 | 与 `--json-type` 相同格式的新集合 JSON；输出本地缺失项 |
| `--output` | `-o` | 必需 | 输出目录；交互模式默认建议 `./output` |
| `--help` | `-h` | 可选 | 显示帮助；`--version` / `-V` 显示版本 |

输出文件名为 `<diff_?><songs|sets>_<dm|m>_<时间>_<系统>_<主机名>.json`，分别对应是否差量、
JSON 类型以及算法；同一秒内撞名时追加 `_1`、`_2` 等后缀，已有文件不会被覆盖。程序打印的是实际落盘路径。
Windows 交互模式会尝试检测当前用户的 osu! 安装；其他系统请显式传入路径。

## 使用约定

- 差量方向为“旧集合”对“新集合”：`diff_sets(&local, &remote)` 返回 `remote` 中 `local` 没有的 ID；
  CLI 的 `--diff` 文件作为新集合。输出保持新集合顺序并保留重复输入项。
- 差量输入必须完整符合 songs 数组或 sets 包装对象结构；空数组与 `{"beatmapset_ids":[]}` 是合法输入。
- `FOLDER` 扫描按字典序处理目录和 `.osu` 文件；格式不合法的目录、缺少 `.osu` 或无法提取 mapper 的目录会被跳过。
  同一 beatmapset ID 只保留第一个有效目录，mapper 取排序后第一个 `.osu` 文件名中最后一个 `(<mapper>)`。
- `OsuDB` 模式对同一 beatmapset 的多个难度只保留首次出现的记录；`beatmapset_id` 映射为 `song_id`，
  `artist_unicode`/`title_unicode` 缺失时为空串，`creator` 映射为 `mapper_name`，`disable_video` 映射为 `no_video`。
- 公共 API 的路径参数接受 `impl AsRef<Path>`；非 UTF-8 文件/目录名返回错误而不是 panic。
- 输出写入使用原子性的 `create_new`；`save_file_in_if_not_exists` 遇到已存在文件会返回 `AlreadyExists`。

## 开发

CI 在 Ubuntu、Windows、macOS 与最低支持的 Rust 1.85.0 上运行下列检查：

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo doc --no-deps --all-features --locked
cargo +1.85.0 test --all-features --locked
```

- 贡献流程：[CONTRIBUTING.md](CONTRIBUTING.md)
- 编码 Agent 指引：[AGENTS.md](AGENTS.md)
- 变更记录：[CHANGELOG.md](CHANGELOG.md)
- Rust API：[docs.rs/osynic_serializer](https://docs.rs/osynic_serializer)

## 致谢与许可

感谢 [osynic_osudb](https://github.com/Osynicite/osynic_osudb) 提供 osu! 数据库解析与写入实现。
本项目与 osu! 官方无关；使用相关资源时请遵守 osu! 的服务条款与社区规则。

本项目以 [MIT License](LICENSE) 开源。
