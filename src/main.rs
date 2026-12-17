use std::{fs::File, io::Read};

#[derive(Debug, PartialEq, Clone)]
struct NonogramRecord {
    id: i32,
    author_id: Option<i32>,
    title: String,
    author_name: Option<String>,
    is_adult: bool,
    column_count: i32,
    rows_count: i32,
    color_count: i32,
    colors: Option<Vec<u64>>,
    column_cells: Vec<Vec<i32>>,
    column_colors: Option<Vec<Vec<i32>>>,
    row_cells: Vec<Vec<i32>>,
    row_colors: Option<Vec<Vec<i32>>>,
}

impl NonogramRecord {
    fn try_from_str(input: &str) -> Result<Self, String> {
        if input.trim().starts_with("#") {
            return Err("invalid string".to_string());
        };
        let mut field_iter = input.trim().split(";");
        let id: i32 = field_iter
            .next()
            .ok_or("input ended early".to_string())?
            .parse()
            .map_err(|e| format!("{:?}", e))?;
        let author_id: Option<i32> = field_iter
            .next()
            .ok_or("input ended early".to_string())?
            .parse()
            .ok();
        let title = field_iter.next().ok_or("input ended early".to_string())?;
        let author_name = field_iter.next().ok_or("input ended early".to_string())?;
        let is_adult = !field_iter
            .next()
            .ok_or("input ended early".to_string())?
            .is_empty();
        let column_count: i32 = field_iter
            .next()
            .ok_or("input ended early".to_string())?
            .parse()
            .map_err(|e| format!("{:?}", e))?;
        let row_count: i32 = field_iter
            .next()
            .ok_or("input ended early".to_string())?
            .parse()
            .map_err(|e| format!("{:?}", e))?;
        let color_count: i32 = field_iter
            .next()
            .ok_or("input ended early".to_string())?
            .parse()
            .map_err(|e| format!("{:?}", e))?;
        let mut colors: Option<Vec<u64>> = None;
        if color_count > 1 {
            let mut _colors: Vec<u64> = Vec::new();
            for color in field_iter
                .next()
                .ok_or("input ended early".to_string())?
                .split(',')
            {
                _colors.push(u64::from_str_radix(color, 16).map_err(|e| format!("{:?}", e))?);
            }
            colors = Some(_colors);
        } else {
            field_iter.next();
        }
        let mut column_cells: Vec<Vec<i32>> = Vec::new();
        for _ in 0..column_count {
            let mut temp: Vec<i32> = Vec::new();
            for nums in field_iter
                .next()
                .ok_or("input ended early".to_string())?
                .split(',')
            {
                temp.push(nums.parse().map_err(|e| format!("{:?}", e))?);
            }
            column_cells.push(temp);
        }

        let mut column_colors: Option<Vec<Vec<i32>>> = None;
        if color_count > 1 {
            let mut _column_colors: Vec<Vec<i32>> = Vec::new();
            for _ in 0..column_count {
                let mut temp: Vec<i32> = Vec::new();
                for nums in field_iter
                    .next()
                    .ok_or("input ended early".to_string())?
                    .split(',')
                {
                    temp.push(nums.parse().map_err(|e| format!("{:?}", e))?);
                }
                _column_colors.push(temp);
            }
            column_colors = Some(_column_colors);
        } else {
            field_iter.next();
        }

        let mut row_cells: Vec<Vec<i32>> = Vec::new();
        for _ in 0..row_count {
            let mut temp: Vec<i32> = Vec::new();
            for nums in field_iter
                .next()
                .ok_or("input ended early".to_string())?
                .split(',')
            {
                temp.push(nums.parse().map_err(|e| format!("{:?}", e))?);
            }
            row_cells.push(temp);
        }

        let mut row_colors: Option<Vec<Vec<i32>>> = None;
        if color_count > 1 {
            let mut _row_colors: Vec<Vec<i32>> = Vec::new();
            for _ in 0..row_count {
                let mut temp: Vec<i32> = Vec::new();
                for nums in field_iter
                    .next()
                    .ok_or("input ended early".to_string())?
                    .split(',')
                {
                    temp.push(nums.parse().map_err(|e| format!("{:?}", e))?);
                }
                _row_colors.push(temp);
            }
            row_colors = Some(_row_colors);
        } else {
            field_iter.next();
        }

        Ok(NonogramRecord {
            id,
            author_id,
            title: title.to_owned(),
            author_name: if !author_name.is_empty() {
                Some(author_name.to_owned())
            } else {
                None
            },
            is_adult,
            column_count,
            rows_count: row_count,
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

    for (_i, line) in contents.split("\n").enumerate() {
        // println!("line: {}", i);
        let _nonogram = NonogramRecord::try_from_str(line);

        // println!("{:?}", nonogram);

        // if nonogram.is_ok() {
        //     return Ok(());
        // };
    }

    // let mut input = Input::new(contents.as_str());

    // let mut lexer = Lexer::new(&mut input);

    // let mut parser = Parser::new(&mut input);

    // println!("NonogramRecord: {:?}", parser.parse_one());

    Ok(())
}
