# 安装

AppStruct 可以从源码检出安装。已安装 CLI？直接[创建项目](create-project.zh-CN.md)。

## 选择路径

1. **Dev Container** — 推荐的首次运行路径，在容器内构建源码 CLI 并启动 PostgreSQL。
2. **本地源码安装 CLI** — 不使用容器时，在主机安装工具链。
3. [已发布安装器](release-install.zh-CN.md) — 仅在 GitHub Release 提供带校验和的归档之后使用。

## 环境要求

使用 Dev Container 时，主机需要 Docker、VS Code 和 Dev Containers 扩展。下列工具由容器提供；
仅在本地源码安装路径中需要在主机自行安装。

| 依赖 | 所需版本 | 用途 |
| --- | --- | --- |
| Rust | 1.99.0，带 rustfmt 和 Clippy | CLI 和生成的后端 |
| PostgreSQL | 推荐 17 | 迁移和生成的 API |
| Node.js | 推荐 24 | 生成的 Web 应用 |
| pnpm | 11.25.0 | 按锁文件安装 Web 依赖 |
| Docker Compose | 当前版本，可选 | 仅用于 `database.dev.mode: managed` |

仓库根目录的 `rust-toolchain.toml` 以及每个生成的项目都会固定 Rust 1.99.0。

## 推荐首次运行路径：Dev Container

安装 Docker 和 VS Code 的 Dev Containers 扩展，在 VS Code 中打开本仓库并选择
**Reopen in Container**。容器提供 Rust 1.99.0、Node.js 24、pnpm 11.25.0 和 PostgreSQL 17，
并在创建时构建 `appstruct`。

在容器终端中运行：

```bash
appstruct init notes --template minimal
cd notes
appstruct migrate dev --accept
appstruct doctor
appstruct dev
```

容器已为此示例设置 `DATABASE_URL`，无需编辑 `.env`。看到
`AppStruct development environment is ready` 后，打开转发的 5173 端口并创建一条 Note。
API 使用转发的 3000 端口。请从仓库根目录执行命令；示例项目位于 `notes/`。

## 安装 CLI

从 AppStruct 仓库根目录执行：

```bash
rustup toolchain install 1.99.0 --component clippy,rustfmt
cargo build --release --locked -p appstruct-cli
./target/release/appstruct --version
```

从工作区根目录构建是刻意为之：这样 Cargo 会遵守已提交的根目录 `Cargo.lock`。在当前源码布局下，`cargo install --path crates/appstruct-cli --locked` 不会使用该工作区锁文件，因此不是可复现的安装路径。

可以将本次检出中的 `target/release` 加入 `PATH`，也可以把构建好的二进制安装到已有的用户目录（该目录需在 `PATH` 中）。例如在 macOS 或 Linux 上：

```bash
install -d "$HOME/.local/bin"
install -m 0755 target/release/appstruct "$HOME/.local/bin/appstruct"
```

确认已安装的二进制和所需工具可见：

```bash
appstruct --version
rustc --version
pnpm --version
```

将本次检出切换到另一个 AppStruct 修订后，请重新执行锁定的发布构建并替换已安装的二进制。

## 下一步

[选择模板和数据库](create-project.zh-CN.md)，或[接入已有 PostgreSQL](existing-database.zh-CN.md)。
