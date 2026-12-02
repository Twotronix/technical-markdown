pub fn get_start(title: &str) -> String {
return format!(r#"
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{}</title>
</head>
<body>"#, title);
}

pub fn get_end() -> &'static str {
return r#"</body>
</html>"#;
}