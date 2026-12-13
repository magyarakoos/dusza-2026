use std::{iter::Peekable, str::Chars};

use crate::token::Token;

pub struct Lexer<'a> {
    lines: Vec<&'a str>,
}

#[derive(Debug)]
pub enum LexerError {
    EmptyLine { line: usize },
    InconsistentIndentation { line: usize },
    UnknownToken { line: usize, token: String },
}

impl<'a> Lexer<'a> {
    pub fn from_str(s: &'a str) -> Self {
        let lines: Vec<_> = s.lines().collect();
        Self { lines }
    }
    pub fn tokenize(&self) -> Result<Vec<Token>, LexerError> {
        let mut tokens = vec![];
        let mut indent_levels: Vec<u32> = vec![0];
        for (i, line) in self.lines.iter().enumerate() {
            if line.is_empty() {
                return Err(LexerError::EmptyLine { line: i + 1 });
            }

            let mut it = line.chars().peekable();

            let spaces = {
                let mut spaces = 0;
                while let Some(' ') = it.peek() {
                    it.next();
                    spaces += 1;
                }
                spaces
            };

            if spaces > *indent_levels.last().unwrap() {
                indent_levels.push(spaces);
                tokens.push(Token::Indent);
            } else {
                while spaces < *indent_levels.last().unwrap() {
                    indent_levels.pop();
                    tokens.push(Token::Dedent);
                }
                if spaces != *indent_levels.last().unwrap() {
                    return Err(LexerError::InconsistentIndentation { line: i + 1 });
                }
            }

            while it.peek().is_some() {
                tokens.push(Self::get_token(i, &mut it)?);
            }

            tokens.push(Token::Newline);
        }
        Ok(tokens)
    }

    fn is_reserved_word(s: &str) -> bool {
        match s.to_lowercase().as_str() {
            "and" | "by" | "else" | "false" | "forward" | "here" | "if" | "isthere" | "mine"
            | "not" | "or" | "print" | "set" | "step" | "to" | "true" | "turn" | "while" => true,
            _ => false,
        }
    }

    fn is_valid_ident(s: &str) -> bool {
        if let Some(c) = s.chars().nth(0) {
            if c.is_digit(10) {
                return false;
            }
            !Self::is_reserved_word(s)
        } else {
            false
        }
    }

    fn get_token(i: usize, it: &mut Peekable<Chars<'_>>) -> Result<Token, LexerError> {
        let mut s = String::new();
        while let Some(c) = it.next() {
            if c == ' ' {
                break;
            }
            s.push(c);
        }

        match s.as_str() {
            "set" => Ok(Token::Set),
            "if" => Ok(Token::If),
            "else" => Ok(Token::Else),
            "while" => Ok(Token::While),
            "step" => Ok(Token::Step),
            "turn" => Ok(Token::Turn),
            "mine" => Ok(Token::Mine),
            "print" => Ok(Token::Print),
            "forward" => Ok(Token::Forward),
            "by" => Ok(Token::By),
            "here" => Ok(Token::Here),
            "to" => Ok(Token::To),
            "isThere" => Ok(Token::IsThere),
            "+" => Ok(Token::Plus),
            "-" => Ok(Token::Minus),
            "*" => Ok(Token::Multiply),
            "=" => Ok(Token::Equal),
            "<>" => Ok(Token::NotEqual),
            "<" => Ok(Token::LessThan),
            "<=" => Ok(Token::LessEqual),
            ">" => Ok(Token::GreaterThan),
            ">=" => Ok(Token::GreaterEqual),
            "and" => Ok(Token::And),
            "or" => Ok(Token::Or),
            "not" => Ok(Token::Not),
            "true" => Ok(Token::BooleanLit { value: true }),
            "false" => Ok(Token::BooleanLit { value: false }),
            _ => {
                if let Ok(x) = s.parse::<i64>() {
                    Ok(Token::Number { value: x })
                } else if Self::is_valid_ident(&s) {
                    Ok(Token::Ident { name: s })
                } else {
                    Err(LexerError::UnknownToken {
                        line: i + 1,
                        token: s,
                    })
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reserved_word() {
        assert!(Lexer::is_reserved_word("while"));
    }

    #[test]
    fn reserved_word_is_there() {
        assert!(Lexer::is_reserved_word("isThere"));
    }

    #[test]
    fn reserved_word_case_sensitive() {
        assert!(Lexer::is_reserved_word("While"));
    }

    #[test]
    fn not_reserved_word() {
        assert!(!Lexer::is_reserved_word("a"));
    }

    #[test]
    fn valid_ident() {
        assert!(Lexer::is_valid_ident("abc"));
    }

    #[test]
    fn valid_ident_with_numbers() {
        assert!(Lexer::is_valid_ident("abc123"));
    }

    #[test]
    fn invalid_ident_keyword() {
        assert!(!Lexer::is_valid_ident("while"));
    }

    #[test]
    fn invalid_ident_number() {
        assert!(!Lexer::is_valid_ident("123"));
    }

    #[test]
    fn invalid_ident_empty() {
        assert!(!Lexer::is_valid_ident(""));
    }

    #[test]
    fn tokenize_simple() {
        let s = "set a to 1\nprint a";
        let lexer = Lexer::from_str(s);
        let tokens = lexer.tokenize().unwrap();
        assert_eq!(
            tokens,
            vec![
                Token::Set,
                Token::Ident {
                    name: "a".to_string()
                },
                Token::To,
                Token::Number { value: 1 },
                Token::Newline,
                Token::Print,
                Token::Ident {
                    name: "a".to_string()
                },
                Token::Newline
            ]
        )
    }

    #[test]
    fn tokenize_math() {
        let s = "set a to 834 * 73\nset b to a <= 10000";
        let lexer = Lexer::from_str(s);
        let tokens = lexer.tokenize().unwrap();
        assert_eq!(
            tokens,
            vec![
                Token::Set,
                Token::Ident {
                    name: "a".to_string()
                },
                Token::To,
                Token::Number { value: 834 },
                Token::Multiply,
                Token::Number { value: 73 },
                Token::Newline,
                Token::Set,
                Token::Ident {
                    name: "b".to_string()
                },
                Token::To,
                Token::Ident {
                    name: "a".to_string()
                },
                Token::LessEqual,
                Token::Number { value: 10000 },
                Token::Newline
            ]
        )
    }

    #[test]
    fn tokenize_indented() {
        let s = "if true\n  print true\n  set a to 0\nelse\n  print false\nprint 42";
        let lexer = Lexer::from_str(s);
        let tokens = lexer.tokenize().unwrap();
        assert_eq!(
            tokens,
            vec![
                Token::If,
                Token::BooleanLit { value: true },
                Token::Newline,
                Token::Indent,
                Token::Print,
                Token::BooleanLit { value: true },
                Token::Newline,
                Token::Set,
                Token::Ident {
                    name: "a".to_string()
                },
                Token::To,
                Token::Number { value: 0 },
                Token::Newline,
                Token::Dedent,
                Token::Else,
                Token::Newline,
                Token::Indent,
                Token::Print,
                Token::BooleanLit { value: false },
                Token::Newline,
                Token::Dedent,
                Token::Print,
                Token::Number { value: 42 },
                Token::Newline,
            ]
        )
    }

    #[test]
    fn tokenize_empty_line() {
        let s = "set a to 1\n\nset b to true";
        let lexer = Lexer::from_str(s);
        match lexer.tokenize() {
            Ok(tokens) => panic!("This should be an Err: {:?}", tokens),
            Err(LexerError::EmptyLine { line: 2 }) => {}
            Err(e) => panic!("This should be an Err(LexerError::EmptyLine): {:?}", e),
        }
    }

    #[test]
    fn tokenize_inconsistent_indent() {
        let s = "if true\n    print 1\n  print 2";
        let lexer = Lexer::from_str(s);
        match lexer.tokenize() {
            Ok(tokens) => panic!("This should be an Err: {:?}", tokens),
            Err(LexerError::InconsistentIndentation { line: 3 }) => {}
            Err(e) => panic!(
                "This should be an Err(LexerError::InconsistentIndentation): {:?}",
                e
            ),
        }
    }

    #[test]
    fn tokenize_long() {
        let mut s = String::new();
        let mut expected = vec![];
        for i in 0..1000 {
            s.push_str(&format!("set a to {i}\n"));
            let mut line = vec![
                Token::Set,
                Token::Ident {
                    name: "a".to_string(),
                },
                Token::To,
                Token::Number { value: i },
                Token::Newline,
            ];
            expected.append(&mut line);
        }
        let lexer = Lexer::from_str(&s);
        let tokens = lexer.tokenize().unwrap();
        assert_eq!(tokens, expected);
    }
}
