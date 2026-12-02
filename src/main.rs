use std::{fs, io};
mod html_assets;

fn lex(file: &str) -> io::Result<Vec<Vec<String>>> {
    let contents = fs::read_to_string(file)?;

    let mut lines: Vec<Vec<String>> = Vec::new();
    let mut current_line: Vec<String> = Vec::new();

    let mut word: String = String::new();

    let mut in_quotes: bool = false;

    for c in contents.chars() {
        match c {
            '"' => {
                if in_quotes {
                    in_quotes = false
                } else {
                    in_quotes = true
                }
            }
            c if c.is_whitespace() && !in_quotes => {
                if !word.is_empty() {
                    current_line.push(std::mem::take(&mut word));
                    word.clear();
                }
            }
            ';' => {
                if !in_quotes {
                    if !word.is_empty() {
                        current_line.push(std::mem::take(&mut word));
                    }
                    if !current_line.is_empty() {
                        lines.push(std::mem::take(&mut current_line));
                    }
                }
            }
            _ => {
                word.push(c);
            }
        }
    }

    Ok(lines)
}

fn parse(input: &str, output: &str) -> io::Result<()>{
    let i = 0;
    let lines: Result<Vec<Vec<String>>, io::Error> = lex(input);
    let start = html_assets::get_start("test");
    for line in lines? {
        if line.is_empty() {
            continue;
        }
        match line[0].as_str() {
            "e" => {}
            _ => {}
        }
        for word in &line[1..] {

        }
    }
    Ok(())
}
fn main() {
    lex("test").expect("Could not find file");
}
