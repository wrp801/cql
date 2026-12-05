use crate::config::{Case, Commas, Layout, PartialConfig};
use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "cql", version)]
#[command(about = "A SQL (T-SQL + dbt/Jinja) formatter")]
#[command(
    long_about = "Format SQL files. By default the formatted SQL is printed to stdout and \
input files are left untouched; pass --write to rewrite them in place.\n\n\
Defaults can be set in a cql.toml or .cql.toml (searched upward from the current \
directory), e.g.:\n\n  case = \"lower\"\n  commas = \"leading\"\n  joins = \"spaced\"\n  \
operators = \"spaced\"\n  tab-size = 4\n\nCommand-line flags override the config file."
)]
pub struct Args {
    /// Files or directories to format (directories are searched recursively for *.sql).
    /// Reads stdin when omitted or `-`.
    pub paths: Vec<PathBuf>,

    /// Rewrite files in place instead of printing to stdout
    #[arg(short, long, conflicts_with = "check")]
    pub write: bool,

    /// Don't write anything; exit with status 1 if any file would be reformatted
    #[arg(long)]
    pub check: bool,

    /// Path to a config file (default: nearest cql.toml / .cql.toml)
    #[arg(long, value_name = "FILE")]
    pub config: Option<PathBuf>,

    /// Case for keywords and functions [default: lower]
    #[arg(long, value_enum)]
    pub case: Option<Case>,

    /// Comma placement in lists [default: leading]
    #[arg(long, value_enum)]
    pub commas: Option<Commas>,

    /// Join layout: `on` on its own line (spaced) or on the join line (inline) [default: spaced]
    #[arg(long, value_enum)]
    pub joins: Option<Layout>,

    /// Layout for where / group by / order by / having [default: spaced]
    #[arg(long, value_enum)]
    pub operators: Option<Layout>,

    /// Spaces per indent level [default: 4]
    #[arg(long, value_name = "N")]
    pub tab_size: Option<usize>,
}

impl Args {
    pub fn overrides(&self) -> PartialConfig {
        PartialConfig {
            case: self.case,
            commas: self.commas,
            joins: self.joins,
            operators: self.operators,
            tab_size: self.tab_size,
        }
    }
}
