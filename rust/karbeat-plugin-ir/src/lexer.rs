use std::{
    fmt::{Display, Formatter, Result as FmtResult},
    iter::Peekable,
    str::Chars,
};

use crate::{
    error::{IrError, IrErrorKind, Span},
    keyword::{FORBIDDEN_WORDS, Keyword},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Token {
    Keyword(Keyword),
    Name(String),
    Integer(String),
    Float(String),
    Colon,
    Comma,
    OpenParen,
    CloseParen,
    Equals,
    Arrow,
    Dot,
    Range,
    /// The end of a line that has at least one token on it.
    NewLine,
    End,
}

impl Display for Token {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Keyword(keyword) => write!(formatter, "`{}`", keyword.as_str()),
            Self::Name(text) | Self::Integer(text) | Self::Float(text) => {
                write!(formatter, "`{text}`")
            }
            Self::Colon => formatter.write_str("`:`"),
            Self::Comma => formatter.write_str("`,`"),
            Self::OpenParen => formatter.write_str("`(`"),
            Self::CloseParen => formatter.write_str("`)`"),
            Self::Equals => formatter.write_str("`=`"),
            Self::Arrow => formatter.write_str("`->`"),
            Self::Dot => formatter.write_str("`.`"),
            Self::Range => formatter.write_str("`..`"),
            Self::NewLine => formatter.write_str("the end of the line"),
            Self::End => formatter.write_str("the end of the file"),
        }
    }
}

/// Splits `source` into tokens. The last one is always [`Token::End`].
pub(crate) fn tokenize(source: &str) -> Result<Vec<(Token, Span)>, IrError> {
    Lexer::new(source).run()
}

struct Lexer<'a> {
    chars: Peekable<Chars<'a>>,
    position: Span,
    tokens: Vec<(Token, Span)>,

    /// Lines may continue inside parentheses, so a long parameter list can be split.
    open_parens: u32,
}

impl<'a> Lexer<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            chars: source.chars().peekable(),
            position: Span { line: 1, column: 1 },
            tokens: Vec::new(),
            open_parens: 0,
        }
    }

    fn run(mut self) -> Result<Vec<(Token, Span)>, IrError> {
        while let Some(&character) = self.chars.peek() {
            let span = self.position;

            match character {
                '\n' => {
                    self.advance();
                    self.end_line(span);
                }
                ';' => self.skip_comment(),
                _ if character.is_whitespace() => {
                    self.advance();
                }
                'a'..='z' | 'A'..='Z' | '_' => {
                    let token = self.word(span)?;
                    self.tokens.push((token, span));
                }
                '0'..='9' => {
                    let token = self.number(String::new(), span)?;
                    self.tokens.push((token, span));
                }
                _ => {
                    let token = self.symbol(span)?;
                    self.tokens.push((token, span));
                }
            }
        }

        let end = self.position;
        self.open_parens = 0;
        self.end_line(end);
        self.tokens.push((Token::End, end));
        Ok(self.tokens)
    }

    fn advance(&mut self) -> Option<char> {
        let character = self.chars.next()?;

        if character == '\n' {
            self.position.line = self.position.line.saturating_add(1);
            self.position.column = 1;
        } else {
            self.position.column = self.position.column.saturating_add(1);
        }

        Some(character)
    }

    fn end_line(&mut self, span: Span) {
        let blank = matches!(self.tokens.last(), None | Some((Token::NewLine, _)));
        if !blank && self.open_parens == 0 {
            self.tokens.push((Token::NewLine, span));
        }
    }

    fn skip_comment(&mut self) {
        while self.chars.peek().is_some_and(|&next| next != '\n') {
            self.advance();
        }
    }

    /// Takes characters for as long as `accept` allows them.
    fn take_while(&mut self, text: &mut String, accept: impl Fn(char) -> bool) {
        while let Some(&next) = self.chars.peek()
            && accept(next)
        {
            text.push(next);
            self.advance();
        }
    }

    fn word(&mut self, span: Span) -> Result<Token, IrError> {
        let mut text = String::new();
        self.take_while(&mut text, |next| {
            next.is_ascii_alphanumeric() || next == '_'
        });

        if FORBIDDEN_WORDS.contains(&text.as_str()) {
            return Err(IrError::new(span, IrErrorKind::ForbiddenWord(text)));
        }

        Ok(Keyword::from_word(&text).map_or(Token::Name(text), Token::Keyword))
    }

    /// Reads `12`, `1.5`, or `1.5e-3`. `text` already holds the minus sign, if there is one.
    fn number(&mut self, mut text: String, span: Span) -> Result<Token, IrError> {
        let mut float = false;
        self.take_while(&mut text, |next| next.is_ascii_digit());

        // `0..n` is a range, so a dot belongs to the number only when a digit follows it.
        let mut ahead = self.chars.clone();
        if ahead.next() == Some('.') && ahead.next().is_some_and(|next| next.is_ascii_digit()) {
            float = true;
            self.advance();
            text.push('.');
            self.take_while(&mut text, |next| next.is_ascii_digit());
        }

        if self.chars.peek().is_some_and(|&next| next == 'e') {
            float = true;
            self.advance();
            text.push('e');

            if let Some(&sign) = self.chars.peek()
                && matches!(sign, '+' | '-')
            {
                text.push(sign);
                self.advance();
            }
            self.take_while(&mut text, |next| next.is_ascii_digit());
        }

        // Rejects `12abc`, and an exponent without digits.
        let length = text.len();
        self.take_while(&mut text, |next| {
            next.is_ascii_alphanumeric() || next == '_'
        });
        if text.len() != length || !text.ends_with(|last: char| last.is_ascii_digit()) {
            return Err(IrError::new(span, IrErrorKind::InvalidNumber(text)));
        }

        Ok(if float {
            Token::Float(text)
        } else {
            Token::Integer(text)
        })
    }

    fn symbol(&mut self, span: Span) -> Result<Token, IrError> {
        let Some(character) = self.advance() else {
            return Ok(Token::End);
        };
        let next = self.chars.peek().copied();

        Ok(match (character, next) {
            (':', _) => Token::Colon,
            (',', _) => Token::Comma,
            ('=', _) => Token::Equals,
            ('(', _) => {
                self.open_parens = self.open_parens.saturating_add(1);
                Token::OpenParen
            }
            (')', _) => {
                self.open_parens = self.open_parens.saturating_sub(1);
                Token::CloseParen
            }
            ('-', Some('>')) => {
                self.advance();
                Token::Arrow
            }
            ('-', Some('0'..='9')) => self.number(String::from('-'), span)?,
            ('.', Some('.')) => {
                self.advance();
                Token::Range
            }
            ('.', _) => Token::Dot,
            _ => {
                return Err(IrError::new(
                    span,
                    IrErrorKind::UnexpectedCharacter(character),
                ));
            }
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "tests fail by panicking")]

    use super::*;

    fn tokens(source: &str) -> Vec<Token> {
        tokenize(source)
            .unwrap()
            .into_iter()
            .map(|(token, _)| token)
            .collect()
    }

    fn error(source: &str) -> IrErrorKind {
        tokenize(source).unwrap_err().kind
    }

    #[test]
    fn every_keyword_is_recognized() {
        for &keyword in Keyword::ALL {
            assert_eq!(
                tokens(keyword.as_str()),
                [Token::Keyword(keyword), Token::NewLine, Token::End]
            );
        }
    }

    #[test]
    fn excluded_words_are_rejected() {
        for word in FORBIDDEN_WORDS {
            assert_eq!(Keyword::from_word(word), None);
            assert_eq!(error(word), IrErrorKind::ForbiddenWord(word.to_string()));
        }
    }

    #[test]
    fn ranges_and_decimals_are_told_apart() {
        assert_eq!(
            tokens("0..n 0.5 -1.5e-3 -2"),
            [
                Token::Integer("0".into()),
                Token::Range,
                Token::Name("n".into()),
                Token::Float("0.5".into()),
                Token::Float("-1.5e-3".into()),
                Token::Integer("-2".into()),
                Token::NewLine,
                Token::End,
            ]
        );
    }

    #[test]
    fn malformed_numbers_are_rejected() {
        for source in ["12abc", "1e", "1e-", "1.5f"] {
            assert_eq!(error(source), IrErrorKind::InvalidNumber(source.into()));
        }
    }

    #[test]
    fn comments_blank_lines_and_split_parentheses_add_no_lines() {
        assert_eq!(
            tokens("; note\n\na(\n  b ; inside\n)\n\n"),
            [
                Token::Name("a".into()),
                Token::OpenParen,
                Token::Name("b".into()),
                Token::CloseParen,
                Token::NewLine,
                Token::End,
            ]
        );
    }

    #[test]
    fn errors_report_line_and_column() {
        let error = tokenize("nop\n  @").unwrap_err();
        assert_eq!(error.to_string(), "2:3: unexpected character `@`");
    }
}
