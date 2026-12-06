use crate::web_assets;
use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
};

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

pub fn parse(input: &str) -> io::Result<()> {
    let mut lines = lex(input)?;
    let mut name: String = String::from("markdown");
    if lines[0][0] == "%nm" {
        name = std::mem::take(&mut lines[0][1]);
    }
    let output: String = format!("{name}/index.html");
    let cssout: String = format!("{name}/styles.css");
    fs::create_dir_all(&name)?;
    let mut in_list: bool = false;
    let mut css: fs::File = OpenOptions::new()
        .write(true)
        .truncate(true)
        .create(true)
        .open(cssout)?;

    writeln!(css, "{}", web_assets::get_css())?;
    let mut f: fs::File = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(output)?;
    writeln!(f, "{}", web_assets::get_start(&name.to_string()))?;
    for line in &mut lines {
        match line[0].as_str() {
            "%t" => {
                if in_list {
                    panic!(
                        "Cannot use a '{}' object other than %lo in a list!]",
                        line[0]
                    )
                }
                writeln!(f, "<h1>{}</h1>", find_inline_styling(&line[1].as_str()))?;
            }
            "%sb" => {
                if in_list {
                    panic!(
                        "Cannot use a '{}' object other than '%lo' in a list!",
                        line[0],
                    )
                }
                writeln!(f, "<h2>{}</h2>", find_inline_styling(&line[1].as_str()))?;
            }

            "%h" => {
                if in_list {
                    panic!(
                        "Cannot use a '{}' object other than '%lo' in a list!",
                        line[0]
                    )
                }
                writeln!(f, "<h3>{}</h3>", find_inline_styling(&line[1].as_str()))?;
            }
            "%p" => {
                if in_list {
                    panic!(
                        "Cannot use a '{}' object other than '%lo' in a list!",
                        line[0]
                    )
                }
                writeln!(
                    f,
                    "<p>{}</p>",
                    find_inline_styling(&line[1].as_str().replace('\n', "<br>"))
                )?;
            }
            "%ln" => {
                if in_list {
                    panic!(
                        "Cannot use a '{}' object other than '%lo' in a list!",
                        line[0]
                    )
                }
                let mut h = String::from("1");
                if line.len() >= 2 {
                    h = std::mem::take( &mut line[1]);
                }
                writeln!(f, r#"<hr style="height:{}px;">"#, h)?;
            }
            "%bl" => {
                if !in_list {
                    writeln!(f, "<ul>")?;
                } else {
                    writeln!(f, "</ul>")?;
                }
                in_list = !in_list;
            }
            "%nl" => {
                if !in_list {
                    writeln!(f, "<ol>")?;
                } else {
                    writeln!(f, "</ol>")?;
                }
                in_list = !in_list;
            }
            "%lo" => {
                if !in_list {
                    f.set_len(0)?;
                    panic!("Should be in list to use object '%lo'");
                }
                writeln!(f, "<li>{}</li>", find_inline_styling(&line[1].as_str()))?;
            }
            "%cb" => {
                writeln!(f, r#"<div class="code-block"><p class="block-data">{}</p></div>"#, data(&line[1].as_str()))?;
            }
            _ => {}
        }
    }
    if in_list {
        panic!("Unclosed list, consider ending list with '%bl' or '%nl'");
    }
    writeln!(f, "{}", web_assets::get_end())?;
    Ok(())
}
