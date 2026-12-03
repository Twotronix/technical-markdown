use std::{
    fs::{self, OpenOptions}, io::{self, Write}
};
mod web_assets;

fn bold(text: &str) -> String {
    let mut result = String::new();
    for (i, t) in text.split("%bld%").enumerate() {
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
    for (i, t) in text.split("%itc%").enumerate() {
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
    for (i, t) in text.split("%data%").enumerate() {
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
    let mut had_quotes: bool = false;

    for c in contents.chars() {
        match c {
            '"' => {
                if in_quotes {
                    in_quotes = false
                } else {
                    in_quotes = true
                }
                if had_quotes {
                    had_quotes = false
                }
                else {
                    had_quotes = true
                }
            }
            c if c.is_whitespace() && !in_quotes => {
                if !word.is_empty() {
                    current_line.push(std::mem::take(&mut word));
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
                } else {
                    word.push(c);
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
    data(&italics(&bold(text).to_string()).to_string())
}
fn parse(input: &str, out: &str) -> io::Result<()> {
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
                writeln!(f, "<h1>{}</h1>", line[1])?;
            }
            "%sb" => writeln!(f, "<h2>{}</h2>", line[1])?,
            "%sm" => writeln!(f, "<h3>{}</h3>", line[1])?,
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
fn main() {
    parse("test.tmd", "e").expect("Could not find file");
}
