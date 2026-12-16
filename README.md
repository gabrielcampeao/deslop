<div align="center">
  <img src="docs/assets/logo.svg" alt="deslop mark" width="124" height="124" />
  <h1>deslop</h1>
  <p><strong>Find and remove AI slop in prose, source code, SVG and raster images. One Rust binary, zero dependencies.</strong></p>
  <p>
    <a href="Cargo.toml"><img src="https://img.shields.io/badge/release-v1.0.0-0969da?style=flat" alt="Release v1.0.0" /></a>
    <a href="Cargo.toml"><img src="https://img.shields.io/badge/rust-1.82%2B-0969da?style=flat" alt="Rust 1.82 or newer" /></a>
    <a href="Cargo.toml"><img src="https://img.shields.io/badge/runtime%20dependencies-0-2da44e?style=flat" alt="Zero runtime dependencies" /></a>
    <a href="Cargo.toml"><img src="https://img.shields.io/badge/clippy-pedantic-0969da?style=flat" alt="clippy pedantic" /></a>
    <a href="Cargo.toml"><img src="https://img.shields.io/badge/unsafe-forbidden-1f2328?style=flat" alt="unsafe forbidden" /></a>
  </p>
  <p>
    <a href="#5-quick-start">Quickstart</a> ·
    <a href="#1-pipeline">Architecture</a> ·
    <a href="#2-what-counts-as-slop">Taxonomy</a> ·
    <a href="docs/topics.md">Topics</a> ·
    <a href="docs/papers.md">Papers</a> ·
    <a href="docs/how_it_works.md">Internals</a> ·
    <a href="SECURITY.md">Security</a> ·
    <a href="CONTRIBUTING.md">Contributing</a>
  </p>
</div>

<br />

`deslop` is a checker and rewriter for the habits language models leave behind. It reads Markdown and plain text, source files in Rust, TypeScript, Python, shell and a dozen more, SVG files, and PNG or JPEG images. Every rule is a plain table or a small state machine you can read in one sitting.

It covers four surfaces:

* **Prose:** stock vocabulary measured in real papers (`delve`, `showcase`, `meticulous`), filler openers, sycophancy, hedging, em and en dashes, hyphen chains, curly quotes, the single character ellipsis, emoji, zero width and bidi characters, and Unicode tag smuggling.
* **Rewrite:** `deslop humanize` swaps stock words for plain ones with matching case, deletes filler and flattery, fixes the comma and capital letter that deletion leaves behind, and never touches inline code, fenced code, indentation or line endings.
* **Code:** comments of every kind, unfinished markers, `todo!()` and `unimplemented!()` bodies, Python `pass` stubs, sample keys and lorem ipsum. A lexer per language family keeps `"http://x"` and raw strings from counting as comments.
* **Images:** glow, blur, shadows, gradients and wide palettes in SVG, plus metadata removal for SVG editor data, PNG text and EXIF chunks, and JPEG EXIF, XMP, IPTC and comment segments.

The repository follows its own rules. Its source has no comments, its docs pass `deslop check`, and its images carry no metadata. `scripts/ci-local.sh` proves all three on every run.

## 1. Pipeline

![deslop pipeline](docs/assets/architecture.svg)

| Stage | Responsibility | Module |
| --- | --- | --- |
| 1. Routing | Pick a checker from the extension, walk folders, skip `.git` `target` `node_modules` | `src/main.rs` |
| 2. Segmenting | Split prose from inline and fenced code | `src/markdown.rs` |
| 3. Prose check | Characters, then lexicon matches with word boundaries, longest match first | `src/text.rs`, `src/lexicon.rs` |
| 4. Rewrite | Normalize characters, replace or delete phrases, tidy spacing and case | `src/humanize.rs` |
| 5. Code check | Five state lexer, marker and stub scan | `src/code.rs` |
| 6. Images | SVG lint and strip, PNG and JPEG block level metadata removal | `src/svg.rs`, `src/image.rs` |

## 2. What counts as slop

![AI slop taxonomy](docs/assets/taxonomy.svg)

| Family | Example | Category | Fix applied by `humanize` or `strip` |
| --- | --- | --- | --- |
| Stock vocabulary | `leverage`, `tapestry`, `pivotal` | `stock_phrase` | `use`, `mix`, `key` |
| Filler | `it's important to note that` | `filler` | deleted, next word capitalized |
| Sycophancy | `great question!`, `I hope this helps` | `sycophancy` | deleted |
| Hedging | `arguably` | `hedging` | deleted |
| Typography | U+2014, U+2013, curly quotes, U+2026, `state-of-the-art` | `punctuation` | comma, `to`, straight quotes, three periods, split words |
| Hidden text | U+200B, U+202F, U+E0041 | `invisible_char` | removed |
| Emoji | rockets and check marks as bullets | `emoji` | removed |
| Code comments | line and block comments | `comment` | reported |
| Unfinished work | markers, sample keys, lorem ipsum | `unfinished` | reported |
| Stubs | `todo!()`, `pass` | `stub` | reported |
| Image metadata | EXIF, XMP, `<metadata>`, editor namespaces | `metadata` | stripped |
| Glow | blur, drop shadow, gradients | `glow` | reported |
| Palette | more than five hex colors in one SVG | `palette` | reported |

The long version, with the reason behind each family, is in [docs/topics.md](docs/topics.md).

## 3. Research behind the rules

![Papers timeline](docs/assets/papers_timeline.svg)

Every rule traces back to published work. [docs/papers.md](docs/papers.md) has the full table with arXiv ids and the module each paper shaped:

* **Vocabulary:** Kobak et al. 2024 (`2406.07016`) and Liang et al. 2024 (`2403.07183`, `2404.01268`) measured which words spiked in papers and peer reviews after 2022.
* **Tone:** Sharma et al. 2023 (`2310.13548`) on sycophancy from preference training, Wei et al. 2023 (`2308.03958`) on reducing it.
* **Facts:** Ji et al. 2022 (`2202.03629`), SelfCheckGPT (`2303.08896`), FActScore (`2305.14251`), package hallucination (`2406.10279`).
* **Code:** Pearce et al. 2021 (`2108.09293`) and Perry et al. 2022 (`2211.03622`) on insecure assistant code and misplaced confidence.
* **Detection limits:** watermarks (`2301.10226`), DetectGPT (`2301.11305`), paraphrase attacks (`2303.11156`), detector bias against non native writers (`2304.02819`).
* **Collapse:** Shumailov et al. (`2305.17493`, Nature 2024), Alemohammad et al. (`2307.01850`), Gerstgrasser et al. (`2404.01413`), Thompson et al. (`2401.05749`).
* **Degeneration and framing:** Holtzman et al. 2019 (`1904.09751`), Bender et al. 2021.

deslop does not try to guess who wrote a text. Detectors fail under paraphrase and punish non native writers, so the tool only points at patterns that make text worse whoever typed it.

## 4. Example run

```text
$ deslop check notes.md
notes.md:1:1 sycophancy "Great question!" delete it
notes.md:1:20 stock_phrase "delve into" write "explore"
notes.md:1:34 punctuation "—" use a comma, a period or "to"
notes.md:2:8 punctuation "-" split the hyphenated compound
notes.md:2:11 punctuation "-" split the hyphenated compound
notes.md:2:15 punctuation "-" split the hyphenated compound
notes.md:2:25 invisible_char "U+200B" remove the hidden character
7 findings in 1 file

$ deslop humanize notes.md
We explore it, fast.
A state of the art cache.

$ echo "Certainly! It's important to note that the cache is cold." | deslop humanize -
The cache is cold.

$ deslop strip docs/assets
docs/assets/architecture.svg: already clean
photo.jpg: removed APP1 EXIF or XMP, COM
```

## 5. Quick start

```bash
cargo build --release
./target/release/deslop check README.md docs src
./target/release/deslop humanize --write draft.md
./target/release/deslop strip images
```

| Command | Effect | Exit code |
| --- | --- | --- |
| `deslop check <path>...` | Report findings as `path:line:column category "snippet" advice` | 0 clean, 1 findings, 2 error |
| `deslop humanize <path>` | Print the rewritten prose | 0, or 2 on error |
| `deslop humanize --write <path>` | Rewrite the file in place | 0, or 2 on error |
| `deslop humanize -` | Read stdin, write stdout | 0, or 2 on error |
| `deslop strip <path>...` | Remove metadata from SVG, PNG and JPEG in place | 0, or 2 on error |

## 6. Using it with an AI assistant

Put deslop at the end of the loop, not the start:

1. Let the assistant write.
2. Run `deslop humanize --write` on prose and `deslop check` on everything.
3. Read what is left. Findings in code mean unfinished work, not style.
4. Gate merges on `deslop check` returning 0.

A rule worth pasting into an assistant's instructions: no comments in code, no unfinished markers, no em dashes, no hyphen chains, no emoji, no flattery, plain words over fancy ones, and every image flat with metadata stripped.

## 7. Quality gates

```bash
bash scripts/ci-local.sh
```

| Gate | Command |
| --- | --- |
| Format | `cargo fmt --check` |
| Lint | `cargo clippy --all-targets -- -D warnings` with `pedantic`, `unwrap_used`, `expect_used`, `panic` |
| Tests | `cargo test`, 53 tests over prose, rewrite, code lexer, SVG, PNG, JPEG and the CLI |
| Self check | `deslop check src docs README.md` must return 0 |

## 8. Layout

| Path | Contents |
| --- | --- |
| `src/` | Library modules and the CLI |
| `tests/` | Integration tests, one file per module plus the CLI |
| `docs/topics.md` | Every slop family with causes and fixes |
| `docs/papers.md` | Annotated bibliography mapped to modules |
| `docs/how_it_works.md` | Internals and design choices |
| `docs/assets/` | Flat SVG diagrams, no metadata |
| `scripts/ci-local.sh` | Local quality gate |

## License

MIT. See [LICENSE](LICENSE).
