use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

const BAD: &str = "SELECT a,b FROM t\n";
const GOOD: &str = "select\n    a\n    ,b\nfrom t\n";

fn tempdir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cql-test-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn cql(dir: &PathBuf, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cql"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn default_prints_and_leaves_file_untouched() {
    let dir = tempdir("default");
    fs::write(dir.join("q.sql"), BAD).unwrap();
    let out = cql(&dir, &["q.sql"]);
    assert!(out.status.success());
    assert_eq!(String::from_utf8(out.stdout).unwrap(), GOOD);
    assert_eq!(fs::read_to_string(dir.join("q.sql")).unwrap(), BAD);
}

#[test]
fn write_rewrites_in_place() {
    let dir = tempdir("write");
    fs::write(dir.join("q.sql"), BAD).unwrap();
    let out = cql(&dir, &["--write", "q.sql"]);
    assert!(out.status.success());
    assert!(out.stdout.is_empty());
    assert_eq!(fs::read_to_string(dir.join("q.sql")).unwrap(), GOOD);
}

#[test]
fn check_reports_without_writing() {
    let dir = tempdir("check");
    fs::write(dir.join("bad.sql"), BAD).unwrap();
    fs::write(dir.join("good.sql"), GOOD).unwrap();
    let out = cql(&dir, &["--check", "bad.sql"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(fs::read_to_string(dir.join("bad.sql")).unwrap(), BAD);
    assert_eq!(cql(&dir, &["--check", "good.sql"]).status.code(), Some(0));
}

#[test]
fn directories_are_walked_for_sql_files() {
    let dir = tempdir("walk");
    fs::create_dir_all(dir.join("models/sub")).unwrap();
    fs::create_dir_all(dir.join("models/target")).unwrap();
    fs::write(dir.join("models/a.sql"), BAD).unwrap();
    fs::write(dir.join("models/sub/b.SQL"), BAD).unwrap();
    fs::write(dir.join("models/notes.txt"), BAD).unwrap();
    fs::write(dir.join("models/target/c.sql"), BAD).unwrap();
    let out = cql(&dir, &["-w", "models"]);
    assert!(out.status.success());
    assert_eq!(fs::read_to_string(dir.join("models/a.sql")).unwrap(), GOOD);
    assert_eq!(
        fs::read_to_string(dir.join("models/sub/b.SQL")).unwrap(),
        GOOD
    );
    assert_eq!(
        fs::read_to_string(dir.join("models/notes.txt")).unwrap(),
        BAD
    );
    assert_eq!(
        fs::read_to_string(dir.join("models/target/c.sql")).unwrap(),
        BAD
    );
}

#[test]
fn config_file_and_flag_precedence() {
    let dir = tempdir("config");
    fs::write(
        dir.join("cql.toml"),
        "case = \"upper\"\ncommas = \"trailing\"\ntab-size = 2\n",
    )
    .unwrap();
    fs::write(dir.join("q.sql"), BAD).unwrap();
    let out = cql(&dir, &["q.sql"]);
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "SELECT\n  a,\n  b\nFROM t\n"
    );
    let out = cql(&dir, &["--case", "lower", "q.sql"]);
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "select\n  a,\n  b\nfrom t\n"
    );
}

#[test]
fn invalid_config_is_an_error() {
    let dir = tempdir("badconfig");
    fs::write(dir.join(".cql.toml"), "kase = \"upper\"\n").unwrap();
    fs::write(dir.join("q.sql"), BAD).unwrap();
    assert_eq!(cql(&dir, &["q.sql"]).status.code(), Some(2));
}

#[test]
fn stdin_to_stdout() {
    let dir = tempdir("stdin");
    let mut child = Command::new(env!("CARGO_BIN_EXE_cql"))
        .current_dir(&dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(BAD.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8(out.stdout).unwrap(), GOOD);
}

#[test]
fn write_and_check_conflict() {
    let dir = tempdir("conflict");
    assert!(!cql(&dir, &["--write", "--check", "x.sql"]).status.success());
}
