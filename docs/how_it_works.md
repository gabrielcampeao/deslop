# How deslop works

![deslop pipeline](assets/architecture.svg)

## Routing

`src/main.rs` picks a checker from the file extension. Directories are walked recursively and `.git`, `target` and `node_modules` are skipped. Exit code 0 means clean, 1 means findings, 2 means a usage or I/O error.

## Prose

`src/markdown.rs` splits each line into prose and inline code, and tracks fenced blocks. Code is never scanned or rewritten.

`src/text.rs` walks every prose character once for punctuation, hidden characters and emoji, then walks byte offsets against the lexicon. Lowercasing uses `to_ascii_lowercase`, which keeps byte length, so offsets in the lowercase copy are valid in the original. Matches need a word boundary on both sides, so `harnessed` does not match `harness`. When several entries start at the same offset, the longest wins.

`src/humanize.rs` runs three passes per prose segment:

1. Character normalization: quotes, ellipsis, dashes, odd spaces, hidden characters, emoji, hyphen chains.
2. Lexicon replacement with case matching. Deletions also eat the following comma and set a flag that capitalizes the next letter when the deletion opened a sentence or a list item.
3. Tidy: collapse repeated spaces, remove spaces before punctuation, drop a comma that ends up before a period.

Line endings and indentation are preserved byte for byte.

## Code

`src/code.rs` runs a character state machine with five states: code, line comment, block comment, quoted text and Rust raw string. Language families:

| Family | Extensions | Comment syntax | Strings |
| --- | --- | --- | --- |
| Rust | rs | `//` and block | `"..."`, raw strings with any number of `#`, char literals told apart from lifetimes |
| C style | js ts c cpp java go kt swift cs scala dart | `//` and block | double, single and backtick quotes |
| CSS | css scss less | block only | double and single quotes |
| Hash | py rb sh yml toml r pl ps1 | `#` after whitespace, shebang allowed | double, single and triple quotes |

Unfinished markers and stubs are matched line by line with word boundaries. The marker list in the source is built with `concat!` so the tool passes its own check.

## SVG

`src/svg.rs` checks for metadata and glow markers line by line and collects the palette from hex colors, ignoring numeric entities like `&#123;`. `strip` is a small tag scanner that respects quoted attribute values, drops comments and metadata elements with their children, and removes editor attributes and namespaces. Running it twice gives the same output as running it once.

## Interfaces

`src/ui.rs` runs three passes over HTML, Vue, Svelte, and the interface side of CSS, JSX and TSX:

1. A rule table of lowercase needles with word boundaries. Needles that end in `-` or `:` are prefixes, so `bg-gradient-to-` matches every direction.
2. Color checks: Tailwind classes that combine a color prefix (`bg-`, `from-`, `ring-` and others) with the purple family, and six digit hex colors whose hue falls between 235 and 300 degrees with enough saturation to read as purple.
3. A tag stack that marks an element as a card when it has a full border, a ring or a shadow, and reports every card opened inside another card. One sided borders such as `border-b` do not count.

Page level totals then report too many centered blocks, oversized gaps and stock icon references.

## Raster images

`src/image.rs` parses PNG chunks and JPEG segments without decoding pixels. Every length is bounds checked and a truncated or malformed file is an error, never a panic.
