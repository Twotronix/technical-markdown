# Technical Markdown
A small, self explanatory markdown language

## v0.5.0

## How to use

Syntax:

**Syntax Rules:**
* Use A `';'` to end statements.
* Use `"Value"` for all text-based values, and no quotes for integers (the only thing needing an integer as of now is `ln 1;`).
* Although no quotes does work if you only have one word, I encourage using quotes to keep the code working as expected.
* All commands start with `%`.
* An element is called a *object*

Objects:

**Structure:**

* **Title** = `%t "title-name";`
* **Subtitle** = `%sb "subtitle-name";`
* **Section Heading** = `%h "subtitle-name";`
* **Paragraph** = `%p "plaintext";`
* **Seperator** = `%ln 2;`

**Inline:**

* **Bold** = `%p "%b% Bold %b%";` (using the %b% tags)
* **Italics** = `%p "%i% Italics %i%";` (using the %i% tags)
* **Inline Code Block** = `%p "%ic% Inline Code %ic%";`

**Lists:**
* **Start/End** use the same tag
* **Numbered Lists** = `%nl;`
* **Bulleted Lists** = `%bl;`
* **All List Items** = `%lo`

## Notes

* The specifier on the object `%ln` is the height in pixels (fallback is 1)


test.tmd:
```
%nm "Test";
%t "%ic%Code%ic% %i%Examples%i%";
%sb "Subtitle";
%h "Section Heading";
%ln 1;
%h "Inline Styles:";
%p "paragraph
%ic%Code%ic%
%b%Bold%b%
%i%italics%i%";
%ln 1;
%h "Bulleted list:";
%bl;
%lo "Hello, World";
%lo "Goodbye, World";
%bl;
%h "Numbered list:";
%nl;
%lo "Number 1";
%lo "Number 2";
%nl;
```
Code Example:

```rust
mod read;
mod web_assets;
fn main() {
    read::parse("test.tmd")
}
```

**Outputs:**

*Test/index.html*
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
<h1><span class="data">Code</span> <i>Examples</i></h1>
<h2>Subtitle</h2>
<h3>Section Heading</h3>
<hr style="height:1px;">
<h3>Inline Styles:</h3>
<p>paragraph
<br><span class="data">Code</span>
<br><b>Bold</b>
<br><i>italics</i></p>
<hr style="height:1px;">
<h3>Bulleted list:</h3>
<ul>
<li>Hello, World</li>
<li>Goodbye, World</li>
</ul>
<h3>Numbered list:</h3>
<ol>
<li>Number 1</li>
<li>Number 2</li>
</ol>
</body>
</html>
```
*Test/styles.css*
```css
* {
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
hr {
    margin-top: 2em;
    background-color: hsla(0, 0%, 0%, 0.3);
    outline: none;
    border: none;
}

```
## Changelogs:
* Folder now creates with the value for the `%nm "name"` tag, rather than the output paremeter
* Numbered lists
* Bulleted lists
## To do
* Create an editor for this language, it will be available at a link once completed.