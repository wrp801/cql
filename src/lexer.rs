use crate::token::{is_function, is_keyword, Kind, Token, PHRASES};

pub struct Lexer {
    input: Vec<char>,
    pos: usize,
    tokens: Vec<Token>,
    ws_before: bool,
    nl_before: bool,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        Lexer {
            input: input.chars().collect(),
            pos: 0,
            tokens: Vec::new(),
            ws_before: false,
            nl_before: false,
        }
    }

    fn current(&self) -> Option<char> {
        self.input.get(self.pos).copied()
    }

    fn peek(&self, offset: usize) -> Option<char> {
        self.input.get(self.pos + offset).copied()
    }

    fn starts_with(&self, s: &str) -> bool {
        s.chars().enumerate().all(|(i, c)| self.peek(i) == Some(c))
    }

    /// Next character after any spaces/tabs/newlines, starting at `from`.
    fn next_non_ws(&self, from: usize) -> Option<char> {
        self.input[from.min(self.input.len())..]
            .iter()
            .copied()
            .find(|c| !c.is_whitespace())
    }

    fn read_while<F: Fn(char) -> bool>(&mut self, pred: F) -> String {
        let mut s = String::new();
        while let Some(c) = self.current() {
            if !pred(c) {
                break;
            }
            s.push(c);
            self.pos += 1;
        }
        s
    }

    /// Read a quoted run ending in `close`, where a doubled `close` is an escape.
    fn read_quoted(&mut self, open_len: usize, close: char) -> String {
        let mut s: String = self.input[self.pos..self.pos + open_len].iter().collect();
        self.pos += open_len;
        while let Some(c) = self.current() {
            // Quotes inside an embedded Jinja tag don't end the string: '{{ var('x') }}'
            if c == '{' && matches!(self.peek(1), Some('{' | '%')) {
                if let Some(end) = self.jinja_close(self.pos) {
                    s.extend(&self.input[self.pos..end + 2]);
                    self.pos = end + 2;
                    continue;
                }
            }
            s.push(c);
            self.pos += 1;
            if c == close {
                if self.current() == Some(close) {
                    s.push(close);
                    self.pos += 1;
                } else {
                    break;
                }
            }
        }
        s
    }

    /// Position of the closing delimiter of the Jinja tag opening at `at`,
    /// ignoring delimiters inside quoted strings.
    fn jinja_close(&self, at: usize) -> Option<usize> {
        let open = *self.input.get(at + 1)?;
        let close = if open == '{' { '}' } else { open };
        let mut quote: Option<char> = None;
        let mut i = at + 2;
        while i < self.input.len() {
            let c = self.input[i];
            if let Some(q) = quote {
                if c == '\\' {
                    i += 1;
                } else if c == q {
                    quote = None;
                }
            } else if open != '#' && (c == '\'' || c == '"') {
                quote = Some(c);
            } else if c == close && self.input.get(i + 1) == Some(&'}') {
                return Some(i);
            }
            i += 1;
        }
        None
    }

    fn read_jinja(&mut self) -> Token {
        let open = self.peek(1).unwrap();
        let start = self.pos + 2;
        let end = self.jinja_close(self.pos).unwrap_or(self.input.len());
        let raw: String = self.input[start..end].iter().collect();
        self.pos = (end + 2).min(self.input.len());

        let kind = match open {
            '{' => Kind::JinjaExpr,
            '%' => Kind::JinjaStmt,
            _ => Kind::JinjaComment,
        };
        let text = if kind == Kind::JinjaComment {
            format!("{{#{}#}}", raw)
        } else {
            let mut inner = raw.as_str();
            let mut lctl = "";
            let mut rctl = "";
            if let Some(rest) = inner.strip_prefix('-') {
                lctl = "-";
                inner = rest;
            } else if let Some(rest) = inner.strip_prefix('+') {
                lctl = "+";
                inner = rest;
            }
            if let Some(rest) = inner.strip_suffix('-') {
                rctl = "-";
                inner = rest;
            } else if let Some(rest) = inner.strip_suffix('+') {
                rctl = "+";
                inner = rest;
            }
            let inner = inner.trim();
            let (o, c) = if kind == Kind::JinjaExpr {
                ("{{", "}}")
            } else {
                ("{%", "%}")
            };
            if inner.is_empty() {
                format!("{o}{lctl} {rctl}{c}")
            } else {
                format!("{o}{lctl} {inner} {rctl}{c}")
            }
        };
        self.tok(kind, text)
    }

    fn tok(&mut self, kind: Kind, text: String) -> Token {
        Token {
            kind,
            text,
            ws_before: self.ws_before,
            nl_before: self.nl_before,
        }
    }

    fn prev_kind(&self) -> Option<Kind> {
        self.tokens.last().map(|t| t.kind)
    }

    fn next_token(&mut self) -> Option<Token> {
        self.ws_before = false;
        self.nl_before = false;
        while let Some(c) = self.current() {
            if c == '\n' {
                self.nl_before = true;
            } else if !c.is_whitespace() {
                break;
            }
            self.ws_before = true;
            self.pos += 1;
        }

        let ch = self.current()?;

        // Jinja
        if ch == '{' && matches!(self.peek(1), Some('{') | Some('%') | Some('#')) {
            return Some(self.read_jinja());
        }

        // Comments
        if self.starts_with("--") {
            let text = self.read_while(|c| c != '\n');
            return Some(self.tok(Kind::LineComment, text.trim_end().to_string()));
        }
        if self.starts_with("/*") {
            let start = self.pos;
            self.pos += 2;
            while self.pos < self.input.len() && !self.starts_with("*/") {
                self.pos += 1;
            }
            self.pos = (self.pos + 2).min(self.input.len());
            let text: String = self.input[start..self.pos].iter().collect();
            return Some(self.tok(Kind::BlockComment, text));
        }

        let single = |k: Kind, s: &mut Self| {
            s.pos += 1;
            Some(s.tok(k, ch.to_string()))
        };
        match ch {
            '(' => return single(Kind::LParen, self),
            ')' => return single(Kind::RParen, self),
            ',' => return single(Kind::Comma, self),
            ';' => return single(Kind::Semi, self),
            '*' if self.peek(1) == Some('=') => {
                self.pos += 2;
                return Some(self.tok(Kind::Op, "*=".to_string()));
            }
            '*' => return single(Kind::Star, self),
            _ => {}
        }

        // Numbers (including `.5` when not a member access)
        let operand_before = matches!(
            self.prev_kind(),
            Some(Kind::Ident | Kind::RParen | Kind::JinjaExpr | Kind::Number | Kind::Str)
        );
        if ch.is_ascii_digit()
            || (ch == '$' && self.peek(1).is_some_and(|c| c.is_ascii_digit()))
            || (ch == '.' && self.peek(1).is_some_and(|c| c.is_ascii_digit()) && !operand_before)
        {
            let mut text = String::from(ch);
            self.pos += 1;
            text += &self.read_while(|c| c.is_alphanumeric() || c == '.');
            // Signed exponent: 1e-5 (but not hex, where 0x1E-5 is a subtraction)
            let hex = text.starts_with("0x") || text.starts_with("0X");
            if !hex
                && text.ends_with(['e', 'E'])
                && matches!(self.current(), Some('+' | '-'))
                && self.peek(1).is_some_and(|c| c.is_ascii_digit())
            {
                text.push(self.input[self.pos]);
                self.pos += 1;
                text += &self.read_while(|c| c.is_ascii_digit());
            }
            return Some(self.tok(Kind::Number, text));
        }
        if ch == '.' {
            return single(Kind::Dot, self);
        }

        // Strings
        if ch == '\'' {
            let s = self.read_quoted(1, '\'');
            return Some(self.tok(Kind::Str, s));
        }
        if (ch == 'N' || ch == 'n') && self.peek(1) == Some('\'') {
            let s = self.read_quoted(2, '\'');
            return Some(self.tok(Kind::Str, s));
        }

        // Quoted identifiers
        if ch == '[' || ch == '"' || ch == '`' {
            let close = match ch {
                '[' => ']',
                c => c,
            };
            let s = self.read_quoted(1, close);
            return Some(self.ident_or_call(s));
        }

        // Words
        if ch.is_alphabetic() || ch == '_' || ch == '@' || ch == '#' {
            let word =
                self.read_while(|c| c.is_alphanumeric() || matches!(c, '_' | '@' | '#' | '$'));
            if ch == '@' || ch == '#' || self.prev_kind() == Some(Kind::Dot) {
                return Some(self.ident_or_call(word));
            }
            let upper = word.to_uppercase();
            let paren_next = self.next_non_ws(self.pos) == Some('(');
            if is_function(&upper) && paren_next {
                return Some(self.tok(Kind::Function, word));
            }
            if is_keyword(&upper) && self.current() != Some('.') {
                return Some(self.tok(Kind::Keyword, word));
            }
            return Some(self.ident_or_call(word));
        }

        // Operators
        let two: String = [Some(ch), self.peek(1)].iter().flatten().collect();
        if matches!(
            two.as_str(),
            "<=" | ">="
                | "<>"
                | "!="
                | "!<"
                | "!>"
                | "||"
                | "+="
                | "-="
                | "/="
                | "%="
                | "&="
                | "|="
                | "^="
                | "::"
        ) {
            self.pos += 2;
            return Some(self.tok(Kind::Op, two));
        }
        single(Kind::Op, self)
    }

    fn ident_or_call(&mut self, text: String) -> Token {
        let kind = if self.current() == Some('(') {
            Kind::Call
        } else {
            Kind::Ident
        };
        self.tok(kind, text)
    }

    pub fn tokenize(mut self) -> Vec<Token> {
        while let Some(t) = self.next_token() {
            self.tokens.push(t);
        }
        fold_phrases(self.tokens)
    }
}

/// Merge multi-word keywords (`group by`, `left outer join`, ...) into one token.
fn fold_phrases(tokens: Vec<Token>) -> Vec<Token> {
    let mut out: Vec<Token> = Vec::with_capacity(tokens.len());
    let mut i = 0;
    'outer: while i < tokens.len() {
        if tokens[i].kind == Kind::Keyword {
            for phrase in PHRASES {
                let n = phrase.len();
                if i + n <= tokens.len()
                    && (0..n).all(|k| {
                        tokens[i + k].kind == Kind::Keyword
                            && tokens[i + k].text.eq_ignore_ascii_case(phrase[k])
                    })
                {
                    let mut t = tokens[i].clone();
                    t.text = tokens[i..i + n]
                        .iter()
                        .map(|t| t.text.as_str())
                        .collect::<Vec<_>>()
                        .join(" ");
                    out.push(t);
                    i += n;
                    continue 'outer;
                }
            }
        }
        out.push(tokens[i].clone());
        i += 1;
    }
    out
}
