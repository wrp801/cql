use clap::ValueEnum;
use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Case {
    #[default]
    Lower,
    Upper,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Commas {
    #[default]
    Leading,
    Trailing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Layout {
    #[default]
    Spaced,
    Inline,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatConfig {
    pub case: Case,
    pub commas: Commas,
    pub joins: Layout,
    pub operators: Layout,
    pub tab_size: usize,
}

impl Default for FormatConfig {
    fn default() -> Self {
        FormatConfig {
            case: Case::Lower,
            commas: Commas::Leading,
            joins: Layout::Spaced,
            operators: Layout::Spaced,
            tab_size: 4,
        }
    }
}

/// Partial settings from a config file or the command line; `None` means "not set".
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct PartialConfig {
    pub case: Option<Case>,
    pub commas: Option<Commas>,
    pub joins: Option<Layout>,
    pub operators: Option<Layout>,
    #[serde(alias = "tab_size")]
    pub tab_size: Option<usize>,
}

impl FormatConfig {
    pub fn apply(&mut self, p: &PartialConfig) {
        if let Some(v) = p.case {
            self.case = v;
        }
        if let Some(v) = p.commas {
            self.commas = v;
        }
        if let Some(v) = p.joins {
            self.joins = v;
        }
        if let Some(v) = p.operators {
            self.operators = v;
        }
        if let Some(v) = p.tab_size {
            self.tab_size = v;
        }
    }
}

pub const CONFIG_NAMES: &[&str] = &["cql.toml", ".cql.toml"];

/// Search `start` and its ancestors for a config file.
pub fn find_config(start: &Path) -> Option<PathBuf> {
    start.ancestors().find_map(|dir| {
        CONFIG_NAMES
            .iter()
            .map(|name| dir.join(name))
            .find(|p| p.is_file())
    })
}

pub fn load_config(path: &Path) -> Result<PartialConfig, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    toml::from_str(&text).map_err(|e| format!("invalid config {}: {e}", path.display()))
}
