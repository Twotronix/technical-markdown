# Technical Markdown
A small, self explanatory markdown language

## How to use

Syntax:

**Syntax Rules:**
* Use A `';'` to end statements.
* Use `"Value"` for all text-based values.
* Although no quotes does work if you only have one word, I encourage using quotes to keep the code working as expected.
* All commands start with `%`.


**Elements:**

**Title** = `%t "title-name";`
**Subtitle** = `%sb "subtitle-name";`
**Section Heading** = `%h "subtitle-name";`
**Paragraph** = `%p "plaintext";`
**Seperator** = `%ln 2;`

**Inline:**

**Bold** = `%p "%b% Bold %b%";` (using the %b% tags)
**Italics** = `%p "%i% Italics %i%";` (using the %i% tags)
**Inline Code Block** = `%p "%ic% Inline Code %ic%";`

*note: The inline tags **do not** need spaces around them, they are used in this showcase for cosmetic purposes only.*

test.tmd:
```
%nm "Test";
%t "Title" e;
%sb "Subtitle";
%h "Section Heading";
%sb "Inline Styles:";
%p "paragraph
%data%Code%data%
%bld%Bold%bld%
%itc%italics%itc%";
%ln 1;
```
Code Example:

```rust
mod read;
mod web_assets;
fn main() {
    read::parse("test.tmd", "e").expect("Could not find file");
}
```

Outputs:
```html
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Test</title>
    <link rel="stylesheet" href="styles.css">
</head>
<body>
<h1>Title</h1>
<h2>Subtitle</h2>
<h3>Section Heading</h3>
<h2>Inline Styles:</h2>
<p>paragraph
<br>%data%Code%data%
<br>%bld%Bold%bld%
<br>%itc%italics%itc%</p>
<hr style="height:1px;">
</body>
</html>

```

## To do
* Create an editor for this language, it will be available at a link once completed.
* add a few different types of lists, like numbered lists and bulleted lists.