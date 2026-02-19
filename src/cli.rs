use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "cql")]
#[command(about = "A T-SQL formatter with configurable options", long_about = None)]
pub struct Args {
    /// Input SQL file (if not provided, reads from stdin)
    pub input: Option<String>,

    /// Output file (if not provided, writes to stdout)
    #[arg(short, long)]
    pub output: Option<String>,

    /// Use uppercase for keywords and functions
    #[arg(long, default_value_t = false)]
    pub uppercase: bool,

    /// Use trailing commas instead of leading
    #[arg(long, default_value_t = false)]
    pub trailing_commas: bool,

    /// Put joins on single line
    #[arg(long, default_value_t = false)]
    pub inline_joins: bool,

    /// Number of spaces per tab
    #[arg(long, default_value_t = 4)]
    pub tab_size: usize,

    /// Puts operators such as group by, order by, and having on a single line
    #[arg(long, default_value_t = false)]
    pub inline_opperators: bool,
}
