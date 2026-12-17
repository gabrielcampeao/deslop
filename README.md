<div align="center">
  <img src="docs/assets/logo.svg" alt="deslop mark" width="124" height="124" />
  <h1>deslop</h1>
  <p><strong>Find and fix AI slop in prose, code, interfaces and images. One Rust binary, zero dependencies.</strong></p>
  <p>
    <a href="CHANGELOG.md"><img src="https://img.shields.io/badge/release-v1.2.0-0969da?style=flat" alt="Release v1.2.0" /></a>
    <a href="Cargo.toml"><img src="https://img.shields.io/badge/rust-1.82%2B-0969da?style=flat" alt="Rust 1.82 or newer" /></a>
    <a href="Cargo.toml"><img src="https://img.shields.io/badge/runtime%20dependencies-0-2da44e?style=flat" alt="Zero runtime dependencies" /></a>
    <a href="tests"><img src="https://img.shields.io/badge/tests-84-2da44e?style=flat" alt="84 tests" /></a>
    <a href="Cargo.toml"><img src="https://img.shields.io/badge/clippy-pedantic-0969da?style=flat" alt="clippy pedantic" /></a>
    <a href="Cargo.toml"><img src="https://img.shields.io/badge/unsafe-forbidden-1f2328?style=flat" alt="unsafe forbidden" /></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-1f2328?style=flat" alt="MIT license" /></a>
  </p>
  <p>
    <a href="#quick-start">Quick start</a> ·
    <a href="#commands">Commands</a> ·
    <a href="#what-it-detects">Detection</a> ·
    <a href="#continuous-integration">CI</a> ·
    <a href="#working-with-ai-assistants">Assistants</a> ·
    <a href="docs/guide">Guide</a> ·
    <a href="docs/papers.md">Research</a> ·
    <a href="docs/how_it_works.md">Internals</a> ·
    <a href="CHANGELOG.md">Changelog</a>
  </p>
</div>

<br />

## Overview

Language models leave the same habits behind in every medium: stock vocabulary and flattery in prose, comments and stubs in code, indigo gradients and glass cards in landing pages, glow and editor metadata in images. `deslop` finds those habits, explains each finding, and rewrites or strips what can be fixed mechanically.

The project has two parts:

* **The tool** in `src/`. It checks Markdown and plain text, source code in Rust, TypeScript, Python, shell and a dozen more languages, HTML, CSS, JSX, TSX, Vue and Svelte interfaces, SVG files, and PNG or JPEG images. Every rule is a plain table or a small state machine you can read in one sitting.
* **The guide** in [docs/guide](docs/guide). Eight chapters on what slop is, why models produce it, and how to prevent and monitor it, with a source for every claim.

`deslop` does not guess who wrote a text. Authorship detectors fail under paraphrase and penalize non native writers. The tool points only at patterns that make text, code or design worse no matter who produced them.

The repository follows its own rules: the source has no comments, the docs pass `deslop check`, and the images carry no metadata. `scripts/ci-local.sh` proves all three on every run.

## Quick start

Requires Rust 1.82 or newer.

```bash
git clone https://github.com/gabrielcampeao/deslop.git
cd deslop
cargo install --path .
```

```bash
deslop check README.md docs src
deslop humanize --write draft.md
deslop strip images
```

Example session:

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

## Commands

| Command | Effect | Exit code |
| --- | --- | --- |
| `deslop check <path>...` | Report findings as `path:line:column category "snippet" advice` | 0 clean, 1 findings, 2 error |
| `deslop check --json <path>...` | One JSON object per finding, no summary line | 0 clean, 1 findings, 2 error |
| `deslop humanize <path>` | Print the rewritten prose | 0, or 2 on error |
| `deslop humanize --write <path>` | Rewrite the file in place | 0, or 2 on error |
| `deslop humanize -` | Read stdin, write stdout | 0, or 2 on error |
| `deslop strip <path>...` | Remove metadata from SVG, PNG and JPEG in place | 0, or 2 on error |
| `deslop help` | Show usage | 0 |
| `deslop version` | Show the version | 0 |

### File routing

| Extension | Checked as |
| --- | --- |
| `.md` `.markdown` `.txt` `.rst` | Prose |
| `.rs` `.ts` `.js` `.py` `.sh` and other source files | Code |
| `.html` `.htm` `.vue` `.svelte`, plus the UI side of `.css` `.jsx` `.tsx` | Interface |
| `.svg` | Vector image |
| `.png` `.jpg` `.jpeg` | Raster image |

Directories are walked recursively. `.git`, `target` and `node_modules` are skipped.

### JSON output

`check --json` prints one object per line with the fields `path`, `line`, `column`, `category`, `snippet` and `advice`:

```json
{"path":"notes.md","line":1,"column":20,"category":"stock_phrase","snippet":"delve into","advice":"write \"explore\""}
```

Control, C1 and bidi characters in snippets are escaped in both the text and the JSON output, so a hostile file cannot rewrite the terminal or break a log parser.

### What `humanize` changes

* Swaps stock words for plain ones and keeps the original case.
* Deletes filler, flattery and hedging, then repairs the comma and the capital letter the deletion leaves behind.
* Normalizes dashes, curly quotes, the single character ellipsis and hidden characters.
* Never touches inline code, fenced code, URLs, links, tags, indentation or line endings.
* Is idempotent: running it twice gives the same result as running it once.

## What it detects

![AI slop taxonomy](docs/assets/taxonomy.svg)

### Prose

| Category | Example | Fix by `humanize` |
| --- | --- | --- |
| `stock_phrase` | `leverage`, `tapestry`, `pivotal`, `delve into` | `use`, `mix`, `key`, `explore` |
| `filler` | `it's important to note that` | Deleted, next word capitalized |
| `sycophancy` | `Great question!`, `I hope this helps` | Deleted |
| `hedging` | `arguably` | Deleted |
| `punctuation` | U+2014, U+2013, curly quotes, U+2026, `state-of-the-art` | Comma, `to`, straight quotes, three periods, split words |
| `invisible_char` | U+200B, U+202F, Unicode tag characters such as U+E0041 | Removed |
| `emoji` | Rockets and check marks used as bullets | Removed |

### Code

| Category | Example | Action |
| --- | --- | --- |
| `comment` | Line, block and doc comments | Reported |
| `unfinished` | Unfinished markers, sample keys, lorem ipsum | Reported |
| `stub` | `todo!()`, `unimplemented!()`, Python `pass` bodies | Reported |

A lexer per language family keeps strings such as `"http://x"` and raw strings from counting as comments.

### Interfaces

| Category | Example |
| --- | --- |
| `palette` | Purple and indigo classes and hex colors |
| `gradient` | `linear-gradient`, `bg-gradient-to-r`, `bg-clip-text` |
| `glow` | Blur and drop shadow used as decoration |
| `shadow` | `box-shadow` stacks, `shadow-2xl`, inner shadows |
| `glass` | `backdrop-blur`, `bg-white/10` |
| `nesting` | A bordered or shadowed card inside another card |
| `radius` | `rounded-2xl`, `rounded-3xl` |
| `motion` | `animate-pulse`, `hover:scale-105`, `transition-all` |
| `font` | Inter, Roboto, Poppins, Arial, Montserrat, Open Sans |
| `layout` | More than six centered blocks, more than four oversized gaps |
| `icons` | More than eight stock icon references |
| `generic_copy` | `supercharge`, `all-in-one`, `blazing fast`, greeting headers, status filler |
| `unsafe_default` | A role picker whose default or checked choice is admin, owner or superuser |

All interface findings are reported. None are rewritten, because a design fix needs a decision.

### Images

| Category | Example | Action |
| --- | --- | --- |
| `glow` | SVG blur, drop shadow and gradient filters | Reported |
| `palette` | More than five hex colors in one SVG | Reported |
| `metadata` | SVG editor namespaces and `<metadata>`, PNG text and EXIF chunks, JPEG EXIF, XMP, IPTC and comment segments | Removed by `strip` |

### Landing page example

![Generated landing page anatomy](docs/assets/landing_anatomy.svg)

[examples/landing_slop.html](examples/landing_slop.html) is built the way an unguided model builds a landing page. [examples/landing_clean.html](examples/landing_clean.html) sells the same product with the same amount of markup. Both reports are real output stored in [examples/reports](examples/reports).

| Category | Findings in the slop page |
| --- | --- |
| `radius` | 9 |
| `generic_copy` | 9 |
| `palette` | 8 |
| `shadow` | 7 |
| `motion` | 6 |
| `emoji` | 6 |
| `nesting` | 5 |
| `glass` | 5 |
| `gradient` | 4 |
| `glow` | 4 |
| `layout` | 2 |
| `font` | 1 |
| **Total** | **66** (clean page: 0) |

## Continuous integration

`deslop check` exits with 1 when it finds anything, so it works as a merge gate with no extra configuration:

```bash
cargo install --git https://github.com/gabrielcampeao/deslop.git
deslop check docs src README.md
```

Use `--json` when another program reads the result, such as a review bot, an agent or a dashboard.

## Working with AI assistants

Run `deslop` at the end of the loop, not the start:

1. Let the assistant write.
2. Run `deslop humanize --write` on prose and `deslop check` on everything.
3. Read what is left. Findings in code mean unfinished work, not style.
4. Gate merges on `deslop check` returning 0.

For interface work, load the agent skill in [skills/deslop/SKILL.md](skills/deslop/SKILL.md). It makes the assistant write a brief before generating, follow a screen contract, and run `deslop check` afterwards.

In a small test with the same CRM prompt, two runs per arm and one model:

| Arm | Findings | Structure |
| --- | --- | --- |
| No skill, no checker | 49 and 34 | Generated look kept |
| Checker only | 0 | Kept win rate cards and an invite form that offered Admin and defaulted to Sales rep |
| Skill and checker | 0 | Dropped the metric cards from the home screen, defaulted invites to the lowest role, offered no admin option |

The checker removes the visual tells; the skill changes the structure. Two runs per arm is an anecdote, not a benchmark.

A rule worth pasting into an assistant's instructions: no comments in code, no unfinished markers, no em dashes, no hyphen chains, no emoji, no flattery, plain words over fancy ones, and every image flat with metadata stripped.

## The guide

| Chapter | Covers |
| --- | --- |
| [1. What slop is](docs/guide/01_what_slop_is.md) | Definition, why models converge on the same output, why it matters beyond taste |
| [2. Text](docs/guide/02_text.md) | Vocabulary, filler, sycophancy, typography, rhythm, how to write without them |
| [3. Code](docs/guide/03_code.md) | Comments, stubs, duplication, fake tests, Pearce, Perry, DORA, GitClear, METR |
| [4. Agents and harnesses](docs/guide/04_agents_and_harnesses.md) | Reward hacking, false completion, judge bias, context rot, benchmark illusions, controls |
| [5. UI and landing pages](docs/guide/05_ui_and_landing_pages.md) | The generated landing page tell by tell, why it happens, how to brief, a checklist |
| [6. Images](docs/guide/06_images.md) | Visual tells, hidden metadata, rules for diagrams |
| [7. Prevention](docs/guide/07_prevention.md) | Specs, examples, negative constraints, prompt snippets for prose, code and UI |
| [8. Steering and monitoring](docs/guide/08_steering_and_monitoring.md) | Checkpoints, mutation score, property tests, held out evals, trajectory monitors |

## Research behind the rules

![Papers timeline](docs/assets/papers_timeline.svg)

Every rule traces back to published work. [docs/papers.md](docs/papers.md) has the full table with arXiv ids, the module each paper shaped, and a short history of the subject.

| Topic | Work |
| --- | --- |
| Slop as a subject | Shaib et al. 2025 (`2509.19163`), Kommers et al. (`2601.06060`), SlopBench (`2609.33905`), SciSlopBench (`2610.00531`) |
| Vocabulary | Kobak et al. 2024 (`2406.07016`), Liang et al. 2024 (`2403.07183`, `2404.01268`), Shen and Wang 2026 on peer reviews (`2602.00319`) |
| Tone | Sharma et al. 2023 on sycophancy (`2310.13548`), Wei et al. 2023 (`2308.03958`) |
| Facts | Ji et al. 2022 (`2202.03629`), SelfCheckGPT (`2303.08896`), FActScore (`2305.14251`), package hallucination (`2406.10279`) |
| Code | Pearce et al. 2021 (`2108.09293`), Perry et al. 2022 (`2211.03622`), Baltes, Cheong and Treude 2026 (`2603.27249`) |
| Agents | METR on reward hacking, specification gaming (Krakovna et al. 2020), judge bias (`2306.05685`), self correction limits (`2310.01798`), lost in the middle (`2307.03172`), sycophancy to subterfuge (`2406.10162`), chain of thought monitoring (`2503.11926`), `SWE-bench` patch validity (`2503.15223`) |
| Delivery | METR developer study (`2507.09089`), DORA 2024 and 2025, GitClear 2025 |
| Detection limits | Watermarks (`2301.10226`), DetectGPT (`2301.11305`), paraphrase attacks (`2303.11156`), detector bias against non native writers (`2304.02819`), Miklian and Katsos 2026 (`2606.12073`) |
| Collapse and homogenization | Shumailov et al. (`2305.17493`), Alemohammad et al. (`2307.01850`), Gerstgrasser et al. (`2404.01413`), Kirk et al. (`2310.06452`), Padmakumar and He (`2309.05196`), Doshi and Hauser 2024 |
| Media | Wu et al. 2026 on generated music in streaming (`2606.18052`) |

## Architecture

![deslop pipeline](docs/assets/architecture.svg)

| Stage | Responsibility | Module |
| --- | --- | --- |
| 1. Routing | Pick a checker from the extension, walk folders, skip `.git` `target` `node_modules` | `src/main.rs` |
| 2. Segmenting | Split prose from inline and fenced code | `src/markdown.rs` |
| 3. Prose check | Characters, then lexicon matches with word boundaries, longest match first | `src/text.rs`, `src/lexicon.rs` |
| 4. Rewrite | Normalize characters, replace or delete phrases, tidy spacing and case | `src/humanize.rs` |
| 5. Code check | Five state lexer, marker and stub scan | `src/code.rs` |
| 6. Interfaces | Rule table, purple hue test, tag stack for nested cards, role default scan, page level totals | `src/ui.rs` |
| 7. Images | SVG lint and strip, PNG and JPEG block level metadata removal | `src/svg.rs`, `src/image.rs` |
| 8. Output | Findings, categories, text and JSON rendering with control character escaping | `src/finding.rs`, `src/main.rs` |

Design choices and their trade offs are in [docs/how_it_works.md](docs/how_it_works.md).

## Quality gates

```bash
bash scripts/ci-local.sh
```

| Gate | Command |
| --- | --- |
| Format | `cargo fmt --check` |
| Lint | `cargo clippy --all-targets -- -D warnings` with `pedantic`, `unwrap_used`, `expect_used`, `panic` |
| Tests | `cargo test`, 84 tests over prose, rewrite, code lexer, interfaces, SVG, PNG, JPEG and the CLI |
| Self check | `deslop check` on source, tests, scripts, docs, the clean example and the top level Markdown files must return 0 |

## Repository layout

| Path | Contents |
| --- | --- |
| `src/` | Library modules and the CLI |
| `tests/` | Integration tests, one file per module plus the CLI |
| `docs/guide/` | Eight chapter study guide |
| `docs/papers.md` | Annotated bibliography mapped to modules, with a short history |
| `docs/how_it_works.md` | Internals and design choices |
| `docs/topics.md` | Guide index |
| `docs/assets/` | Flat SVG diagrams, no metadata |
| `examples/` | Slop and clean samples for text, code and landing pages, with real reports |
| `skills/deslop/` | Agent skill: brief, screen contract, check loop |
| `scripts/ci-local.sh` | Local quality gate |

## Contributing and security

Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request. New lexicon entries need a published source, and every change must pass `scripts/ci-local.sh`. Report vulnerabilities as described in [SECURITY.md](SECURITY.md).

## License

MIT. See [LICENSE](LICENSE).
