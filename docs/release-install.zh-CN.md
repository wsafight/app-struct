# 安装发布版 CLI

## macOS 与 Linux

从选定的 GitHub Release 下载 `install.sh` 及其校验和，审阅脚本，然后用显式版本运行。脚本不会选择会变动的 `latest` 发布：

```bash
shasum -a 256 -c install.sh.sha256
bash install.sh --version <version>
```

它会选择原生 macOS 归档或 Linux glibc 归档，校验归档的 SHA-256，并安装到 `$HOME/.local/bin`。使用 `--bin-dir` 指定其他目录，`--target` 选择其他已发布目标，或 `--archive-dir` 使用已本地下载的归档和校验和。不需要 root 权限，也不会修改 PATH。下载使用 HTTPS。安装只流式写入预期的二进制条目，并在校验成功后原子替换已有二进制。校验和或解压失败会保留已安装版本。校验和用于确认下载完整性；信任来源仍是发布账号和 HTTPS。

## Windows

在 x64 Windows 上，从同一发布下载并审阅 `install.ps1` 及其校验和：

```powershell
$expected = (Get-Content install.ps1.sha256).Split()[0]
if ((Get-FileHash install.ps1 -Algorithm SHA256).Hash -ine $expected) { throw "checksum mismatch" }
./install.ps1 -Version <version>
```

Windows 默认目录是 `$env:LOCALAPPDATA\Programs\AppStruct`。`-BinDir` 和 `-ArchiveDir` 提供等价覆盖。通过操作系统的常规设置将该目录加入 PATH。两个安装器都支持用任意显式选定的发布替换版本，包括回滚。替换 CLI 不会回滚数据库迁移。

## 手动校验归档

当发布提供平台归档时，将 `.tar.gz` 和匹配的 `.sha256` 文件下载到同一目录，校验后安装其中的二进制：

```bash
shasum -a 256 -c appstruct-<version>-<target>.tar.gz.sha256
tar -xzf appstruct-<version>-<target>.tar.gz
install -m 0755 appstruct-<version>-<target>/appstruct "$HOME/.local/bin/appstruct"
```

Linux 用户可以使用 `sha256sum -c`。校验和失败时不要安装归档。crates.io 的指定版本可通过 `cargo install appstruct-cli --version <version> --locked` 安装；请核对该版本实际包含的功能。后续源码包与二进制发布应采用同一新版本。

发布标签会为 Linux x86-64/ARM64 准备 glibc 归档，为 Apple Silicon 和 Intel macOS 准备原生归档，以及 x86-64 Windows `.zip`。在 Windows 上，从 PowerShell 校验并解压：

```powershell
$archive = "appstruct-<version>-x86_64-pc-windows-msvc.zip"
$expected = (Get-Content "$archive.sha256").Split()[0]
if ((Get-FileHash $archive -Algorithm SHA256).Hash.ToLowerInvariant() -ne $expected) { throw "checksum mismatch" }
Expand-Archive $archive -DestinationPath .
```

通过 `appstruct --version` 检查版本，再[创建项目](create-project.zh-CN.md)。
