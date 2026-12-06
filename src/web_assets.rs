pub fn get_start(title: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{}</title>
    <link rel="stylesheet" href="styles.css">
</head>
<body>"#,
        title
    )
}

pub fn get_end() -> &'static str {
    r#"</body>
</html>"#
}

pub fn get_css() -> &'static str {
    r#"* {
    font-family: system-ui, -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, Cantarell, 'Open Sans', 'Helvetica Neue', sans-serif;
    margin: 0em;
}

body {
    padding: 1em;
    padding-left: 3em;
}

h1 {
    margin-top: 0.75em;
    font-size: 3em;
}
h2 {
    margin-top: 0.4em;
    font-size: 2.4em;
}

h3 {
    margin-top: 0.4em;
    font-size: 1.7em;
}

p, li {
    margin-top: 0.75em;
    font-size: 1.25em;
    line-height: 1.5em;
}
.data {
    margin-top: 0.75em;
    font-size: 1.25em;
    background-color: hsl(0, 0%, 95%);
    border-radius: 0.3em;
    padding: 0.1em;
    font-family: monospace;
}
.block-data {
    margin-top: 0.75em;
    font-size: 1.25em;
    background-color: hsl(0, 0%, 95%);
    border-radius: 0.3em;
    padding: 0.1em;
    font-family: monospace;
}
hr {
    margin-top: 2em;
    background-color: hsla(0, 0%, 0%, 0.3);
    outline: none;
    border: none;
}
.code-block {
    margin-top: 3em;
    margin-bottom: 3em;
    width: fit-content;
    background-color: hsl(0, 0%, 95%);
    border-radius: 2em;
    font-family: monospace;
    font-size: 1.3em;

}

.code-block .block-data {
    white-space: pre-wrap;
}
"#
}
