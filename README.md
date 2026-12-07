# cql

A command-line SQL formatter for T-SQL and dbt (Jinja) SQL.

By default, `cql` prints the formatted SQL to stdout and leaves your files untouched.

```sql
-- before
SELECT u.UserID, u.Username, o.OrderID FROM Users u INNER JOIN Orders o ON u.UserID = o.UserID WHERE o.OrderDate > '2024-01-01' AND u.Active = 1;

-- after
select
    u.UserID
    ,u.Username
    ,o.OrderID
from Users u
inner join Orders o
    on u.UserID = o.UserID
where
    o.OrderDate > '2024-01-01'
    and u.Active = 1;
```

## Install

Requires a [Rust toolchain](https://rustup.rs). From the repository root:

```sh
cargo install --path .
```

## Usage

```sh
cql query.sql               # print the formatted SQL
cql --write query.sql       # rewrite the file in place (-w for short)
cql -w models/              # rewrite every *.sql file under a directory
cql --check models/         # change nothing; exit 1 if anything needs formatting
cat query.sql | cql         # format stdin
```

- You can pass any number of files and directories.
- Directories are searched recursively. Hidden directories, `target`, `dbt_packages` and `node_modules` are skipped.
- When printing more than one file, each is preceded by a `-- <path>` line.

### Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Success (with `--check`: everything is already formatted) |
| 1 | `--check` found files that need formatting |
| 2 | Error, such as a missing file, an invalid option or a bad config file |

## Options

| Flag | Values | Default | Controls |
| --- | --- | --- | --- |
| `--case` | `lower`, `upper` | `lower` | Case of keywords and built-in functions |
| `--commas` | `leading`, `trailing` | `leading` | Comma placement in multi-line lists |
| `--joins` | `spaced`, `inline` | `spaced` | Whether `on` gets its own line |
| `--operators` | `spaced`, `inline` | `spaced` | Layout of `where`, `group by`, `having` and `order by` |
| `--tab-size` | number | `4` | Spaces per indent level |
| `--config` | file path | nearest config file | Which config file to use |

Run `cql --help` for the full reference.

### Spaced and inline

```sql
-- spaced (default)
from users u
join orders o
    on u.id = o.user_id
where
    u.active = 1
    and o.total > 100
order by
    u.name
    ,o.total

-- --joins inline --operators inline
from users u
join orders o on u.id = o.user_id
where u.active = 1
    and o.total > 100
order by u.name, o.total
```

## Config file

To avoid repeating flags, put a `cql.toml` or `.cql.toml` in your project. All keys are optional:

```toml
case = "lower"
commas = "leading"
joins = "spaced"
operators = "spaced"
tab-size = 4
```

`cql` uses the first config file it finds in the current directory or its parents. Command-line flags override it.

## Formatting rules

- Identifiers and string literals keep their original case.
- Comments are kept. Blank lines between clauses and statements are removed.
- A dangling comma at the end of a list (`select a, b, from t`) is removed.
- `select *` and `select t.*` stay on one line with `from`.
- `case` expressions are split over several lines, except inside parentheses such as `sum(case ... end)`.
- CTEs are always separated by `),`, whatever `--commas` is set to.

See [`examples/`](examples) for before and after pairs (`*_bad.sql` and `*_good.sql`).

## Jinja and dbt

Spacing just inside `{{ }}` and `{% %}` is normalized, and the expression itself is left alone. Block tags such as `{% if %}` and `{% for %}` go on their own lines with their contents indented:

```sql
select
    o.id
    ,o.amount
from {{ ref('orders') }} o
where
    o.amount > 0
    {% if is_incremental() %}
        and o.updated_at > '2024-01-01'
    {% endif %}
```

## Limitations

- The target dialect is T-SQL. Syntax specific to other databases may not be laid out well.
- Procedural code (`if`, `while`, `begin ... end`) gets only basic formatting, and block bodies are not indented.
- Jinja block tags in the middle of a name (`col_{% if x %}a{% else %}b{% endif %}`) are split onto separate lines, which breaks the name. Use an expression instead: `col_{{ 'a' if x else 'b' }}`.
- `cql` does not validate SQL. Review the diff the first time you run `--write` on a codebase.

## Development

```sh
cargo test
cargo clippy --all-targets -- -D warnings
```

The golden tests format each `examples/<name>/<name>_bad.sql` and compare the result with `<name>_good.sql`. To add a case, add a new pair.
