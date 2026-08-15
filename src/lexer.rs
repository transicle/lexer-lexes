#[derive(Debug)]
#[allow(unused)]
pub enum Token {
    Number(f64),

    Plus,
    Minus,
    Mul,
    Div,

    LeftParen,
    RightParen,
}

pub struct Lexer<'a> {
    pub source: &'a str,
    pub pos: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            pos: 0
        }
    }

//  Core
    fn consume(&mut self) {
        if !self.eof() {
            self.pos += 1;
        }
    }

    fn eof(&self) -> bool {
        self.pos >= self.source.len()
    }

    fn current(&self) -> u8 {
        self.source.as_bytes()[self.pos]
    }

    fn skip_ws(&mut self) {
        while !self.eof() && (self.current() as char).is_ascii_whitespace() {
            self.consume();
        }
    }

//  Public Interface
    pub fn lex(&mut self) -> Vec<Token> {
        let mut tokens: Vec<Token> = vec![];

        while !self.eof() {
            self.skip_ws();

            // println!("{}", self.source.len());
            match self.current() {
                b'+' => { self.consume(); tokens.push(Token::Plus); }
                b'-' => { self.consume(); tokens.push(Token::Minus); }
                b'*' => { self.consume(); tokens.push(Token::Mul); }
                b'/' => { self.consume(); tokens.push(Token::Div); }
                b'(' => { self.consume(); tokens.push(Token::LeftParen); }
                b')' => { self.consume(); tokens.push(Token::RightParen); }

                _ => {
                    if char::is_digit(self.current() as char, 10) {
                        let start = self.pos;
                        let mut is_float = false;

                        while !self.eof() {
                            let byte = self.source.as_bytes()[self.pos];

                            if char::is_digit(byte as char, 10) {
                                self.consume();
                            } else if byte == b'.' && !is_float {
                                self.consume();

                                is_float = true;
                            } else {
                                break;
                            }
                        }

                        tokens.push(Token::Number(self.source[start..self.pos].parse().unwrap()))
                    }
                }
            }
        }

        tokens
    }
}
