# AI slop, topic by topic

Slop is model output that nobody asked for, nobody checked, and that costs the reader more time than it saved the writer. This page walks through every family deslop cares about. For each one: what it looks like, why it happens, and what to do about it.

![AI slop taxonomy](assets/taxonomy.svg)

## 1. Stock vocabulary

What it looks like: `delve`, `tapestry`, `testament to`, `leverage`, `seamless`, `pivotal`, `showcase`. One of them is fine. Five in a paragraph is a fingerprint.

Why it happens: preference tuning rewards text that sounds polished, and these words sound polished. Kobak et al. and Liang et al. measured the spike in real papers and peer reviews (see [papers.md](papers.md)).

What deslop does: `check` reports each one with a plain replacement. `humanize` swaps it and keeps the original capitalization.

## 2. Filler and throat clearing

What it looks like: `it's important to note that`, `in conclusion`, `at the end of the day`, `without further ado`.

Why it happens: the model pads to look thorough. The sentence works the same with the phrase deleted.

What deslop does: deletes the phrase, the comma that follows it, and capitalizes the next word when the phrase opened a sentence.

## 3. Sycophancy

What it looks like: `great question`, `certainly!`, `you're absolutely right`, `I hope this helps`.

Why it happens: human raters like being agreed with, so training pushes toward agreement (Sharma et al.). In chat it is noise. In a review or an audit it is worse, because it hides disagreement.

What deslop does: deletes the opener or the closer and leaves the content.

## 4. Hedging

What it looks like: `arguably`, `it could be argued that`, `to some extent`.

Why it happens: the safest answer commits to nothing. Say the claim or drop it.

## 5. Typography tells

What it looks like: the em dash (U+2014) and en dash (U+2013) used as all purpose glue, curly quotes in plain text files, the single character ellipsis (U+2026), and long hyphen chains such as `state-of-the-art`.

What deslop does: an em dash becomes a comma. A dash between two numbers becomes `to`. Curly quotes become straight ones. Hyphen chains between letters split into separate words, with `e-mail` becoming `email`.

## 6. Hidden characters

What it looks like: nothing, which is the problem. Zero width spaces (U+200B), joiners, bidi controls, soft hyphens, odd spaces like U+202F, and Unicode tag characters in the U+E0000 block. Some come from copy and paste out of chat interfaces. Some are used to smuggle instructions.

What deslop does: reports each one by code point and removes it on `humanize`.

## 7. Emoji as structure

What it looks like: a rocket in front of every heading, a check mark before every bullet.

What deslop does: removes emoji from prose.

## 8. Code slop

What it looks like: comments that repeat the next line, unfinished markers left in shipped code, `todo!()` and `unimplemented!()` bodies, Python functions that are only `pass`, sample keys like `your_api_key`, lorem ipsum.

Why it matters: Pearce et al. and Perry et al. found that assistant written code is often insecure and that people trust it more than they should. A stub that compiles is worse than an error, because it ships.

What deslop does: a small lexer per language family tracks strings, raw strings, char literals and lifetimes, so `"http://x"` is never a comment. It reports every comment, marker and stub with line and column. This repository follows the same rule: no comments in its source, checked in CI.

## 9. Image slop

What it looks like: neon glow, soft blur, drop shadows, gradients on everything, a rainbow palette. And invisible metadata: EXIF with camera or GPS data, XMP with the generating tool, editor namespaces in SVG.

What deslop does: `check` flags filters, blurs, shadows and gradients in SVG, and any SVG with more than five distinct hex colors. `strip` removes comments, `<metadata>`, RDF, Inkscape and Sodipodi data from SVG, plus `tEXt`, `zTXt`, `iTXt`, `eXIf` and `tIME` chunks from PNG and APP1 to APP15 (except ICC and Adobe color data) and comments from JPEG. Pixel data is never touched.

## 10. Hallucinated facts

What it looks like: citations that do not exist, wrong numbers stated with confidence, package names that were never published.

What deslop does: nothing automatic. A style checker cannot verify facts. The workflow that works: split the answer into atomic claims (FActScore), sample the model again and drop claims that change between samples (SelfCheckGPT), and check every new dependency against the registry before installing it (Spracklen et al.).

## 11. Model collapse

What it looks like at scale: models trained on the output of earlier models lose the rare cases first, then drift toward a narrow average (Shumailov et al.). The web already carries a lot of machine translated filler (Thompson et al.).

What helps: keep real data in the mix instead of replacing it (Gerstgrasser et al.), and stop publishing unedited output. Every cleaned page is one less sample of slop in the next crawl.

## 12. Detection is not the goal

Detectors are easy to fool by paraphrasing (Sadasivan et al.) and they flag non native writers far more often (Liang et al.). deslop never says who wrote something. It points at patterns that make text worse no matter who typed them.
