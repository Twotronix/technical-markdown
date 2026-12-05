use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
};
use crate::web_assets;

fn bold(text: &str) -> String {
    let mut result = String::new();
    for (i, t) in text.split("%b%").enumerate() {
        if !i % 2 == 0 {
            result.push_str("<b>");
            result.push_str(t);
            result.push_str("</b>");
        } else {
            result.push_str(t);
        }
    }

    result
}

fn italics(text: &str) -> String {
    let mut result = String::new();
    for (i, t) in text.split("%i%").enumerate() {
        if !i % 2 == 0 {
            result.push_str("<i>");
            result.push_str(t);
            result.push_str("</i>");
        } else {
            result.push_str(t);
        }
    }

    result
}

fn data(text: &str) -> String {
    let mut result = String::new();
    for (i, t) in text.split("%ic%").enumerate() {
        if !i % 2 == 0 {
            result.push_str(r#"<span class="data">"#);
            result.push_str(t);
            result.push_str("</span>");
        } else {
            result.push_str(t);
        }
    }

    result
}

fn lex(file: &str) -> io::Result<Vec<Vec<String>>> {
    let contents = fs::read_to_string(file)?;

    let mut lines: Vec<Vec<String>> = Vec::new();
    let mut current_line: Vec<String> = Vec::new();

    let mut word: String = String::new();

    let mut in_quotes: bool = false;

    for c in contents.chars() {
        match c {
            '"' => {
                in_quotes = !in_quotes;

            }
            c if c.is_whitespace() && !in_quotes => {
                if !word.is_empty() {
                    current_line.push(std::mem::take(&mut word));
                }
            }
            ';' if !in_quotes => {
                if !in_quotes && !word.is_empty() {
                    current_line.push(std::mem::take(&mut word));
                } 
                if !current_line.is_empty() {
                    lines.push(std::mem::take(&mut current_line));
                }
            }
            _ => {
                word.push(c);
            }
        }
    }

    if !word.is_empty() {
        current_line.push(std::mem::take(&mut word));
    }
    if !current_line.is_empty() {
        lines.push(std::mem::take(&mut current_line));
    }

    Ok(lines)
}
fn find_inline_styling(text: &str) -> String {
    bold(&italics(&data(text)))
}

pub fn parse(input: &str, out: &str) -> io::Result<()> {
    let mut lines = lex(input)?;
    fs::create_dir_all(out)?;
    let output = format!("{out}/index.html");
    let cssout = format!("{out}/styles.css");
    let mut css = OpenOptions::new()
        .write(true)
        .truncate(true)
        .create(true)
        .open(cssout)?;

    writeln!(css, "{}", web_assets::get_css())?;
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(output)?;
    if lines[0][0] == "%nm" {
        let name = std::mem::take(&mut lines[0][1]);
        writeln!(f, "{}", web_assets::get_start(&name.to_string()))?;
    }

    for line in &lines {
        match line[0].as_str() {
            "%t" => {
                writeln!(f, "<h1>{}</h1>", find_inline_styling(&line[1].as_str()))?;
            }
            "%sb" => writeln!(f, "<h2>{}</h2>", find_inline_styling(&line[1].as_str()))?,
            "%h" => writeln!(f, "<h3>{}</h3>", find_inline_styling(&line[1].as_str()))?,
            "%p" => {
                writeln!(
                    f,
                    "<p>{}</p>",
                    find_inline_styling(&line[1].as_str().replace('\n', "<br>"))
                )?;
            }
            "%ln" => {
                writeln!(f, r#"<hr style="height:{}px;">"#, line[1])?;
            }
            _ => {}
        }
    }
    writeln!(f, "{}", web_assets::get_end())?;
    Ok(())
}