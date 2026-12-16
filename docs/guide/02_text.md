# 2. Text slop

## The tells

| Tell | Examples | Evidence |
| --- | --- | --- |
| Stock vocabulary | `delve`, `showcase`, `underscore`, `meticulous`, `commendable`, `intricate`, `pivotal` | Kobak et al. 2024 (`2406.07016`) counted excess words in PubMed abstracts after 2022. Liang et al. 2024 (`2403.07183`) found the same adjectives spiking in peer reviews |
| Filler openers and closers | `it's important to note that`, `in conclusion`, `I hope this helps` | Padding that survives deletion without loss of meaning |
| Sycophancy | `great question`, `you're absolutely right` | Sharma et al. 2023 (`2310.13548`) |
| Hedging | `arguably`, `to some extent` | Commits to nothing |
| Rule of three | three adjectives, three bullet points, three examples, every time | Rhythm learned from marketing copy |
| Contrast template | "It's not just X, it's Y" | Fake insight by structure |
| Typography | em dash as universal glue, curly quotes in plain text, the single character ellipsis, `state-of-the-art` chains | Visible in raw files and diffs |
| Emoji as structure | a rocket on every heading | Decoration standing in for hierarchy |
| Hidden characters | zero width spaces, bidi controls, tag characters | Copy and paste residue, sometimes injection |
| Uniform rhythm | every paragraph the same length, every list item one sentence | Low burstiness |

## Why the tells are not proof

Detectors fail under paraphrase (Sadasivan et al. 2023, `2303.11156`) and flag non native writers far more often (Liang et al. 2023, `2304.02819`). A human can write `delve`. The point of listing tells is to fix text, never to accuse a person.

## How to write without them

1. Say the claim first. Context after.
2. One idea per sentence. Short sentences.
3. Concrete nouns and numbers over adjectives. "Cuts p99 latency from 900 ms to 120 ms" beats "dramatically improves performance".
4. Delete every sentence that would survive in any other document.
5. Read it aloud. If it sounds like a press release, rewrite it.

## What deslop does here

`deslop check` reports every tell above that can be matched reliably: lexicon, typography, emoji, hidden characters. `deslop humanize` rewrites the mechanical ones. Rhythm, rule of three and contrast templates need a human editor; the tool does not pretend otherwise.

```text
$ deslop humanize -
Certainly! It's important to note that our robust pipeline leverages caching.
Our solid pipeline uses caching.
```
