use std::{fs::File, io::Read};

struct Input<'source> {
    source: &'source str,
    position: usize,
}

impl<'source> Input<'source> {
    fn new(source: &'source str) -> Self {
        Input {
            source,
            position: 0,
        }
    }

    fn peek(&self) -> Option<char> {
        self.source[self.position..].chars().next()
    }

    fn next(&mut self) -> Option<char> {
        let result = self.peek();
        if let Some(c) = result {
            self.position += c.len_utf8();
        }
        result
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
enum Token<'a> {
    Comment(&'a str),
    Number(i32),
    Separator,
    Comma,
    Text(&'a str),
    NewLine,
    Eof,
}

struct Lexer<'a> {
    chars: &'a mut Input<'a>,
}

impl<'a> Lexer<'a> {
    fn new(input: &'a mut Input<'a>) -> Self {
        Lexer { chars: input }
    }

    fn next_token(&mut self) -> Token<'a> {
        match self.chars.peek() {
            Some('#') => {
                let start_pos = self.chars.position;
                while let Some(ch) = self.chars.peek() {
                    if ch != '\n' {
                        self.chars.next();
                    } else {
                        break;
                    }
                }
                Token::Comment(&self.chars.source[start_pos..self.chars.position])
            }
            Some(ch) if ch.is_alphabetic() => {
                let start_pos = self.chars.position;
                while let Some(ch) = self.chars.peek() {
                    if ch != ';' {
                        self.chars.next();
                    } else {
                        break;
                    }
                }
                Token::Text(&self.chars.source[start_pos..self.chars.position])
            }
            Some(ch) if ch.is_ascii_digit() => {
                let mut n = 0;
                while let Some(ch) = self.chars.peek() {
                    if ch.is_ascii_digit() {
                        n = n * 10 + (ch as i32 - '0' as i32);
                        self.chars.next();
                    } else {
                        break;
                    }
                }
                Token::Number(n)
            }
            Some(';') => {
                self.chars.next();
                Token::Separator
            }
            Some(',') => {
                self.chars.next();
                Token::Comma
            }
            Some('\r') => {
                self.chars.next();
                self.next_token()
            }
            Some('\n') => {
                self.chars.next();
                Token::NewLine
            }
            _ => {
                self.chars.next();
                Token::Eof
            }
        }
    }
}

fn main() -> std::io::Result<()> {
    let mut file = File::open("archive.nono")?;
    let mut contents = String::new();

    file.read_to_string(&mut contents)?;

    let mut input = Input::new(contents.as_str());

    let mut lexer = Lexer::new(&mut input);

    // for _ in 0..10 {
    //     println!("{:?}", lexer.next_token());
    // }

    let mut got_one = false;

    'printloop: loop {
        let token = lexer.next_token();
        match token {
            Token::NewLine => {
                // println!("newline");
                if got_one {
                    break 'printloop;
                } else {
                    continue 'printloop;
                }
            }
            Token::Comment(_) => {
                // println!("comment");
                continue 'printloop;
            }
            _ => {
                got_one = true;
                println!("{:?}", token)
            }
        }
    }

    Ok(())
}
