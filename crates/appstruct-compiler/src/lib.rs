//! `AppStruct` configuration loading, validation, and normalization.

mod access;
mod activity;
mod audit;
mod auth;
mod billing;
mod extension;
mod field;
mod field_options;
mod file;
mod jobs;
mod lint;
mod loading;
mod lower;
mod mail;
mod module;
mod preset;
mod realtime;
mod report;
mod server;
mod surface;
mod tenant;
mod validation;
mod webhooks;
mod workflow;
mod yaml;

pub use loading::{discover_project, project_include_paths};
pub use preset::{
    CURRENT_PROJECT_LAYOUT_VERSION, PresetInfo, ProjectLayout, preset_info, project_layout,
    project_lock,
};

/// Draft 2020-12 schema for root and domain App Spec YAML documents.
pub const APP_SPEC_SCHEMA: &str = include_str!("../schema/appstruct.schema.json");

#[derive(Clone, Debug)]
pub struct CompileReport {
    pub ir: AppIr,
    pub diagnostics: Vec<Diagnostic>,
    pub definitions: BTreeMap<String, SourceSpan>,
}

fn definitions(domain: &surface::SurfaceDomain) -> BTreeMap<String, SourceSpan> {
    let mut entries = BTreeMap::new();
    for entity in &domain.entities {
        let name = &entity.name.value;
        entries.insert(name.clone(), entity.name.span.clone());
        for field in &entity.fields {
            entries.insert(
                format!("{name}.fields.{}", field.name.value),
                field.name.span.clone(),
            );
        }
        if let Some(workflow) = &entity.workflow {
            for action in &workflow.transitions {
                entries.insert(
                    format!("{name}.workflow.transitions.{}", action.name.value),
                    action.name.span.clone(),
                );
            }
        }
    }
    for (kind, operations) in [("commands", &domain.commands), ("queries", &domain.queries)] {
        for operation in operations {
            entries.insert(
                format!("{kind}.{}", operation.name.value),
                operation.name.span.clone(),
            );
        }
    }
    for page in &domain.pages {
        entries.insert(format!("pages.{}", page.name.value), page.name.span.clone());
    }
    for value in &domain.value_objects {
        entries.insert(
            format!("value_objects.{}", value.name.value),
            value.name.span.clone(),
        );
    }
    entries
}

use appstruct_ir::{AppIr, Diagnostic, SourceSpan};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Compile a project root into normalized, deterministically ordered IR.
///
/// # Errors
///
/// Returns all diagnostics found during path resolution and semantic validation. YAML shape errors
/// are reported per source before semantic validation starts.
pub fn compile_project(project_root: &Path) -> Result<AppIr, Vec<Diagnostic>> {
    compile_project_report(project_root).map(|report| report.ir)
}

/// Compile a project and retain non-fatal diagnostics for CLI and CI policy.
///
/// # Errors
///
/// Returns all fatal diagnostics found during loading and semantic validation.
pub fn compile_project_report(project_root: &Path) -> Result<CompileReport, Vec<Diagnostic>> {
    compile_with_domain(project_root, None)
}

/// Compile a proposed domain and its include entirely in memory, without changing the project.
///
/// # Errors
///
/// Returns normal compiler diagnostics, or rejects a non-relative or ambiguous domain path.
pub fn compile_project_with_domain(
    project_root: &Path,
    relative: &Path,
    source: &str,
) -> Result<CompileReport, Vec<Diagnostic>> {
    if relative.as_os_str().is_empty()
        || relative
            .components()
            .any(|part| !matches!(part, std::path::Component::Normal(_)))
        || relative.to_str().is_none()
        || !matches!(
            relative.extension().and_then(|value| value.to_str()),
            Some("yaml" | "yml")
        )
    {
        return Err(vec![Diagnostic::error(
            "AS1010",
            "preview domain must have a project-relative YAML path",
            loading::synthetic_span("appstruct.yaml"),
        )]);
    }
    compile_with_domain(project_root, Some((relative, source)))
}

fn compile_with_domain(
    project_root: &Path,
    proposed: Option<(&Path, &str)>,
) -> Result<CompileReport, Vec<Diagnostic>> {
    let root = canonical_project_root(project_root)?;
    let root_node = loading::load_yaml(&root, &root.join("appstruct.yaml"))?;
    let mut surface_root = surface::decode_root(&root_node)?;
    if let Some((relative, _)) = proposed
        && !surface_root
            .includes
            .iter()
            .any(|include| Path::new(&include.value) == relative)
    {
        surface_root.includes.push(surface::Located {
            value: relative.to_string_lossy().into_owned(),
            span: loading::synthetic_span("appstruct.yaml"),
        });
    }
    let mut diagnostics = validation::validate_root(&surface_root);
    diagnostics.extend(preset::validate_lock(&root, &surface_root));
    let (local_modules, module_diagnostics) =
        module::load_local_modules(&root, &surface_root.module_manifests);
    if module_diagnostics.is_empty() {
        diagnostics.extend(preset::validate_local_module_lock(&root, &local_modules));
    }
    diagnostics.extend(module_diagnostics);
    let mut canonical_includes = BTreeMap::<PathBuf, SourceSpan>::new();
    let mut application = surface::SurfaceDomain::default();

    for include in &surface_root.includes {
        let override_source =
            proposed.filter(|(relative, _)| *relative == Path::new(&include.value));
        let resolved = override_source.map_or_else(
            || loading::resolve_include(&root, include),
            |(relative, _)| Ok(root.join(relative)),
        );
        let include_path = match resolved {
            Ok(path) => path,
            Err(error) => {
                diagnostics.push(error);
                continue;
            }
        };
        if let Some(first_span) =
            canonical_includes.insert(include_path.clone(), include.span.clone())
        {
            diagnostics.push(
                Diagnostic::error(
                    "AS1009",
                    format!("duplicate include `{}`", include.value),
                    include.span.clone(),
                )
                .with_secondary(first_span, "first included here"),
            );
            continue;
        }

        let domain_node = override_source.map_or_else(
            || loading::load_yaml(&root, &include_path),
            |(_, source)| yaml::parse(&include.value, source).map_err(|error| vec![error]),
        );
        match domain_node.and_then(|node| surface::decode_domain(&node)) {
            Ok(domain) => application.extend(domain),
            Err(mut errors) => diagnostics.append(&mut errors),
        }
    }

    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }
    let mut warnings = lint::warnings(&application);
    let definitions = definitions(&application);
    lower::build_ir(surface_root, application, local_modules, &mut warnings).map(|ir| {
        CompileReport {
            ir,
            diagnostics: warnings,
            definitions,
        }
    })
}

/// Return the selected preset's effective module configuration after project overrides.
///
/// # Errors
///
/// Returns root parsing, validation, or preset lock diagnostics.
pub fn expanded_preset(project_root: &Path) -> Result<Option<String>, Vec<Diagnostic>> {
    let root = canonical_project_root(project_root)?;
    let root_node = loading::load_yaml(&root, &root.join("appstruct.yaml"))?;
    let surface_root = surface::decode_root(&root_node)?;
    let mut diagnostics = validation::validate_root(&surface_root);
    diagnostics.extend(preset::validate_lock(&root, &surface_root));
    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }
    Ok(surface_root
        .preset
        .as_ref()
        .and(surface_root.expanded_modules.as_ref())
        .map(preset::render_expanded_modules))
}

/// Build the canonical lock candidate for an explicit project update.
///
/// Existing version and digest fields may be stale, but the lock must remain readable so its
/// template identity can be preserved. The returned source must still pass a complete staged
/// project compilation before it replaces the current lock.
///
/// # Errors
///
/// Returns root configuration, lock parsing, or unsupported preset diagnostics.
pub fn updated_project_lock(project_root: &Path) -> Result<String, Vec<Diagnostic>> {
    let root = canonical_project_root(project_root)?;
    let root_node = loading::load_yaml(&root, &root.join("appstruct.yaml"))?;
    let surface_root = surface::decode_root(&root_node)?;
    let diagnostics = validation::validate_root(&surface_root);
    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }
    let (local_modules, module_diagnostics) =
        module::load_local_modules(&root, &surface_root.module_manifests);
    if !module_diagnostics.is_empty() {
        return Err(module_diagnostics);
    }
    preset::updated_lock(&root, &surface_root, &local_modules).map_err(|error| vec![error])
}

fn canonical_project_root(project_root: &Path) -> Result<PathBuf, Vec<Diagnostic>> {
    fs::canonicalize(project_root).map_err(|error| {
        vec![Diagnostic::error(
            "AS1008",
            format!(
                "cannot access project root `{}`: {error}",
                project_root.display()
            ),
            loading::synthetic_span(&project_root.to_string_lossy()),
        )]
    })
}
