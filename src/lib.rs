//! cql: a SQL formatter for T-SQL and dbt (Jinja) SQL.

pub mod cli;
pub mod config;
pub mod lexer;
pub mod parser;
pub mod printer;
pub mod token;

pub use config::FormatConfig;

/// Format SQL source text with the given configuration.
pub fn format(src: &str, cfg: &FormatConfig) -> String {
    let tokens = lexer::Lexer::new(src).tokenize();
    let tree = parser::build_tree(tokens);
    let mut printer = printer::Printer::new(cfg);
    printer.print_statements(&tree);
    printer.finish()
}
