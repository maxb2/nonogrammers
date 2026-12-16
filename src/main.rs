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

struct NonogramRecord {
    id: i32,
    author_id: Option<i32>,
    title: String,
    author_name: Option<String>,
    is_adult: bool,
    column_count: i32,
    rows_count: i32,
    color_count: Option<i32>,
    colors: Option<Vec<String>>,
    column_cells: Vec<Vec<i32>>,
    column_colors: Option<Vec<Vec<i32>>>,
    row_cells: Vec<Vec<i32>>,
    row_colors: Option<Vec<Vec<i32>>>,
}

enum Item<'a> {
    Num(i32),
    Text(&'a str),
    Array(Vec<Item<'a>>),
    Null,
}

struct Parser<'a> {
    lexer: Lexer<'a>,
    current_token: Token<'a>,
}

impl<'a> Parser<'a> {
    fn new(input: &'a mut Input<'a>) -> Self {
        let mut lexer = Lexer { chars: input };
        let current_token = lexer.next_token();

        Parser {
            lexer,
            current_token,
        }
    }

    fn advance(&mut self) {
        self.current_token = self.lexer.next_token();
    }

    fn maybe_num(&mut self) -> Result<Item, String> {
        match self.current_token {
            Token::Number(n) => {
                self.advance();
                Ok(Item::Num(n))
            }
            Token::Separator => {
                self.advance();
                Ok(Item::Null)
            }
            _ => Err(format!("Expected number, found {:?}", self.current_token)),
        }
    }

    fn maybe_text(&mut self) -> Result<Item, String> {
        match self.current_token {
            Token::Text(text) => {
                self.advance();
                Ok(Item::Text(text))
            }
            Token::Separator => {
                self.advance();
                Ok(Item::Null)
            }
            _ => Err(format!("Expected text, found {:?}", self.current_token)),
        }
    }

    fn num_array(&mut self) -> Result<Item, String> {
        let mut num_array: Vec<Item> = Vec::new();
        let mut current_step = 0;
        loop {
            match self.current_token {
                Token::Number(n) => {
                    self.advance();
                    num_array.push(Item::Num(n));
                }
                Token::Comma => {
                    self.advance();
                    continue;
                }
                Token::Separator => {
                    self.advance();
                    break;
                }
                _ => {
                    return Err(format!(
                        "Error in array parse, got {:?}",
                        self.current_token
                    ));
                }
            }
        }
        Ok(Item::Array(num_array))
    }

    fn color_array(&mut self) -> Result<Item, String> {
        // TODO: actually implement this. It always returns null for now.

        loop {
            match self.current_token {
                Token::Separator => {
                    self.advance();
                    break;
                }
                _ => self.advance(),
            }
        }
        Ok(Item::Null)
    }

    fn parse_one(&mut self) -> Result<NonogramRecord, String> {
        loop {
            match self.current_token {
                Token::Number(_) => break,
                _ => self.advance(),
            }
        }

        let id = match self.maybe_num()? {
            Item::Num(n) => n,
            _ => return Err(format!(""))
        };
        let author_id = match self.maybe_num()? {
            Item::Num(n) => Some(n),
            _ => None
        };
        let title = match self.maybe_num()? {
            Item::Text(n) => n.to_owned(),
            _ => return Err(format!(""))
        };
        let author_name = match self.maybe_num()? {
            Item::Text(n) => Some(n.to_owned()),
            _ => None
        };
        let is_adult = match self.maybe_num()? {
            Item::Num(_) => true,
            _ => false,
        };
        let column_count = match self.maybe_num()? {
            Item::Num(n) => n,
            _ => return Err(format!("Column count is not a number")),
        };
        let rows_count = match self.maybe_num()? {
            Item::Num(n) => n,
            _ => return Err(format!("Rows count is not a number")),
        };
        let color_count = match self.maybe_num()? {
            Item::Num(n) => Some(n),
            _ => None,
        };

        let colors = None;

        let color_array = self.color_array()?;

        let mut column_cells: Vec<Vec<i32>> = Vec::new();

        for _ in 0..column_count {
            let mut x: Vec<i32> = Vec::new();
            match self.num_array()? {
                Item::Array(col_arr) => {
                    col_arr.iter().for_each(|elem| match elem {
                        Item::Num(n) => x.push(*n),
                        _ => unreachable!(),
                    });
                }
                _ => return Err(format!("error in parsing column_cells")),
            }
            column_cells.push(x);
        }

        let column_colors = None;

        for _ in 0..column_count {
            self.color_array()?;
        }

        let mut row_cells: Vec<Vec<i32>> = Vec::new();

        for _ in 0..rows_count {
            let mut x: Vec<i32> = Vec::new();
            match self.num_array()? {
                Item::Array(row_arr) => {
                    row_arr.iter().for_each(|elem| match elem {
                        Item::Num(n) => x.push(*n),
                        _ => unreachable!(),
                    });
                }
                _ => return Err(format!("error in parsing row_cells")),
            }
            row_cells.push(x);
        }

        let row_colors = None;

        for _ in 0..rows_count {
            self.color_array()?;
        }

        Ok(NonogramRecord {
            id,
            author_id,
            title,
            author_name,
            is_adult,
            column_count,
            rows_count,
            color_count,
            colors,
            column_cells,
            column_colors,
            row_cells,
            row_colors,
        })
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
