# Sample for the reading component

This paragraph has **bold**, *italic*, ***both***, ~~deleted text~~, `inline code`, ==a highlight==, ++an insertion++, H~2~O and x^2^, a [link](https://example.com/docs "Example") and an automatic link https://example.com. Punctuation, the number 2026 and the formula $E = mc^2$ should sit on one baseline.

## Lists and tasks

- The first item is long enough to wrap onto another line, where it lines up with the text of the first line instead of going back below the dot.
  - A second level
    - A third level
- The second item

1. Open the document
2. Change the title
   1. Choose a style
   2. Confirm
3. Save

- [x] A finished task
- [ ] An open task

### Quotes and callouts

> A quote can have several paragraphs.
>
> The second one has `code` and **emphasis**.

> [!NOTE]
> This is a note.

::: warning Careful
Before saving, make sure that no other program has the file open.
:::

## Tables

| Item | Time | Note |
| :--- | ---: | :---: |
| Parse everything | 12 ms | `parse` |
| Add a paragraph | 0.1 ms | **streaming** |
| Draw a frame | 2 ms | visible parts only |

## Code

```rust
/// Pages of the document. An empty one counts as one page.
fn title(pages: usize) -> String {
    let count = pages.max(1);
    format!("{count} pages")
}
```

```mermaid
flowchart LR
  A[Start] --> B{Decide}
```

---

## Formulas and footnotes

Text follows the inline formula $\frac{a}{b} + \sqrt{x}$. One on its own line is centered:

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$

A footnote comes after a sentence[^note] and does not affect the text.

Term
: An explanation of the term.

[^note]: The content of the footnote, which can have a [link](https://example.com).
