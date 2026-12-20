use super::format::format_default;
use super::format::format_param_type;
use super::format::format_range;
use super::misc::finish_markdown;
use super::misc::md_cell;
use super::misc::yaml_double_quoted;
use super::types::PluginEntry;
use sotf_host::param_specs::{ParamSpec, UpdateMode};
use std::fmt::Write as FmtWrite;

pub(super) fn generate_params_table(params: &[ParamSpec]) -> String {
    if params.is_empty() {
        return "*No configurable parameters.*\n".to_string();
    }

    let mut md = String::new();

    let mut groups: Vec<(&str, Vec<&ParamSpec>)> = Vec::new();
    for p in params {
        if let Some(g) = groups.iter_mut().find(|(name, _)| *name == p.group) {
            g.1.push(p);
        } else {
            groups.push((p.group, vec![p]));
        }
    }

    for (group_name, group_params) in &groups {
        if !group_name.is_empty() {
            writeln!(md, "\n### {group_name}\n").unwrap();
        }

        writeln!(
            md,
            "| Parameter | Type | Range | Default | Unit | Description |"
        )
        .unwrap();
        writeln!(
            md,
            "|-----------|------|-------|---------|------|-------------|"
        )
        .unwrap();

        for p in group_params {
            let doc = if p.doc.is_empty() { "-" } else { p.doc };
            let unit = if p.unit.is_empty() { "-" } else { p.unit };
            writeln!(
                md,
                "| {} | {} | {} | {} | {} | {} |",
                md_cell(p.name),
                md_cell(&format_param_type(p)),
                md_cell(&format_range(p)),
                md_cell(&format_default(p)),
                md_cell(unit),
                md_cell(doc),
            )
            .unwrap();
        }
    }

    md
}

pub(super) fn generate_plugin_page(entry: &PluginEntry) -> String {
    let mut md = String::new();

    // Frontmatter
    writeln!(md, "---").unwrap();
    writeln!(md, "title: \"{}\"", yaml_double_quoted(entry.name)).unwrap();
    writeln!(
        md,
        "description: \"{}\"",
        yaml_double_quoted(entry.description)
    )
    .unwrap();
    writeln!(md, "---").unwrap();
    writeln!(md).unwrap();

    // Description
    let overview = match entry.slug {
        "crossfeed" => include_str!("../overviews/crossfeed.md").trim_end(),
        "hiss-reducer" => include_str!("../overviews/hiss-reducer.md").trim_end(),
        "speech-denoiser" => include_str!("../overviews/speech-denoiser.md").trim_end(),
        _ => entry.description,
    };
    writeln!(md, "{overview}").unwrap();
    writeln!(md).unwrap();

    // Parameters
    writeln!(md, "## Parameters").unwrap();
    writeln!(md).unwrap();

    let mut wrote_params = false;

    if let Some(global) = entry.global_params {
        writeln!(md, "### Global Parameters").unwrap();
        writeln!(md).unwrap();
        md.push_str(&generate_params_table(global));
        writeln!(md).unwrap();
        wrote_params = true;
    }

    if let Some(band) = entry.band_template {
        writeln!(md, "### Per-Band Parameters").unwrap();
        writeln!(md).unwrap();
        writeln!(md, "These parameters are repeated for each filter band.").unwrap();
        writeln!(md).unwrap();
        md.push_str(&generate_params_table(band));
        writeln!(md).unwrap();
        wrote_params = true;
    }

    if !entry.params.is_empty() {
        if entry.global_params.is_some() || entry.band_template.is_some() {
            writeln!(md, "### Single-Band Parameters").unwrap();
            writeln!(md).unwrap();
        }
        md.push_str(&generate_params_table(entry.params));
        writeln!(md).unwrap();
        wrote_params = true;
    }

    if !wrote_params {
        md.push_str(&generate_params_table(entry.params));
        writeln!(md).unwrap();
    }

    // Info box
    let structural_params: Vec<&ParamSpec> = entry
        .params
        .iter()
        .chain(entry.global_params.unwrap_or_default().iter())
        .chain(entry.band_template.unwrap_or_default().iter())
        .filter(|p| p.update_mode == UpdateMode::Structural)
        .collect();

    if !structural_params.is_empty() {
        writeln!(md, ":::note").unwrap();
        write!(md, "**Structural parameters** (").unwrap();
        for (i, p) in structural_params.iter().enumerate() {
            if i > 0 {
                write!(md, ", ").unwrap();
            }
            write!(md, "{}", p.name).unwrap();
        }
        writeln!(
            md,
            ") require rebuilding the plugin when changed. Other parameters update in real-time with zero dropout."
        )
        .unwrap();
        writeln!(md, ":::").unwrap();
    }

    finish_markdown(md)
}

pub(super) fn generate_plugin_index(entries: &[PluginEntry]) -> String {
    let mut md = String::new();

    writeln!(md, "---").unwrap();
    writeln!(md, "title: Plugin Reference").unwrap();
    writeln!(
        md,
        "description: Complete reference for all SotF audio plugins."
    )
    .unwrap();
    writeln!(md, "---").unwrap();
    writeln!(md).unwrap();
    writeln!(
        md,
        "SotF includes {} audio processing plugins. Click any plugin for its full parameter reference.",
        entries.len()
    )
    .unwrap();
    writeln!(md).unwrap();

    writeln!(md, "## All Plugins").unwrap();
    writeln!(md).unwrap();
    writeln!(md, "| Plugin | Description |").unwrap();
    writeln!(md, "|--------|-------------|").unwrap();

    for e in entries {
        writeln!(
            md,
            "| [{}](/audio-plugins/reference/{}/) | {} |",
            md_cell(e.name),
            e.slug,
            md_cell(e.description),
        )
        .unwrap();
    }

    writeln!(md).unwrap();

    finish_markdown(md)
}
