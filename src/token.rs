#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Reserved word (possibly a folded multi-word keyword such as `group by`).
    Keyword,
    /// Known built-in function, directly followed by `(`.
    Function,
    /// Unknown identifier directly followed by `(` (user function, `now()`, ...).
    Call,
    Ident,
    Number,
    Str,
    Op,
    Star,
    Comma,
    Semi,
    Dot,
    LParen,
    RParen,
    LineComment,
    BlockComment,
    /// `{{ ... }}`
    JinjaExpr,
    /// `{% ... %}`
    JinjaStmt,
    /// `{# ... #}`
    JinjaComment,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: Kind,
    pub text: String,
    /// Whitespace (of any kind) separated this token from the previous one.
    pub ws_before: bool,
    /// A newline separated this token from the previous one.
    pub nl_before: bool,
}

impl Token {
    pub fn upper(&self) -> String {
        self.text.to_uppercase()
    }

    pub fn is_kw(&self, word: &str) -> bool {
        self.kind == Kind::Keyword && self.text.eq_ignore_ascii_case(word)
    }

    pub fn is_comment(&self) -> bool {
        matches!(
            self.kind,
            Kind::LineComment | Kind::BlockComment | Kind::JinjaComment
        )
    }
}

pub fn is_keyword(word: &str) -> bool {
    matches!(
        word,
        "SELECT"
            | "FROM"
            | "WHERE"
            | "JOIN"
            | "INNER"
            | "LEFT"
            | "RIGHT"
            | "FULL"
            | "OUTER"
            | "CROSS"
            | "APPLY"
            | "ON"
            | "AND"
            | "OR"
            | "NOT"
            | "IN"
            | "EXISTS"
            | "BETWEEN"
            | "LIKE"
            | "IS"
            | "NULL"
            | "AS"
            | "ORDER"
            | "BY"
            | "GROUP"
            | "HAVING"
            | "UNION"
            | "ALL"
            | "EXCEPT"
            | "INTERSECT"
            | "DISTINCT"
            | "TOP"
            | "INTO"
            | "VALUES"
            | "INSERT"
            | "UPDATE"
            | "DELETE"
            | "SET"
            | "CASE"
            | "WHEN"
            | "THEN"
            | "ELSE"
            | "END"
            | "WITH"
            | "DECLARE"
            | "BEGIN"
            | "COMMIT"
            | "ROLLBACK"
            | "TRANSACTION"
            | "TRAN"
            | "CREATE"
            | "ALTER"
            | "DROP"
            | "TRUNCATE"
            | "TABLE"
            | "VIEW"
            | "INDEX"
            | "PROCEDURE"
            | "PROC"
            | "FUNCTION"
            | "TRIGGER"
            | "DATABASE"
            | "SCHEMA"
            | "PRIMARY"
            | "KEY"
            | "FOREIGN"
            | "REFERENCES"
            | "CONSTRAINT"
            | "CHECK"
            | "DEFAULT"
            | "UNIQUE"
            | "IDENTITY"
            | "ASC"
            | "DESC"
            | "OVER"
            | "PARTITION"
            | "OFFSET"
            | "FETCH"
            | "NEXT"
            | "ROWS"
            | "ONLY"
            | "PERCENT"
            | "TIES"
            | "FOR"
            | "EXECUTE"
            | "EXEC"
            | "RETURN"
            | "RETURNS"
            | "IF"
            | "WHILE"
            | "BREAK"
            | "CONTINUE"
            | "GOTO"
            | "WAITFOR"
            | "TRY"
            | "CATCH"
            | "THROW"
            | "RAISERROR"
            | "PRINT"
            | "GO"
            | "MERGE"
            | "USING"
            | "MATCHED"
            | "OUTPUT"
            | "PIVOT"
            | "UNPIVOT"
            | "PRECEDING"
            | "FOLLOWING"
            | "UNBOUNDED"
            | "CURRENT"
            | "ROW"
            | "RANGE"
            | "COLLATE"
            | "ESCAPE"
            | "ANY"
            | "SOME"
            | "OFF"
            | "NOCOUNT"
            | "XACT_ABORT"
            | "ANSI_NULLS"
            | "QUOTED_IDENTIFIER"
            | "NOLOCK"
            | "READUNCOMMITTED"
            | "ROWLOCK"
            | "UPDLOCK"
            | "HOLDLOCK"
            | "TABLOCK"
            | "TABLOCKX"
            | "READPAST"
    )
}

pub fn is_function(word: &str) -> bool {
    matches!(
        word,
        "COUNT"
            | "COUNT_BIG"
            | "SUM"
            | "AVG"
            | "MIN"
            | "MAX"
            | "CAST"
            | "TRY_CAST"
            | "CONVERT"
            | "TRY_CONVERT"
            | "COALESCE"
            | "ISNULL"
            | "NULLIF"
            | "LEN"
            | "DATALENGTH"
            | "SUBSTRING"
            | "REPLACE"
            | "UPPER"
            | "LOWER"
            | "TRIM"
            | "LTRIM"
            | "RTRIM"
            | "CHARINDEX"
            | "PATINDEX"
            | "LEFT"
            | "RIGHT"
            | "CONCAT"
            | "CONCAT_WS"
            | "FORMAT"
            | "GETDATE"
            | "GETUTCDATE"
            | "SYSDATETIME"
            | "SYSUTCDATETIME"
            | "CURRENT_TIMESTAMP"
            | "NOW"
            | "DATEADD"
            | "DATEDIFF"
            | "DATEPART"
            | "DATENAME"
            | "DATEFROMPARTS"
            | "EOMONTH"
            | "YEAR"
            | "MONTH"
            | "DAY"
            | "ABS"
            | "ROUND"
            | "CEILING"
            | "FLOOR"
            | "POWER"
            | "SQRT"
            | "EXP"
            | "LOG"
            | "SIGN"
            | "ROW_NUMBER"
            | "RANK"
            | "DENSE_RANK"
            | "NTILE"
            | "LAG"
            | "LEAD"
            | "FIRST_VALUE"
            | "LAST_VALUE"
            | "STRING_AGG"
            | "STRING_SPLIT"
            | "IIF"
            | "CHOOSE"
            | "NEWID"
            | "STUFF"
            | "REVERSE"
            | "REPLICATE"
            | "SPACE"
            | "STR"
            | "ISNUMERIC"
            | "ISDATE"
            | "OBJECT_ID"
            | "SCOPE_IDENTITY"
            | "STDEV"
            | "VAR"
            | "GROUPING"
            | "CHECKSUM"
            | "HASHBYTES"
            | "JSON_VALUE"
            | "JSON_QUERY"
            | "OPENJSON"
    )
}

/// Multi-word keywords folded into a single token, longest first.
pub const PHRASES: &[&[&str]] = &[
    &["LEFT", "OUTER", "JOIN"],
    &["RIGHT", "OUTER", "JOIN"],
    &["FULL", "OUTER", "JOIN"],
    &["INNER", "JOIN"],
    &["LEFT", "JOIN"],
    &["RIGHT", "JOIN"],
    &["FULL", "JOIN"],
    &["CROSS", "JOIN"],
    &["CROSS", "APPLY"],
    &["OUTER", "APPLY"],
    &["GROUP", "BY"],
    &["ORDER", "BY"],
    &["PARTITION", "BY"],
    &["UNION", "ALL"],
    &["INSERT", "INTO"],
    &["DELETE", "FROM"],
    &["BEGIN", "TRANSACTION"],
    &["BEGIN", "TRAN"],
    &["COMMIT", "TRANSACTION"],
    &["COMMIT", "TRAN"],
    &["ROLLBACK", "TRANSACTION"],
    &["ROLLBACK", "TRAN"],
    &["BEGIN", "TRY"],
    &["END", "TRY"],
    &["BEGIN", "CATCH"],
    &["END", "CATCH"],
];

/// Join-like clause keywords (after folding).
pub fn is_join(upper: &str) -> bool {
    matches!(
        upper,
        "JOIN"
            | "INNER JOIN"
            | "LEFT JOIN"
            | "RIGHT JOIN"
            | "FULL JOIN"
            | "CROSS JOIN"
            | "LEFT OUTER JOIN"
            | "RIGHT OUTER JOIN"
            | "FULL OUTER JOIN"
            | "CROSS APPLY"
            | "OUTER APPLY"
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JinjaRole {
    Open,
    Mid,
    Close,
    Standalone,
}

/// Classify a `{% ... %}` tag by its first word.
pub fn jinja_role(text: &str) -> JinjaRole {
    let inner = text
        .trim_start_matches("{%")
        .trim_end_matches("%}")
        .trim_matches(|c: char| c == '-' || c == '+' || c.is_whitespace());
    let word: String = inner
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect::<String>()
        .to_lowercase();
    match word.as_str() {
        "if" | "for" | "macro" | "call" | "filter" | "block" | "raw" | "test"
        | "materialization" | "snapshot" => JinjaRole::Open,
        "set" if !inner.contains('=') => JinjaRole::Open,
        "elif" | "else" => JinjaRole::Mid,
        w if w.starts_with("end") => JinjaRole::Close,
        _ => JinjaRole::Standalone,
    }
}
