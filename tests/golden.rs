//! Every examples/<name>/<name>_bad.sql must format to <name>_good.sql under the
//! default options, and formatting a good file must be a no-op.

use cql::{format, FormatConfig};
use std::fs;
use std::path::Path;

#[test]
fn examples_match_golden_files() {
    let cfg = FormatConfig::default();
    let mut checked = 0;
    let mut failures = Vec::new();
    let mut dirs: Vec<_> = fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("examples"))
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    for dir in dirs {
        let name = dir.file_name().unwrap().to_str().unwrap().to_string();
        let bad = dir.join(format!("{name}_bad.sql"));
        let good = dir.join(format!("{name}_good.sql"));
        let (Ok(bad_src), Ok(good_src)) = (fs::read_to_string(&bad), fs::read_to_string(&good))
        else {
            continue;
        };
        checked += 1;
        let out = format(&bad_src, &cfg);
        if out != good_src {
            failures.push(format!(
                "{name}: bad -> good mismatch\n--- got ---\n{out}--- want ---\n{good_src}"
            ));
        }
        let again = format(&good_src, &cfg);
        if again != good_src {
            failures.push(format!(
                "{name}: good file not idempotent\n--- got ---\n{again}"
            ));
        }
    }
    assert!(checked >= 15, "expected example pairs, found {checked}");
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}
