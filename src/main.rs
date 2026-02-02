mod cli;
mod formatter;
mod lexer;
mod token;

use cli::Args;
use clap::Parser;
use formatter::{Formatter, FormatterConfig};
use lexer::Lexer;
use std::fs;
use std::io::{self, Read};


fn main() -> io::Result<()> {
    let args:Args = Parser::parse();
    
    let input = if let Some(file) = &args.input {
        fs::read_to_string(file)?
    } else {
        let mut buffer = String::new();
        io::stdin().read_to_string(&mut buffer)?;
        buffer
    };

    let mut lexer = Lexer::new(&input);
    let tokens = lexer.tokenize();

    let config = FormatterConfig::from(&args);
    let mut formatter = Formatter::new(config);
    let formatted = formatter.format(&tokens);

    if let Some(output_file) = &args.output {
        fs::write(output_file, formatted)?;
    } else {
        print!("{}", formatted);
    }

    Ok(())
}
