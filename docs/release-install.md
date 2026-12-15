# Install a released CLI

## macOS and Linux

Download `install.sh` and its checksum from the selected GitHub release, review the script, then
run it with an explicit version. The script does not select a moving `latest` release:

```bash
shasum -a 256 -c install.sh.sha256
bash install.sh --version <version>
```

It chooses the native macOS archive or Linux glibc archive, verifies the archive SHA-256 and
installs into `$HOME/.local/bin`. Use `--bin-dir` for another directory, `--target` to select a
published target, or `--archive-dir` for archives and checksums already downloaded locally.
No root access is needed, and PATH is not modified. Downloads use HTTPS. Installation streams only
the expected binary entry and atomically replaces an existing binary after verification succeeds.
A checksum or extraction failure preserves the installed version. Checksums establish download
integrity; the release account and HTTPS remain the trust source.

## Windows

On x64 Windows, download and review `install.ps1` and its checksum from the same release:

```powershell
$expected = (Get-Content install.ps1.sha256).Split()[0]
if ((Get-FileHash install.ps1 -Algorithm SHA256).Hash -ine $expected) { throw "checksum mismatch" }
./install.ps1 -Version <version>
```

The Windows default is `$env:LOCALAPPDATA\Programs\AppStruct`. `-BinDir` and `-ArchiveDir` provide
equivalent overrides. Add that directory to PATH using the normal operating-system settings.
Both installers support replacing a version with any explicitly selected release, including a
rollback. Replacing a CLI does not roll back database migrations.

## Verify archives manually

When a release provides a platform archive, download both the `.tar.gz` and matching `.sha256`
file into one directory, verify it, and install the contained binary:

```bash
shasum -a 256 -c appstruct-<version>-<target>.tar.gz.sha256
tar -xzf appstruct-<version>-<target>.tar.gz
install -m 0755 appstruct-<version>-<target>/appstruct "$HOME/.local/bin/appstruct"
```

Linux users may use `sha256sum -c` instead. Do not install an archive when its checksum fails.
Use `cargo install appstruct-cli --version <version> --locked` for a selected crates.io version,
and check which features that version includes. Future source and binary releases should use
the same new version.

Release tags prepare Linux glibc archives for x86-64/ARM64, native archives for Apple Silicon and
Intel macOS, and an x86-64 Windows `.zip`. On Windows, verify and expand it from
PowerShell:

```powershell
$archive = "appstruct-<version>-x86_64-pc-windows-msvc.zip"
$expected = (Get-Content "$archive.sha256").Split()[0]
if ((Get-FileHash $archive -Algorithm SHA256).Hash.ToLowerInvariant() -ne $expected) { throw "checksum mismatch" }
Expand-Archive $archive -DestinationPath .
```

Confirm the version with `appstruct --version`, then [create a project](create-project.md).
