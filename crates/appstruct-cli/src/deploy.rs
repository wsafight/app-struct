mod manifest;
mod review;

use clap::{Subcommand, ValueEnum};
pub(crate) use manifest::write_manifest;
use manifest::{MANIFEST_PATH, invalid, portable_path, verify_manifest};
#[cfg(test)]
use manifest::{ReleaseManifest, safe_relative};
use std::{
    fs, io,
    path::{Path, PathBuf},
    process::ExitCode,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub(crate) enum DeployPlatform {
    Fly,
    Railway,
    Coolify,
    Caddy,
}

#[derive(Debug, Subcommand)]
pub(crate) enum DeployCommand {
    /// Verify that release artifacts still match the immutable build manifest.
    Verify,
    Review(review::Candidate),
    Approve(review::Approval),
    Record(review::Record),
    /// Generate or verify secret-free deployment configuration for a target platform.
    Config {
        #[arg(long, value_enum)]
        platform: DeployPlatform,
        /// Relative output path inside the project (defaults to deploy/fly.toml, deploy/railway.json, deploy/coolify.yaml, or deploy/compose.https.yaml).
        #[arg(long)]
        output: Option<PathBuf>,
        /// Verify that the existing file matches the rendered configuration without writing.
        #[arg(long)]
        check: bool,
        /// Replace an existing configuration file.
        #[arg(long)]
        force: bool,
    },
}

pub(crate) fn run(project: &Path, command: &DeployCommand) -> ExitCode {
    match command {
        DeployCommand::Review(candidate) => review::run(review::inspect(project, candidate)),
        DeployCommand::Approve(approval) => review::run(review::approve(project, approval)),
        DeployCommand::Record(record) => review::run(review::record(project, record)),
        DeployCommand::Verify => match verify_manifest(project) {
            Ok(manifest) => {
                if crate::report::is_json() {
                    crate::report::success(&serde_json::json!({
                        "command": "deploy verify",
                        "manifest": MANIFEST_PATH,
                        "appstruct_version": manifest.appstruct_version,
                        "source_id": manifest.source_id,
                        "build_id": review::digest(&manifest),
                        "file_count": manifest.files.len(),
                    }));
                } else {
                    println!(
                        "Release artifacts verified: {} files ({})",
                        manifest.files.len(),
                        MANIFEST_PATH
                    );
                }
                ExitCode::SUCCESS
            }
            Err(error) => crate::report::fail(
                "AS6501",
                crate::report::ErrorCategory::Build,
                format!("release verification failed: {error}"),
                crate::report::ExitClass::Validation,
            ),
        },
        DeployCommand::Config {
            platform,
            output,
            check,
            force,
        } => run_config(project, *platform, output.as_deref(), *check, *force),
    }
}

fn run_config(
    project: &Path,
    platform: DeployPlatform,
    output: Option<&Path>,
    check: bool,
    force: bool,
) -> ExitCode {
    if check && force {
        return crate::report::fail(
            "AS6502",
            crate::report::ErrorCategory::Build,
            "`--check` cannot be combined with `--force`",
            crate::report::ExitClass::Usage,
        );
    }
    let ir = match appstruct_compiler::compile_project(project) {
        Ok(ir) => ir,
        Err(diagnostics) => {
            return crate::report::fail_diagnostics(
                crate::report::ErrorCategory::Validation,
                diagnostics,
            );
        }
    };
    let default_path = match platform {
        DeployPlatform::Fly => Path::new("deploy/fly.toml"),
        DeployPlatform::Railway => Path::new("deploy/railway.json"),
        DeployPlatform::Coolify => Path::new("deploy/coolify.yaml"),
        DeployPlatform::Caddy => Path::new("deploy/compose.https.yaml"),
    };
    let relative = output.unwrap_or(default_path);
    let portable = match portable_path(relative) {
        Ok(value) => value,
        Err(error) => {
            return crate::report::fail(
                "AS6502",
                crate::report::ErrorCategory::Build,
                format!("invalid deployment config path: {error}"),
                crate::report::ExitClass::Validation,
            );
        }
    };
    if let Err(error) = ensure_no_symlink_components(project, Path::new(&portable)) {
        return crate::report::fail(
            "AS6502",
            crate::report::ErrorCategory::Build,
            format!("invalid deployment config path: {error}"),
            crate::report::ExitClass::Validation,
        );
    }
    let rendered = render_platform_config(platform, &ir);
    let destination = project.join(&portable);
    let platform_name = match platform {
        DeployPlatform::Fly => "fly",
        DeployPlatform::Railway => "railway",
        DeployPlatform::Coolify => "coolify",
        DeployPlatform::Caddy => "caddy",
    };
    if check {
        return check_config_file(&destination, &rendered, platform_name, &portable);
    }
    if destination.exists() && !force {
        return crate::report::fail(
            "AS6502",
            crate::report::ErrorCategory::Build,
            format!("`{portable}` already exists; pass `--force` to overwrite it"),
            crate::report::ExitClass::Validation,
        );
    }
    if let Some(parent) = destination.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        return crate::report::fail(
            "AS6502",
            crate::report::ErrorCategory::Build,
            format!("cannot create directory for `{portable}`: {error}"),
            crate::report::ExitClass::Environment,
        );
    }
    if let Err(error) = fs::write(&destination, rendered) {
        return crate::report::fail(
            "AS6502",
            crate::report::ErrorCategory::Build,
            format!("cannot write `{portable}`: {error}"),
            crate::report::ExitClass::Environment,
        );
    }
    if crate::report::is_json() {
        crate::report::success(&serde_json::json!({
            "command": "deploy config",
            "platform": platform_name,
            "path": portable,
            "checked": false,
        }));
    } else {
        println!("Wrote {platform_name} deployment config to {portable}");
    }
    ExitCode::SUCCESS
}

fn check_config_file(
    destination: &Path,
    rendered: &str,
    platform_name: &str,
    portable: &str,
) -> ExitCode {
    match fs::read_to_string(destination) {
        Ok(existing) if existing == rendered => {
            if crate::report::is_json() {
                crate::report::success(&serde_json::json!({
                    "command": "deploy config",
                    "platform": platform_name,
                    "path": portable,
                    "checked": true,
                    "matches": true,
                }));
            } else {
                println!("Deployment config is current: {portable}");
            }
            ExitCode::SUCCESS
        }
        Ok(_) => crate::report::fail(
            "AS6502",
            crate::report::ErrorCategory::Build,
            format!("deployment config `{portable}` differs from the expected template"),
            crate::report::ExitClass::Validation,
        ),
        Err(error) => crate::report::fail(
            "AS6502",
            crate::report::ErrorCategory::Build,
            format!("cannot read `{portable}`: {error}"),
            crate::report::ExitClass::Validation,
        ),
    }
}

fn ensure_no_symlink_components(project: &Path, relative: &Path) -> io::Result<()> {
    let mut current = project.to_path_buf();
    for component in relative.components() {
        current.push(component);
        match fs::symlink_metadata(&current) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err(invalid(format!(
                    "`{}` must not traverse or target a symlink",
                    relative.display()
                )));
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => break,
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

fn render_platform_config(platform: DeployPlatform, ir: &appstruct_ir::AppIr) -> String {
    let mut required_secrets = vec!["DATABASE_URL"];
    if ir.auth.enabled {
        required_secrets.extend(["APPSTRUCT_FRONTEND_URL", "APPSTRUCT_ALLOWED_ORIGIN"]);
    }
    if ir.billing.enabled {
        match ir.billing.provider.as_deref() {
            Some("polar") => {
                required_secrets.extend([
                    "APPSTRUCT_POLAR_ACCESS_TOKEN",
                    "APPSTRUCT_POLAR_WEBHOOK_SECRET",
                ]);
            }
            _ => {
                required_secrets.extend([
                    "APPSTRUCT_STRIPE_SECRET_KEY",
                    "APPSTRUCT_STRIPE_WEBHOOK_SECRET",
                ]);
            }
        }
    }
    match platform {
        DeployPlatform::Fly => format!(
            concat!(
                "# Generated by `appstruct deploy config --platform fly`.\n",
                "# Run `appstruct build` before `fly deploy --config deploy/fly.toml`.\n",
                "# Inject secrets via `fly secrets set {}` — never commit credentials here.\n\n",
                "app = {:?}\n\n",
                "[build]\n",
                "  dockerfile = \"../Dockerfile\"\n\n",
                "[env]\n",
                "  APPSTRUCT_BIND = \"0.0.0.0:3000\"\n",
                "  APPSTRUCT_ENV = \"production\"\n\n",
                "[http_service]\n",
                "  internal_port = 3000\n",
                "  force_https = true\n",
                "  auto_stop_machines = \"off\"\n",
                "  auto_start_machines = true\n",
                "  min_machines_running = 1\n\n",
                "  [[http_service.checks]]\n",
                "    interval = \"15s\"\n",
                "    timeout = \"5s\"\n",
                "    grace_period = \"10s\"\n",
                "    method = \"GET\"\n",
                "    path = \"/health/ready\"\n"
            ),
            required_secrets.join(" "),
            ir.app.name,
        ),
        DeployPlatform::Railway => {
            let value = serde_json::json!({
                "$schema": "https://railway.com/railway.schema.json",
                "build": {
                    "builder": "DOCKERFILE",
                    "dockerfilePath": "Dockerfile"
                },
                "deploy": {
                    "healthcheckPath": "/health/ready",
                    "healthcheckTimeout": 30,
                    "restartPolicyType": "ON_FAILURE",
                    "restartPolicyMaxRetries": 5
                }
            });
            let mut text =
                serde_json::to_string_pretty(&value).expect("serializable railway config");
            text.push('\n');
            text
        }
        DeployPlatform::Coolify => render_coolify_config(&ir.app.name, &required_secrets),
        DeployPlatform::Caddy => render_caddy_config(&ir.app.name, &required_secrets),
    }
}

fn render_coolify_config(app_name: &str, required_secrets: &[&str]) -> String {
    format!(
        concat!(
            "# Generated by `appstruct deploy config --platform coolify`.\n",
            "# Import this Docker Compose file in Coolify and configure secrets in Coolify's Environment UI.\n",
            "# Required secrets: {} — never commit credentials here.\n\n",
            "services:\n",
            "  app:\n",
            "    build:\n",
            "      context: ..\n",
            "      dockerfile: Dockerfile\n",
            "    environment:\n",
            "      APPSTRUCT_BIND: \"0.0.0.0:3000\"\n",
            "      APPSTRUCT_ENV: \"production\"\n",
            "      DATABASE_URL: \"${{DATABASE_URL}}\"\n",
            "      SERVICE_FQDN_APP_3000: \"${{SERVICE_FQDN_APP_3000}}\"\n",
            "    expose:\n",
            "      - \"3000\"\n",
            "    healthcheck:\n",
            "      test: [\"CMD\", \"curl\", \"-fsS\", \"http://127.0.0.1:3000/health/ready\"]\n",
            "      interval: 15s\n",
            "      timeout: 5s\n",
            "      retries: 5\n",
            "      start_period: 10s\n",
            "    restart: unless-stopped\n",
            "    labels:\n",
            "      appstruct.app: {:?}\n"
        ),
        required_secrets.join(" "),
        app_name,
    )
}

fn render_caddy_config(app_name: &str, required_secrets: &[&str]) -> String {
    format!(
        concat!(
            "# Generated by `appstruct deploy config --platform caddy`.\n",
            "# Single-host automatic HTTPS stack (Caddy + AppStruct). Set APP_DOMAIN and secrets in your host environment.\n",
            "# Required secrets: {} — never commit credentials here.\n\n",
            "services:\n",
            "  app:\n",
            "    build:\n",
            "      context: ..\n",
            "      dockerfile: Dockerfile\n",
            "    environment:\n",
            "      APPSTRUCT_BIND: \"0.0.0.0:3000\"\n",
            "      APPSTRUCT_ENV: \"production\"\n",
            "      DATABASE_URL: \"${{DATABASE_URL}}\"\n",
            "    expose:\n",
            "      - \"3000\"\n",
            "    healthcheck:\n",
            "      test: [\"CMD\", \"curl\", \"-fsS\", \"http://127.0.0.1:3000/health/ready\"]\n",
            "      interval: 15s\n",
            "      timeout: 5s\n",
            "      retries: 5\n",
            "      start_period: 10s\n",
            "    restart: unless-stopped\n",
            "    labels:\n",
            "      appstruct.app: {:?}\n\n",
            "  caddy:\n",
            "    image: caddy:2-alpine\n",
            "    depends_on:\n",
            "      app:\n",
            "        condition: service_healthy\n",
            "    ports:\n",
            "      - \"80:80\"\n",
            "      - \"443:443\"\n",
            "    command: [\"caddy\", \"reverse-proxy\", \"--from\", \"${{APP_DOMAIN:?APP_DOMAIN is required}}\", \"--to\", \"app:3000\"]\n",
            "    volumes:\n",
            "      - caddy_data:/data\n",
            "      - caddy_config:/config\n",
            "    restart: unless-stopped\n\n",
            "volumes:\n",
            "  caddy_data:\n",
            "  caddy_config:\n"
        ),
        required_secrets.join(" "),
        app_name,
    )
}

#[cfg(test)]
mod tests;
