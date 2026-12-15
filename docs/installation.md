# Installation

Build the CLI from a checkout or use a verified release. Already installed? [Create a project](create-project.md).

## Choose a path

1. **Dev Container** — recommended first run; builds the source CLI and starts PostgreSQL.
2. **Local source CLI** — install the toolchain on the host when a container is unsuitable.
3. [Published release](release-install.md) — only after a GitHub release publishes checksummed archives.

## Requirements

The Dev Container needs Docker and VS Code with Dev Containers on the host. The tools below are
provided inside the container; install them on the host only for the local source path.

| Dependency | Required version | Used for |
| --- | --- | --- |
| Rust | 1.99.0 with rustfmt and Clippy | CLI and generated backend |
| PostgreSQL | 17 recommended | migrations and generated API |
| Node.js | 24 recommended | generated Web application |
| pnpm | 11.25.0 | locked Web dependency installation |
| Docker Compose | Current release, optional | `database.dev.mode: managed` only |

The root `rust-toolchain.toml` and every generated project pin Rust 1.99.0.

## Recommended First Run: Dev Container

Install Docker and the VS Code Dev Containers extension, open this repository in VS Code, and
choose **Reopen in Container**. The container provides Rust 1.99.0, Node.js 24, pnpm 11.25.0,
and a PostgreSQL 17 service. It builds `appstruct` during container setup.

In the container terminal, run:

```bash
appstruct init notes --template minimal
cd notes
appstruct migrate dev --accept
appstruct doctor
appstruct dev
```

The container sets `DATABASE_URL` for this example; no `.env` edit is needed. Wait for
`AppStruct development environment is ready`, then open forwarded port 5173 and create a Note.
Port 3000 is forwarded for the API. Run these commands from the repository root; the example
project is created in `notes/`.

## Install The CLI

From the AppStruct repository root:

```bash
rustup toolchain install 1.99.0 --component clippy,rustfmt
cargo build --release --locked -p appstruct-cli
./target/release/appstruct --version
```

Building from the workspace root is intentional: it makes Cargo honor the committed root
`Cargo.lock`. `cargo install --path crates/appstruct-cli --locked` does not use that workspace
lock in the current source layout and is therefore not the reproducible installation path.

Either add `target/release` from this checkout to `PATH`, or install the built binary into an
existing user-owned directory on `PATH`. For example, on macOS or Linux:

```bash
install -d "$HOME/.local/bin"
install -m 0755 target/release/appstruct "$HOME/.local/bin/appstruct"
```

Confirm that the installed binary and required tools are visible:

```bash
appstruct --version
rustc --version
pnpm --version
```

Re-run the locked release build and replace the installed binary after switching this checkout
to another AppStruct revision.

## Next steps

[Choose a template and database](create-project.md) or [import an existing PostgreSQL schema](existing-database.md).
