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
%ic%Code%ic%
%bld%Bold%bld%
%itc%italics%itc%";
%ln 1;
```

## To do
* Create an editor for this language, it will be available at a link once completed.
* add a few different types of lists, like numbered lists and bulleted lists.