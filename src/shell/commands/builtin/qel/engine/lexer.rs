//! Tokenizer for qel. Newlines are significant (they terminate statements),
//! and `/.../` is read as an ERE literal whenever an operand is expected.

use super::error::{QelError, Span};

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum TokenKind {
    Number(f64),
    String(String),
    Regex(String),
    Ident(String),
    Dollar,
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Comma,
    Semicolon,
    Newline,
    Question,
    Colon,
    DotDot,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    Eq,
    EqEq,
    NotEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    Match,
    NotMatch,
    AndAnd,
    OrOr,
    Not,
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,
    PercentEq,
    CaretEq,
    PlusPlus,
    MinusMinus,
    RedirectAppend,
    Pipe,
    Eof,
}

#[derive(Debug, Clone)]
pub(crate) struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

pub(crate) fn tokenize(source: &str) -> Result<Vec<Token>, QelError> {
    Lexer::new(source).run()
}

struct Lexer<'a> {
    source: &'a str,
    chars: Vec<char>,
    offsets: Vec<usize>,
    pos: usize,
    regex_allowed: bool,
}

impl<'a> Lexer<'a> {
    fn new(source: &'a str) -> Self {
        let chars: Vec<char> = source.chars().collect();
        let mut offsets: Vec<usize> = source.char_indices().map(|(i, _)| i).collect();
        offsets.push(source.len());
        Self {
            source,
            chars,
            offsets,
            pos: 0,
            regex_allowed: true,
        }
    }

    fn run(mut self) -> Result<Vec<Token>, QelError> {
        let mut out = Vec::new();
        while let Some(c) = self.peek() {
            let start = self.offset();
            match c {
                ' ' | '\t' | '\r' => {
                    self.bump();
                }
                '\n' => {
                    self.bump();
                    out.push(Token {
                        kind: TokenKind::Newline,
                        span: Span::new(start, self.offset()),
                    });
                    self.regex_allowed = true;
                }
                '#' => {
                    while self.peek().is_some_and(|c| c != '\n') {
                        self.bump();
                    }
                }
                '\\' if self.peek_n(1) == Some('\n') => {
                    self.bump();
                    self.bump();
                }
                '"' => {
                    let tok = self.string_literal()?;
                    self.regex_allowed = false;
                    out.push(tok);
                }
                '/' if self.regex_allowed => {
                    let tok = self.regex_literal()?;
                    self.regex_allowed = false;
                    out.push(tok);
                }
                c if c.is_ascii_digit()
                    || (c == '.' && self.peek_n(1).is_some_and(|n| n.is_ascii_digit())) =>
                {
                    let tok = self.number_literal()?;
                    out.push(tok);
                }
                c if is_ident_start(c) => {
                    let tok = self.ident();
                    out.push(tok);
                }
                _ => {
                    let kind = self.operator()?;
                    let span = Span::new(start, self.offset());
                    self.update_regex_context(&kind);
                    out.push(Token { kind, span });
                }
            }
        }
        out.push(Token {
            kind: TokenKind::Eof,
            span: Span::new(self.source.len(), self.source.len()),
        });
        Ok(out)
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn peek_n(&self, n: usize) -> Option<char> {
        self.chars.get(self.pos + n).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        Some(c)
    }

    fn offset(&self) -> usize {
        self.offsets[self.pos.min(self.offsets.len() - 1)]
    }

    fn string_literal(&mut self) -> Result<Token, QelError> {
        let start = self.offset();
        self.bump(); // opening quote
        let mut out = String::new();
        loop {
            let Some(c) = self.bump() else {
                return Err(QelError::parse(
                    Span::new(start, self.source.len()),
                    "unterminated string literal",
                ));
            };
            match c {
                '"' => break,
                '\\' => out.push(self.escape()?),
                other => out.push(other),
            }
        }
        Ok(Token {
            kind: TokenKind::String(out),
            span: Span::new(start, self.offset()),
        })
    }

    fn escape(&mut self) -> Result<char, QelError> {
        let start = self.offset();
        let Some(c) = self.bump() else {
            return Err(QelError::parse(
                Span::new(start, start),
                "unterminated escape sequence",
            ));
        };
        Ok(match c {
            'n' => '\n',
            't' => '\t',
            'r' => '\r',
            'a' => '\u{07}',
            'b' => '\u{08}',
            'f' => '\u{0c}',
            'v' => '\u{0b}',
            'e' => '\u{1b}',
            '\\' => '\\',
            '"' => '"',
            '\'' => '\'',
            '/' => '/',
            'x' => self.hex_escape(2)?,
            'u' => self.hex_escape(4)?,
            'U' => self.hex_escape(8)?,
            '0'..='7' => {
                let mut value = c.to_digit(8).unwrap();
                let max = if c == '0' { 3 } else { 2 };
                let mut used = 0;
                while used < max {
                    match self.peek().and_then(|n| n.to_digit(8)) {
                        Some(d) => {
                            value = value * 8 + d;
                            self.bump();
                            used += 1;
                        }
                        None => break,
                    }
                }
                char::from_u32(value & 0xff).unwrap_or('\u{fffd}')
            }
            other => other,
        })
    }

    fn hex_escape(&mut self, max: usize) -> Result<char, QelError> {
        let start = self.offset();
        let mut value = 0u32;
        let mut used = 0;
        while used < max {
            let Some(d) = self.peek().and_then(|c| c.to_digit(16)) else {
                break;
            };
            value = value * 16 + d;
            self.bump();
            used += 1;
        }
        if used == 0 {
            return Err(QelError::parse(
                Span::new(start, self.offset()),
                "hex escape needs at least one digit",
            ));
        }
        char::from_u32(value).ok_or_else(|| {
            QelError::parse(
                Span::new(start, self.offset()),
                "invalid Unicode escape value",
            )
        })
    }

    fn regex_literal(&mut self) -> Result<Token, QelError> {
        let start = self.offset();
        self.bump(); // opening slash
        let mut out = String::new();
        loop {
            let Some(c) = self.bump() else {
                return Err(QelError::parse(
                    Span::new(start, self.source.len()),
                    "unterminated regular expression literal",
                ));
            };
            match c {
                '/' => break,
                '\\' => match self.peek() {
                    Some('/') => {
                        self.bump();
                        out.push('/');
                    }
                    Some(next) => {
                        self.bump();
                        out.push('\\');
                        out.push(next);
                    }
                    None => {
                        return Err(QelError::parse(
                            Span::new(start, self.source.len()),
                            "unterminated regular expression literal",
                        ))
                    }
                },
                other => out.push(other),
            }
        }
        Ok(Token {
            kind: TokenKind::Regex(out),
            span: Span::new(start, self.offset()),
        })
    }

    fn number_literal(&mut self) -> Result<Token, QelError> {
        let start = self.offset();
        let mut text = String::new();
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            text.push(self.bump().unwrap());
        }
        if self.peek() == Some('.') && self.peek_n(1).is_some_and(|c| c.is_ascii_digit()) {
            text.push(self.bump().unwrap());
            while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                text.push(self.bump().unwrap());
            }
        }
        if matches!(self.peek(), Some('e' | 'E')) {
            let save = self.pos;
            let mut exp = String::new();
            exp.push(self.bump().unwrap());
            if matches!(self.peek(), Some('+' | '-')) {
                exp.push(self.bump().unwrap());
            }
            if self.peek().is_some_and(|c| c.is_ascii_digit()) {
                while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                    exp.push(self.bump().unwrap());
                }
                text.push_str(&exp);
            } else {
                self.pos = save;
            }
        }
        let value = text.parse::<f64>().map_err(|_| {
            QelError::parse(
                Span::new(start, self.offset()),
                format!("invalid number '{text}'"),
            )
        })?;
        self.regex_allowed = false;
        Ok(Token {
            kind: TokenKind::Number(value),
            span: Span::new(start, self.offset()),
        })
    }

    fn ident(&mut self) -> Token {
        let start = self.offset();
        let mut text = String::new();
        while self.peek().is_some_and(is_ident_continue) {
            text.push(self.bump().unwrap());
        }
        self.regex_allowed = matches!(
            text.as_str(),
            "print"
                | "printf"
                | "return"
                | "if"
                | "while"
                | "for"
                | "in"
                | "delete"
                | "exit"
                | "else"
        );
        Token {
            kind: TokenKind::Ident(text),
            span: Span::new(start, self.offset()),
        }
    }

    fn operator(&mut self) -> Result<TokenKind, QelError> {
        let start = self.offset();
        let c = self.bump().unwrap();
        let next = self.peek();
        let kind = match c {
            '(' => TokenKind::LParen,
            ')' => TokenKind::RParen,
            '{' => TokenKind::LBrace,
            '}' => TokenKind::RBrace,
            '[' => TokenKind::LBracket,
            ']' => TokenKind::RBracket,
            ',' => TokenKind::Comma,
            ';' => TokenKind::Semicolon,
            '?' => TokenKind::Question,
            ':' => TokenKind::Colon,
            '$' => TokenKind::Dollar,
            '+' if next == Some('+') => {
                self.bump();
                TokenKind::PlusPlus
            }
            '+' if next == Some('=') => {
                self.bump();
                TokenKind::PlusEq
            }
            '+' => TokenKind::Plus,
            '-' if next == Some('-') => {
                self.bump();
                TokenKind::MinusMinus
            }
            '-' if next == Some('=') => {
                self.bump();
                TokenKind::MinusEq
            }
            '-' => TokenKind::Minus,
            '*' if next == Some('=') => {
                self.bump();
                TokenKind::StarEq
            }
            '*' => TokenKind::Star,
            '/' if next == Some('=') => {
                self.bump();
                TokenKind::SlashEq
            }
            '/' => TokenKind::Slash,
            '%' if next == Some('=') => {
                self.bump();
                TokenKind::PercentEq
            }
            '%' => TokenKind::Percent,
            '^' if next == Some('=') => {
                self.bump();
                TokenKind::CaretEq
            }
            '^' => TokenKind::Caret,
            '=' if next == Some('=') => {
                self.bump();
                TokenKind::EqEq
            }
            '=' => TokenKind::Eq,
            '!' if next == Some('=') => {
                self.bump();
                TokenKind::NotEq
            }
            '!' if next == Some('~') => {
                self.bump();
                TokenKind::NotMatch
            }
            '!' => TokenKind::Not,
            '~' => TokenKind::Match,
            '<' if next == Some('=') => {
                self.bump();
                TokenKind::LtEq
            }
            '<' => TokenKind::Lt,
            '>' if next == Some('=') => {
                self.bump();
                TokenKind::GtEq
            }
            '>' if next == Some('>') => {
                self.bump();
                TokenKind::RedirectAppend
            }
            '>' => TokenKind::Gt,
            '&' if next == Some('&') => {
                self.bump();
                TokenKind::AndAnd
            }
            '|' if next == Some('|') => {
                self.bump();
                TokenKind::OrOr
            }
            '|' => TokenKind::Pipe,
            '.' if next == Some('.') => {
                self.bump();
                TokenKind::DotDot
            }
            other => {
                return Err(QelError::parse(
                    Span::new(start, self.offset()),
                    format!("unexpected character '{other}'"),
                ));
            }
        };
        Ok(kind)
    }

    fn update_regex_context(&mut self, kind: &TokenKind) {
        self.regex_allowed = !matches!(
            kind,
            TokenKind::RParen
                | TokenKind::RBracket
                | TokenKind::PlusPlus
                | TokenKind::MinusMinus
                | TokenKind::String(_)
                | TokenKind::Regex(_)
                | TokenKind::Number(_)
        );
    }
}

fn is_ident_start(c: char) -> bool {
    c == '_' || c.is_alphabetic()
}

fn is_ident_continue(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(src: &str) -> Vec<TokenKind> {
        tokenize(src).unwrap().into_iter().map(|t| t.kind).collect()
    }

    #[test]
    fn lexes_literals_and_operators() {
        assert_eq!(
            kinds(r#"BEGIN { print $1 + 2.5 "x\n" }"#),
            vec![
                TokenKind::Ident("BEGIN".into()),
                TokenKind::LBrace,
                TokenKind::Ident("print".into()),
                TokenKind::Dollar,
                TokenKind::Number(1.0),
                TokenKind::Plus,
                TokenKind::Number(2.5),
                TokenKind::String("x\n".into()),
                TokenKind::RBrace,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn division_is_not_a_regex_literal() {
        assert_eq!(
            kinds("1 / 2"),
            vec![
                TokenKind::Number(1.0),
                TokenKind::Slash,
                TokenKind::Number(2.0),
                TokenKind::Eof
            ]
        );
    }

    #[test]
    fn regex_allows_escaped_slash() {
        assert_eq!(
            kinds(r#"/a\/b/"#),
            vec![TokenKind::Regex("a/b".into()), TokenKind::Eof]
        );
    }

    #[test]
    fn comments_and_newlines_are_kept() {
        assert_eq!(
            kinds("# hi\nprint 1"),
            vec![
                TokenKind::Newline,
                TokenKind::Ident("print".into()),
                TokenKind::Number(1.0),
                TokenKind::Eof
            ]
        );
    }

    #[test]
    fn unterminated_literals_are_errors_with_spans() {
        let err = tokenize("\"oops").unwrap_err();
        assert_eq!(err.kind, super::super::error::ErrorKind::Parse);
        assert!(err.span.is_some());
    }
}
