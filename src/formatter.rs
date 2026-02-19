use crate::cli::Args;
use crate::token::Token;

pub struct FormatterConfig {
    pub uppercase: bool,
    pub trailing_commas: bool,
    pub inline_joins: bool,
    pub tab_size: usize,
    pub inline_operators: bool,
}

impl From<&Args> for FormatterConfig {
    fn from(args: &Args) -> Self {
        FormatterConfig {
            uppercase: args.uppercase,
            trailing_commas: args.trailing_commas,
            inline_joins: args.inline_joins,
            tab_size: args.tab_size,
            inline_operators: args.inline_opperators,
        }
    }
}

pub struct Formatter {
    config: FormatterConfig,
    indent_level: usize,
    output: String,
    in_select_list: bool,
    in_case: usize,
}

impl Formatter {
    pub fn new(config: FormatterConfig) -> Self {
        Formatter {
            config,
            indent_level: 0,
            output: String::new(),
            in_select_list: false,
            in_case: 0,
        }
    }

    fn indent(&self) -> String {
        " ".repeat(self.indent_level * self.config.tab_size)
    }

    fn format_token(&self, token: &str) -> String {
        if self.config.uppercase {
            token.to_uppercase()
        } else {
            token.to_lowercase()
        }
    }

    pub fn format(&mut self, tokens: &[Token]) -> String {
        let mut i = 0;
        while i < tokens.len() {
            i = self.process_token(tokens, i);
        }
        self.output.trim_end().to_string() + "\n"
    }

    fn process_token(&mut self, tokens: &[Token], mut idx: usize) -> usize {
        let token = &tokens[idx];

        match token {
            Token::Keyword(kw) => {
                let upper = kw.to_uppercase();
                match upper.as_str() {
                    "SELECT" => {
                        self.output.push_str(&self.indent());
                        self.output.push_str(&self.format_token(kw));
                        self.in_select_list = true;
                        idx = self.process_select_list(tokens, idx + 1);
                        self.in_select_list = false;
                        return idx;
                    }
                    "FROM" | "WHERE" | "UNION" => {
                        self.output.push('\n');
                        self.output.push_str(&self.indent());
                        self.output.push_str(&self.format_token(kw));
                        self.output.push(' ');
                    }
                    "GROUP" | "ORDER" => {
                        self.output.push('\n');
                        self.output.push_str(&self.indent());
                        self.output.push_str(&self.format_token(kw));
                        if idx + 1 < tokens.len() {
                            if let Token::Keyword(next_kw) = &tokens[idx + 1] {
                                if next_kw.to_uppercase() == "BY" {
                                    self.output.push(' ');
                                    self.output.push_str(&self.format_token(next_kw));
                                    idx += 1;
                                }
                            }
                        }
                        if self.config.inline_operators {
                            self.output.push(' ');
                        } else {
                            idx = self.process_operator_list(tokens, idx + 1);
                            return idx;
                        }
                    }
                    "HAVING" => {
                        self.output.push('\n');
                        self.output.push_str(&self.indent());
                        self.output.push_str(&self.format_token(kw));
                        if self.config.inline_operators {
                            self.output.push(' ');
                        } else {
                            idx = self.process_operator_list(tokens, idx + 1);
                            return idx;
                        }
                    }
                    "INNER" | "LEFT" | "RIGHT" | "FULL" | "CROSS" => {
                        self.output.push('\n');
                        self.output.push_str(&self.indent());
                        self.output.push_str(&self.format_token(kw));
                        self.output.push(' ');
                        if idx + 1 < tokens.len() {
                            if let Token::Keyword(next_kw) = &tokens[idx + 1] {
                                if next_kw.to_uppercase() == "OUTER" || next_kw.to_uppercase() == "JOIN" {
                                    self.output.push_str(&self.format_token(next_kw));
                                    self.output.push(' ');
                                    idx += 1;
                                }
                            }
                        }
                    }
                    "JOIN" => {
                        if idx > 0 {
                            if let Token::Keyword(prev) = &tokens[idx - 1] {
                                let prev_upper = prev.to_uppercase();
                                if prev_upper != "INNER" && prev_upper != "LEFT" && prev_upper != "RIGHT" 
                                    && prev_upper != "FULL" && prev_upper != "OUTER" && prev_upper != "CROSS" {
                                    self.output.push('\n');
                                    self.output.push_str(&self.indent());
                                    self.output.push_str(&self.format_token(kw));
                                } else {
                                    self.output.push(' ');
                                    self.output.push_str(&self.format_token(kw));
                                }
                            } else {
                                self.output.push('\n');
                                self.output.push_str(&self.indent());
                                self.output.push_str(&self.format_token(kw));
                            }
                        } else {
                            self.output.push_str(&self.format_token(kw));
                        }
                        
                        idx += 1;
                        while idx < tokens.len() {
                            if let Token::Keyword(k) = &tokens[idx] {
                                if k.to_uppercase() == "ON" {
                                    if self.config.inline_joins {
                                        self.output.push(' ');
                                    } else {
                                        self.output.push('\n');
                                        self.indent_level += 1;
                                        self.output.push_str(&self.indent());
                                        self.indent_level -= 1;
                                    }
                                    self.output.push_str(&self.format_token(k));
                                    self.output.push(' ');
                                    idx += 1;
                                    break;
                                }
                            }
                            self.output.push(' ');
                            idx = self.format_simple_token(tokens, idx);
                        }
                        return idx;
                    }
                    "CASE" => {
                        self.output.push_str(&self.indent());
                        self.output.push_str(&self.format_token(kw));
                        self.in_case += 1;
                        self.indent_level += 1;
                    }
                    "WHEN" => {
                        self.output.push('\n');
                        self.output.push_str(&self.indent());
                        self.output.push_str(&self.format_token(kw));
                        self.output.push(' ');
                    }
                    "THEN" => {
                        self.output.push(' ');
                        self.output.push_str(&self.format_token(kw));
                        self.output.push(' ');
                    }
                    "ELSE" => {
                        self.output.push('\n');
                        self.output.push_str(&self.indent());
                        self.output.push_str(&self.format_token(kw));
                        self.output.push(' ');
                    }
                    "END" => {
                        if self.in_case > 0 {
                            self.in_case -= 1;
                            self.indent_level -= 1;
                            self.output.push('\n');
                            self.output.push_str(&self.indent());
                        } else {
                            self.output.push(' ');
                        }
                        self.output.push_str(&self.format_token(kw));
                    }
                    "WITH" => {
                        self.output.push_str(&self.indent());
                        self.output.push_str(&self.format_token(kw));
                        self.output.push(' ');
                    }
                    "AND" | "OR" => {
                        self.output.push('\n');
                        self.indent_level += 1;
                        self.output.push_str(&self.indent());
                        self.indent_level -= 1;
                        self.output.push_str(&self.format_token(kw));
                        self.output.push(' ');
                    }
                    _ => {
                        self.output.push_str(&self.format_token(kw));
                        self.output.push(' ');
                    }
                }
            }
            Token::Function(func) => {
                self.output.push_str(&self.format_token(func));
            }
            Token::Comma => {
                if self.config.trailing_commas {
                    self.output.push(',');
                    if self.in_select_list {
                        self.output.push('\n');
                        self.indent_level += 1;
                        self.output.push_str(&self.indent());
                        self.indent_level -= 1;
                    } else {
                        self.output.push(' ');
                    }
                }
            }
            Token::Semicolon => {
                self.output.push(';');
            }
            Token::OpenParen => {
                self.output.push('(');
                if idx + 1 < tokens.len() {
                    if let Token::Keyword(kw) = &tokens[idx + 1] {
                        if kw.to_uppercase() == "SELECT" {
                            self.output.push('\n');
                            self.indent_level += 1;
                        }
                    }
                }
            }
            Token::CloseParen => {
                if idx > 0 {
                    if let Token::Newline = &tokens[idx - 1] {
                        self.indent_level -= 1;
                        self.output.push_str(&self.indent());
                    }
                }
                self.output.push(')');
                // Add newline after closing paren if followed by SELECT (e.g., after CTE)
                if idx + 1 < tokens.len() {
                    if let Token::Keyword(kw) = &tokens[idx + 1] {
                        if kw.to_uppercase() == "SELECT" {
                            self.output.push('\n');
                        }
                    }
                }
            }
            Token::Operator(op) => {
                self.output.push(' ');
                self.output.push_str(op);
                self.output.push(' ');
            }
            Token::Identifier(id) => {
                self.output.push_str(id);
                // Add space after identifier unless followed by dot, paren, comma, or semicolon
                if idx + 1 < tokens.len() {
                    match &tokens[idx + 1] {
                        Token::Dot | Token::OpenParen | Token::CloseParen | Token::Comma | Token::Semicolon => {}
                        _ => self.output.push(' '),
                    }
                }
            }
            Token::Dot => {
                self.output.push('.');
            }
            Token::Number(num) => {
                self.output.push_str(num);
            }
            Token::String(s) => {
                self.output.push_str(s);
            }
            Token::Newline => {
                if idx > 0 && idx + 1 < tokens.len() {
                    if let Token::CloseParen = tokens[idx + 1] {
                        self.output.push('\n');
                    }
                }
            }
            Token::Whitespace => {}
        }

        idx + 1
    }

    fn process_select_list(&mut self, tokens: &[Token], start_idx: usize) -> usize {
        let mut idx = start_idx;
        let mut is_first = true;
        
        self.output.push('\n');
        self.indent_level += 1;

        while idx < tokens.len() {
            if let Token::Keyword(kw) = &tokens[idx] {
                let upper = kw.to_uppercase();
                if matches!(upper.as_str(), "FROM" | "INTO" | "WHERE" | "GROUP" | "ORDER" | "UNION") {
                    self.indent_level -= 1;
                    return idx;
                }
            }

            if let Token::Comma = &tokens[idx] {
                if self.config.trailing_commas {
                    self.output.push(',');
                    self.output.push('\n');
                    self.output.push_str(&self.indent());
                } else {
                    self.output.push('\n');
                    self.output.push_str(&self.indent());
                    self.output.push(',');
                }
                is_first = false;
                idx += 1;
                continue;
            }

            if is_first {
                if !self.config.trailing_commas {
                    self.output.push_str(&self.indent());
                } else {
                    self.output.push_str(&self.indent());
                }
                is_first = false;
            }

            idx = self.format_simple_token(tokens, idx);
        }

        self.indent_level -= 1;
        idx
    }

    fn process_operator_list(&mut self, tokens: &[Token], start_idx: usize) -> usize {
        let mut idx = start_idx;
        let mut is_first = true;

        self.output.push('\n');
        self.indent_level += 1;

        while idx < tokens.len() {
            if let Token::Keyword(kw) = &tokens[idx] {
                let upper = kw.to_uppercase();
                if matches!(upper.as_str(), "FROM" | "WHERE" | "GROUP" | "ORDER" | "HAVING" | "UNION" | "SELECT" |
                    "INNER" | "LEFT" | "RIGHT" | "FULL" | "CROSS" | "JOIN") {
                    self.indent_level -= 1;
                    return idx;
                }
            }

            if let Token::Semicolon = &tokens[idx] {
                self.indent_level -= 1;
                return idx;
            }

            if let Token::Comma = &tokens[idx] {
                if self.config.trailing_commas {
                    self.output.push(',');
                    self.output.push('\n');
                    self.output.push_str(&self.indent());
                } else {
                    self.output.push('\n');
                    self.output.push_str(&self.indent());
                    self.output.push(',');
                }
                is_first = false;
                idx += 1;
                continue;
            }

            if is_first {
                self.output.push_str(&self.indent());
                is_first = false;
            }

            idx = self.format_simple_token(tokens, idx);
        }

        self.indent_level -= 1;
        idx
    }

    fn format_simple_token(&mut self, tokens: &[Token], idx: usize) -> usize {
        match &tokens[idx] {
            Token::Keyword(kw) => {
                let upper = kw.to_uppercase();
                if upper == "CASE" {
                    self.output.push_str(&self.format_token(kw));
                    self.in_case += 1;
                    self.indent_level += 1;
                } else if upper == "END" {
                    if self.in_case > 0 {
                        self.in_case -= 1;
                        self.indent_level -= 1;
                        self.output.push('\n');
                        self.output.push_str(&self.indent());
                    } else {
                        self.output.push(' ');
                    }
                    self.output.push_str(&self.format_token(kw));
                } else if upper == "WHEN" {
                    self.output.push('\n');
                    self.output.push_str(&self.indent());
                    self.output.push_str(&self.format_token(kw));
                    self.output.push(' ');
                } else if upper == "THEN" || upper == "ELSE" {
                    if upper == "ELSE" {
                        self.output.push('\n');
                        self.output.push_str(&self.indent());
                    } else {
                        self.output.push(' ');
                    }
                    self.output.push_str(&self.format_token(kw));
                    self.output.push(' ');
                } else if upper == "AS" {
                    self.output.push(' ');
                    self.output.push_str(&self.format_token(kw));
                    self.output.push(' ');
                } else {
                    self.output.push_str(&self.format_token(kw));
                    self.output.push(' ');
                }
            }
            Token::Function(func) => {
                self.output.push_str(&self.format_token(func));
            }
            Token::OpenParen => {
                self.output.push('(');
                if idx + 1 < tokens.len() {
                    if let Token::Keyword(kw) = &tokens[idx + 1] {
                        if kw.to_uppercase() == "SELECT" {
                            self.output.push('\n');
                            self.indent_level += 1;
                        }
                    }
                }
            }
            Token::CloseParen => {
                // Put closing paren on its own line if followed by SELECT (e.g., after CTE)
                if idx + 1 < tokens.len() {
                    if let Token::Keyword(kw) = &tokens[idx + 1] {
                        if kw.to_uppercase() == "SELECT" {
                            self.output.push('\n');
                            self.output.push_str(&" ".repeat(self.config.tab_size));
                            self.output.push(')');
                            self.output.push('\n');
                            return idx + 1;
                        }
                    }
                }
                self.output.push(')');
            }
            Token::Operator(op) => {
                self.output.push(' ');
                self.output.push_str(op);
                self.output.push(' ');
            }
            Token::Identifier(id) => {
                self.output.push_str(id);
                // Add space after identifier unless followed by dot, paren, comma, or semicolon
                if idx + 1 < tokens.len() {
                    match &tokens[idx + 1] {
                        Token::Dot | Token::OpenParen | Token::CloseParen | Token::Comma | Token::Semicolon => {}
                        _ => self.output.push(' '),
                    }
                }
            }
            Token::Dot => {
                self.output.push('.');
            }
            Token::Number(num) => {
                self.output.push_str(num);
            }
            Token::String(s) => {
                self.output.push_str(s);
            }
            _ => {}
        }

        idx + 1
    }
}
