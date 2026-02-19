#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Keyword(String),
    Function(String),
    Identifier(String),
    Operator(String),
    Comma,
    Semicolon,
    OpenParen,
    CloseParen,
    Dot,
    Number(String),
    String(String),
    Whitespace,
    Newline,
}

pub fn is_keyword(word: &str) -> bool {
    matches!(
        word,
        "SELECT" | "FROM" | "WHERE" | "JOIN" | "INNER" | "LEFT" | "RIGHT" | "FULL" | "OUTER"
        | "CROSS" | "ON" | "AND" | "OR" | "NOT" | "IN" | "EXISTS" | "BETWEEN" | "LIKE"
        | "IS" | "NULL" | "AS" | "ORDER" | "BY" | "GROUP" | "HAVING" | "UNION" | "ALL"
        | "DISTINCT" | "TOP" | "INTO" | "VALUES" | "INSERT" | "UPDATE" | "DELETE" | "SET"
        | "CASE" | "WHEN" | "THEN" | "ELSE" | "END" | "WITH" | "CTE" | "DECLARE"
        | "BEGIN" | "COMMIT" | "ROLLBACK" | "TRANSACTION" | "CREATE" | "ALTER" | "DROP"
        | "TABLE" | "VIEW" | "INDEX" | "PROCEDURE" | "FUNCTION" | "TRIGGER" | "DATABASE"
        | "SCHEMA" | "PRIMARY" | "KEY" | "FOREIGN" | "REFERENCES" | "CONSTRAINT" | "CHECK"
        | "DEFAULT" | "UNIQUE" | "IDENTITY" | "ASC" | "DESC" | "OVER" | "PARTITION"
        | "ROW_NUMBER" | "RANK" | "DENSE_RANK" | "OFFSET" | "FETCH" | "NEXT" | "ROWS"
        | "ONLY" | "PERCENT" | "TIES" | "FOR" | "EXECUTE" | "EXEC" | "RETURN" | "IF"
        | "WHILE" | "BREAK" | "CONTINUE" | "GOTO" | "WAITFOR" | "TRY" | "CATCH" | "THROW"
        | "RAISERROR" | "PRINT"
    )
}

pub fn is_function(word: &str) -> bool {
    matches!(
        word,
        "COUNT" | "SUM" | "AVG" | "MIN" | "MAX" | "CAST" | "CONVERT" | "COALESCE" | "ISNULL"
        | "NULLIF" | "LEN" | "SUBSTRING" | "REPLACE" | "UPPER" | "LOWER" | "TRIM" | "LTRIM"
        | "RTRIM" | "CHARINDEX" | "PATINDEX" | "LEFT" | "RIGHT" | "CONCAT" | "FORMAT"
        | "GETDATE" | "DATEADD" | "DATEDIFF" | "DATEPART" | "YEAR" | "MONTH" | "DAY"
        | "ABS" | "ROUND" | "CEILING" | "FLOOR" | "POWER" | "SQRT" | "EXP" | "LOG"
        | "ROW_NUMBER" | "RANK" | "DENSE_RANK" | "NTILE" | "LAG" | "LEAD" | "FIRST_VALUE"
        | "LAST_VALUE" | "STRING_AGG" | "IIF" | "CHOOSE" | "NEWID" | "STUFF" | "REVERSE"
    )
}

