# Changelog

## [Unreleased]

### Added

- 建立离线回归测试基线：单元测试、临时目录集成测试、storage 测试、真实 CLI 子进程测试，以及用合成
  `OsuDB` 写出的数据库测试；移除依赖真实 `osu!.db` 的 ignored 测试。（#7）
- 增加中文 `AGENTS.md`、`CONTRIBUTING.md`、Issue 表单与 PR 模板，并记录本轮变更。（#9）

### Changed

- `serialize_by_folder`、`serialize_by_osu_db` 及相邻路径 API 改用 `impl AsRef<Path>` 与 `Path::join`，CLI 不再把
  非 UTF-8 路径降级为空字符串。（#1）
- `FOLDER` 模式按字典序处理目录和 `.osu` 文件，跳过畸形、缺失 `.osu` 或 mapper 无法提取的目录，并按
  `song_id` 去重；目录名以第一个 ` - ` 分隔 artist 与 title，缺少分隔符时返回错误而不是输出 `"manbo"`。
  artist 自身含 ` - ` 的目录可能产生歧义，请优先使用 OsuDB 模式。（#2）
- JSON 差量校验改为与真实反序列化一致的 `Beatmapsets` / `Vec<SongWithMapper>` 结构；空数组合法，
  非法输入会报告文件路径与 serde 错误。（#3）
- `save_file_in_if_not_exists` 对已存在文件返回 `AlreadyExists`，不再静默成功；`marked_save_to` 通过原子
  `create_new` 在撞名时追加数字后缀，并新增 `marked_save_to_path` 返回实际落盘路径。（#4）
- CLI 在所有必需参数齐全时保持完全非交互；非终端的缺参调用立即非零退出并列出缺失参数。输出命名只保留
  一层时间戳/系统/主机名后缀，并打印真实路径。（#5）
- `osynic_osudb` 升级到 `0.1.7`，继承上游严格读取、长度边界与 OsuDB 写入修复；锁文件同步更新。（#6）
- 移除仅 Windows 分支使用的 `whoami` 直接依赖，默认路径改由 `LOCALAPPDATA` / `USERPROFILE` 推导，
  避免其他平台的 unused dependency 警告。（#6）
- 重写中英文 README、补充贡献者与 Agent 文档；删除 AI 生成的完成报告、乱码演示脚本与已跟踪的
  `json/` 实际样本；被忽略的 `songs/` 生成输出不进入提交。（#9）

### Fixed

- 修复硬编码反斜杠导致的非 Windows 路径失败、公开扫描入口对非 UTF-8 名称的 `unwrap` panic，以及
  `check_*_type` 与真实 JSON 结构不一致的问题。（#1、#2、#3）
- 修复 README_EN 两个 `rust,no_run` 示例缺少导入导致的 doctest 编译失败。（#7）
- 重建 CI：PR 上运行 fmt、全目标 Clippy、锁定测试、文档、Windows/macOS 与实际 Rust 1.85.0；移除
  `paths-ignore`、无效 beta/覆盖率噪声与 Node.js 20 弃用 Action，发布工作流使用维护中的 Action 与 `--locked`。（#8）

### Removed

- 删除 `docs/` 下与实际代码不符的自动生成报告、`test_interactive.ps1` 调试脚本及无引用的
  `json/` 实际样本；生成输出继续由 `.gitignore` 排除。（#9）

## [0.1.3] - 2026-04-08

### Added

- 增加 `inquire` 驱动的交互式 CLI，并更新中文/英文说明。

### Changed

- 更新依赖版本与 CLI 参数提示。
