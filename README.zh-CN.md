# Qwerty Learner Desktop

[English](README.md) | 简体中文

Qwerty Learner Desktop 将 Qwerty Learner 打包成紧凑的桌面应用，适合用来背单词、练英文输入肌肉记忆，也适合开一个小窗口摸鱼式轻量练习。

这是一个偏个人使用场景的桌面版 fork，目标是让 Qwerty Learner 能以更低打扰的小窗口运行。它不是 Qwerty Learner 本体的上游维护项目；关于原学习应用、词典内容、在线版本和产品路线的问题，请反馈到上游项目。

## 功能

- 基于 Tauri 2 的桌面应用。
- 支持通过 `--size`、`--width`、`--height` 设置启动窗口大小。
- 支持 `--always-on-top` 置顶小窗。
- 桌面版默认启用紧凑的类 TUI 主题。
- 仍然可以通过 Vite 运行浏览器版本。
- 保留 Go wrapper，可把构建后的网页作为本地独立二进制服务起来。
- 原样保留 Qwerty Learner 现有词库和打字练习流程。

## 适用场景

如果你想把 Qwerty Learner 当成本地桌面应用使用，尤其是希望开一个轻量小窗随时练习，这个项目会比较合适。

这个项目不是托管同步服务，不提供账号、云存储或多人后端。练习数据由网页应用运行时保存在本地。

这个 fork 不维护 Qwerty Learner 的词典目录、学习内容、线上部署、社区运营或浏览器优先的产品路线。

## 快速开始

先安装 Node.js、Rust、Cargo 和 Go。本项目当前通过 `npx yarn@1.22.22` 使用 Yarn 1，所以不强制要求全局安装 Yarn。

安装前端依赖：

```bash
cd qwerty-learner
npx yarn@1.22.22 install
```

运行浏览器版本：

```bash
npx yarn@1.22.22 dev
```

运行桌面开发版：

```bash
npx yarn@1.22.22 desktop:dev -- -- --size 640x420
```

构建桌面二进制：

```bash
npx yarn@1.22.22 desktop:build:bin
```

构建 Debian 安装包：

```bash
npx yarn@1.22.22 desktop:build:deb
```

构建浏览器版本：

```bash
npx yarn@1.22.22 build
```

## 桌面版用法

执行 `desktop:build:bin` 后，Linux 二进制会生成在：

```bash
qwerty-learner/src-tauri/target/release/qwerty-learner
```

示例：

```bash
./qwerty-learner/src-tauri/target/release/qwerty-learner --size 520x420
./qwerty-learner/src-tauri/target/release/qwerty-learner --width 700 --height 500
./qwerty-learner/src-tauri/target/release/qwerty-learner --size 480x360 --always-on-top
./qwerty-learner/src-tauri/target/release/qwerty-learner --size 900x650 --no-tui
```

支持的启动参数：

- `--size 640x420` 或 `--size=640x420`
- `--width 700` 或 `--width=700`
- `--height 500` 或 `--height=500`
- `--tui`
- `--no-tui`
- `--always-on-top`
- `--normal-window`

窗口大小会被限制在可用范围内，避免应用以不可见或过小的窗口启动。

## 旧版 Go Wrapper

Go wrapper 会嵌入 `webdist/`，并把浏览器构建产物作为本地独立二进制运行。

```bash
cd qwerty-learner
npx yarn@1.22.22 build
cd ..
rm -rf webdist/build
cp -r qwerty-learner/build webdist/
go build -o qwerty-learner-desktop ./...
./qwerty-learner-desktop
```

桌面分发优先使用 Tauri。Go wrapper 主要用于兼容和快速本地服务。

## 仓库结构

- `qwerty-learner/` - React/Vite 应用和 Tauri 桌面壳。
- `qwerty-learner/src-tauri/` - Tauri 2 Rust 应用。
- `internal/`、`main.go`、`webdist/` - 用于服务网页构建产物的旧版 Go wrapper。
- `scripts/` - 从 Go wrapper 发行版继承的辅助脚本。
- `qwerty-learner/docs/` - 继承的截图和轻量文档链接。

## 开发

常用检查：

```bash
cd qwerty-learner
npx yarn@1.22.22 lint
npx yarn@1.22.22 build
cd src-tauri
cargo test
```

重新生成 `webdist/build` 后，可以验证 Go wrapper：

```bash
go test ./...
go build ./...
```

这个 fork 的有限贡献范围见 [CONTRIBUTING.md](CONTRIBUTING.md)。

上游 Qwerty Learner 源码通过 `git subtree` 放在 `qwerty-learner/` 目录下。偶尔同步上游的维护说明见 [docs/UPSTREAM_SYNC.md](docs/UPSTREAM_SYNC.md)。

## 安全和隐私

应用面向本地练习，正常使用不需要凭证。不要提交本地构建产物、安装包、浏览器 profile、导出的练习数据，或包含私人内容的自定义词典。

如果要报告安全问题，请不要在公开 issue 中粘贴私人数据。可以先开一个最小化描述的 issue，再和维护者约定私下交接方式。

## 致谢

本仓库基于以下项目继续整理和扩展：

- [Qwerty Learner](https://github.com/Kaiyiwing/qwerty-learner)，原始单词记忆与打字练习应用。
- [go-qwerty-learner](https://github.com/no-src/go-qwerty-learner)，原始 Go 独立运行包装器。

## 许可证

AGPL-3.0-or-later。详见 [LICENSE](LICENSE)。
