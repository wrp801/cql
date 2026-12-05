use clap::Parser;
use cql::cli::Args;
use cql::config::{find_config, load_config, FormatConfig};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Directories never descended into when walking a directory argument.
const SKIP_DIRS: &[&str] = &["target", "dbt_packages", "node_modules"];

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(e) => {
            eprintln!("cql: {e}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<ExitCode, String> {
    let args = Args::parse();

    let mut cfg = FormatConfig::default();
    let config_path = match &args.config {
        Some(p) => Some(p.clone()),
        None => std::env::current_dir().ok().and_then(|d| find_config(&d)),
    };
    if let Some(path) = config_path {
        cfg.apply(&load_config(&path)?);
    }
    cfg.apply(&args.overrides());

    let stdin_only = args.paths.is_empty() || args.paths.iter().all(|p| p.as_os_str() == "-");
    if stdin_only {
        if args.write {
            return Err("--write needs file paths (cannot rewrite stdin)".into());
        }
        let mut input = String::new();
        io::stdin()
            .read_to_string(&mut input)
            .map_err(|e| format!("reading stdin: {e}"))?;
        let formatted = cql::format(&input, &cfg);
        if args.check {
            if formatted != input {
                eprintln!("would reformat: <stdin>");
                return Ok(ExitCode::from(1));
            }
            return Ok(ExitCode::SUCCESS);
        }
        print!("{formatted}");
        return Ok(ExitCode::SUCCESS);
    }

    let mut files = Vec::new();
    for p in &args.paths {
        if p.as_os_str() == "-" {
            return Err("cannot mix `-` (stdin) with file paths".into());
        }
        collect(p, &mut files)?;
    }

    let multiple = files.len() > 1;
    let mut changed = 0usize;
    let stdout = io::stdout();
    let mut out = stdout.lock();
    for (i, file) in files.iter().enumerate() {
        let input =
            fs::read_to_string(file).map_err(|e| format!("cannot read {}: {e}", file.display()))?;
        let formatted = cql::format(&input, &cfg);
        let differs = formatted != input;
        if args.check {
            if differs {
                changed += 1;
                eprintln!("would reformat: {}", file.display());
            }
        } else if args.write {
            if differs {
                fs::write(file, &formatted)
                    .map_err(|e| format!("cannot write {}: {e}", file.display()))?;
                changed += 1;
                eprintln!("formatted: {}", file.display());
            }
        } else {
            let res = (|| -> io::Result<()> {
                if multiple {
                    if i > 0 {
                        writeln!(out)?;
                    }
                    writeln!(out, "-- {}", file.display())?;
                }
                write!(out, "{formatted}")
            })();
            if let Err(e) = res {
                if e.kind() == io::ErrorKind::BrokenPipe {
                    return Ok(ExitCode::SUCCESS);
                }
                return Err(e.to_string());
            }
        }
    }

    if args.check && changed > 0 {
        eprintln!("{changed} file(s) would be reformatted");
        return Ok(ExitCode::from(1));
    }
    Ok(ExitCode::SUCCESS)
}

/// Expand a path argument: files are taken as-is, directories are walked for *.sql.
fn collect(path: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
    if path.is_file() {
        files.push(path.to_path_buf());
        return Ok(());
    }
    if !path.is_dir() {
        return Err(format!("no such file or directory: {}", path.display()));
    }
    let mut entries: Vec<PathBuf> = fs::read_dir(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    entries.sort();
    for entry in entries {
        let name = entry.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if entry.is_dir() {
            if !name.starts_with('.') && !SKIP_DIRS.contains(&name) {
                collect(&entry, files)?;
            }
        } else if entry
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("sql"))
        {
            files.push(entry);
        }
    }
    Ok(())
}
