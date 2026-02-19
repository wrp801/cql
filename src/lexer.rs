use crate::token::{is_function, is_keyword, Token};

pub struct Lexer {
    input: Vec<char>,
    pos: usize,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        Lexer {
            input: input.chars().collect(),
            pos: 0,
        }
    }

    fn current(&self) -> Option<char> {
        if self.pos < self.input.len() {
            Some(self.input[self.pos])
        } else {
            None
        }
    }

    fn peek(&self, offset: usize) -> Option<char> {
        let peek_pos = self.pos + offset;
        if peek_pos < self.input.len() {
            Some(self.input[peek_pos])
        } else {
            None
        }
    }

    fn advance(&mut self) {
        self.pos += 1;
    }

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.current() {
            if ch == ' ' || ch == '\t' || ch == '\r' {
                self.advance();
            } else {
                break;
            }
        }
    }

    fn read_while<F>(&mut self, predicate: F) -> String
    where
        F: Fn(char) -> bool,
    {
        let mut result = String::new();
        while let Some(ch) = self.current() {
            if predicate(ch) {
                result.push(ch);
                self.advance();
            } else {
                break;
            }
        }
        result
    }

    fn read_string(&mut self, quote: char) -> String {
        let mut result = String::new();
        result.push(quote);
        self.advance();

        while let Some(ch) = self.current() {
            result.push(ch);
            if ch == quote {
                if self.peek(1) == Some(quote) {
                    self.advance();
                    result.push(quote);
                    self.advance();
                } else {
                    self.advance();
                    break;
                }
            } else {
                self.advance();
            }
        }
        result
    }

    fn next_token(&mut self) -> Option<Token> {
        self.skip_whitespace();

        let ch = self.current()?;

        if ch == '\n' {
            self.advance();
            return Some(Token::Newline);
        }

        if ch == '(' {
            self.advance();
            return Some(Token::OpenParen);
        }

        if ch == ')' {
            self.advance();
            return Some(Token::CloseParen);
        }

        if ch == ',' {
            self.advance();
            return Some(Token::Comma);
        }

        if ch == ';' {
            self.advance();
            return Some(Token::Semicolon);
        }

        if ch == '.' {
            self.advance();
            return Some(Token::Dot);
        }

        if ch == '\'' || ch == '"' {
            return Some(Token::String(self.read_string(ch)));
        }

        if ch.is_numeric() {
            let num = self.read_while(|c| c.is_numeric() || c == '.');
            return Some(Token::Number(num));
        }

        if ch == '-' && self.peek(1) == Some('-') {
            let comment = self.read_while(|c| c != '\n');
            return Some(Token::Identifier(comment));
        }

        if "=<>!+-*/%".contains(ch) {
            let mut op = ch.to_string();
            self.advance();
            if let Some(next) = self.current() {
                if "=<>".contains(next) {
                    op.push(next);
                    self.advance();
                }
            }
            return Some(Token::Operator(op));
        }

        if ch.is_alphabetic() || ch == '_' || ch == '[' || ch == '@' || ch == '#' {
            if ch == '[' {
                let mut ident = String::new();
                ident.push(ch);
                self.advance();
                while let Some(c) = self.current() {
                    ident.push(c);
                    self.advance();
                    if c == ']' {
                        break;
                    }
                }
                return Some(Token::Identifier(ident));
            }

            let word = self.read_while(|c| c.is_alphanumeric() || c == '_' || c == '@' || c == '#');
            let upper = word.to_uppercase();

            if is_keyword(&upper) {
                return Some(Token::Keyword(word));
            } else if is_function(&upper) {
                return Some(Token::Function(word));
            } else {
                return Some(Token::Identifier(word));
            }
        }

        self.advance();
        Some(Token::Whitespace)
    }

    pub fn tokenize(&mut self) -> Vec<Token> {
        let mut tokens = Vec::new();
        while let Some(token) = self.next_token() {
            if token != Token::Whitespace {
                tokens.push(token);
            }
        }
        tokens
    }
}
