use cql::config::{Case, Commas, FormatConfig, Layout};
use cql::format;

const SQL: &str = "SELECT u.id, u.name, count(o.id) AS n FROM users u INNER JOIN orders o ON u.id = o.user_id AND o.ok = 1 \
WHERE u.active = 1 AND u.age > 18 GROUP BY u.id, u.name HAVING count(o.id) > 2 ORDER BY n DESC, u.name";

fn cfg(f: impl FnOnce(&mut FormatConfig)) -> FormatConfig {
    let mut c = FormatConfig::default();
    f(&mut c);
    c
}

#[test]
fn defaults() {
    let want = "\
select
    u.id
    ,u.name
    ,count(o.id) as n
from users u
inner join orders o
    on u.id = o.user_id
    and o.ok = 1
where
    u.active = 1
    and u.age > 18
group by
    u.id
    ,u.name
having
    count(o.id) > 2
order by
    n desc
    ,u.name
";
    assert_eq!(format(SQL, &FormatConfig::default()), want);
}

#[test]
fn upper_case_keywords_and_functions_only() {
    let out = format(
        "select Foo.Bar, max(x) from [My Table] where s = 'Hi'",
        &cfg(|c| c.case = Case::Upper),
    );
    assert_eq!(
        out,
        "SELECT\n    Foo.Bar\n    ,MAX(x)\nFROM [My Table]\nWHERE\n    s = 'Hi'\n"
    );
}

#[test]
fn trailing_commas() {
    let out = format(
        "select a, b, c from t group by a, b",
        &cfg(|c| c.commas = Commas::Trailing),
    );
    assert_eq!(
        out,
        "select\n    a,\n    b,\n    c\nfrom t\ngroup by\n    a,\n    b\n"
    );
}

#[test]
fn inline_joins() {
    let out = format(SQL, &cfg(|c| c.joins = Layout::Inline));
    assert!(
        out.contains("\ninner join orders o on u.id = o.user_id and o.ok = 1\n"),
        "{out}"
    );
}

#[test]
fn inline_operators() {
    let out = format(SQL, &cfg(|c| c.operators = Layout::Inline));
    assert!(
        out.contains("\nwhere u.active = 1\n    and u.age > 18\n"),
        "{out}"
    );
    assert!(out.contains("\ngroup by u.id, u.name\n"), "{out}");
    assert!(out.contains("\nhaving count(o.id) > 2\n"), "{out}");
    assert!(out.ends_with("\norder by n desc, u.name\n"), "{out}");
}

#[test]
fn tab_size() {
    let out = format("select a, b from t", &cfg(|c| c.tab_size = 2));
    assert_eq!(out, "select\n  a\n  ,b\nfrom t\n");
}

#[test]
fn cte_separator_always_trailing() {
    let sql = "with a as (select 1 x), b as (select 2 y) select * from a, b";
    let want = "with a as (\n    select\n        1 x\n),\nb as (\n    select\n        2 y\n)\nselect * from a, b\n";
    assert_eq!(format(sql, &FormatConfig::default()), want);
    assert_eq!(format(sql, &cfg(|c| c.commas = Commas::Trailing)), want);
}

#[test]
fn comments_preserved() {
    let out = format(
        "-- head\nselect a, -- note\n b /* x */ from t",
        &FormatConfig::default(),
    );
    assert_eq!(
        out,
        "-- head\nselect\n    a -- note\n    ,b /* x */\nfrom t\n"
    );
}

#[test]
fn jinja_normalized() {
    let out = format(
        "select * from {{ref('x')}} where d > '{{ var(\"d\") }}'",
        &FormatConfig::default(),
    );
    assert_eq!(
        out,
        "select * from {{ ref('x') }}\nwhere\n    d > '{{ var(\"d\") }}'\n"
    );
}

#[test]
fn empty_input() {
    assert_eq!(format("", &FormatConfig::default()), "");
    assert_eq!(format("  \n\n", &FormatConfig::default()), "");
}

/// Formatting must never change what the SQL means.
#[test]
fn tokens_are_not_split_or_merged() {
    for expr in [
        "'{{ var('Start Date') }}'",
        "'it''s {{ var(\"x\") }}'",
        "1e-5",
        "0x1E - 5",
        "$1.50",
        "- -1",
        "a - -1",
        "col_{{ 'a' if x else 'b' }}",
    ] {
        let out = format(&format!("select {expr} from t"), &FormatConfig::default());
        assert_eq!(out, format!("select\n    {expr}\nfrom t\n"));
    }
    let out = format("update t set a *= 2", &FormatConfig::default());
    assert_eq!(out, "update t\nset\n    a *= 2\n");
}
