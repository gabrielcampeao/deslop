# 7. Preventing slop

Prevention beats cleanup. Most slop is the model filling a gap the brief left open.

## Before generation

1. **Write the spec.** Goal, audience, constraints, non goals, and what done looks like. For code: inputs, outputs, errors, invariants. For pages: content, tone, tokens.
2. **Show examples.** One real example of the target style is worth a paragraph of adjectives. Few shot examples steer more reliably than descriptions.
3. **Name the defaults to avoid.** Models respond well to explicit negative constraints for style ("no Inter, no purple, no gradients", "no comments, no placeholders"). Anthropic's frontend guidance reports immediate improvement from exactly this kind of steering.
4. **Fix the tokens and rules in files the model reads every time:** a design file, a style guide, a `CLAUDE.md` or `AGENTS.md` with the hard rules.
5. **Keep tasks small.** One change per request. Large asks invite the average answer.

## During generation

1. **Constrain the output format.** Schemas, templates, word limits, file lists.
2. **Ground in sources.** Retrieval or provided documents for facts, with citations that can be checked.
3. **Ask for uncertainty.** "Say which parts you are not sure about" surfaces guesses that would otherwise read as facts.
4. **Block the irreversible in the harness,** not in the prompt.

## After generation

1. **Mechanical lint:** `deslop check`, compilers, type checkers, linters, formatters.
2. **Real verification:** tests the model did not write or cannot change, run in the transcript.
3. **Tests of the tests:** mutation runs and property based tests.
4. **Human review with a checklist** per surface (text, code, UI, images).
5. **Edit, do not just accept.** Cut a third. Replace adjectives with numbers.

## Prompt snippets that work

For prose:

```text
Write plainly. Lead with the claim. No filler openers or closers, no flattery,
no hedging, no em dashes, no emoji, no rule of three. Prefer numbers and proper
nouns to adjectives. If a sentence could appear in any document, delete it.
```

For code:

```text
No comments, no unfinished markers, no stub bodies, no sample secrets. Smallest
diff that satisfies the spec. No new dependencies without asking. Write the
failing test first, show it failing, then make it pass. Never edit tests to make
them pass. Show the command output for every claim of success.
```

For UI:

```text
Direction: <one line>. Typeface pair: <names>. Accent: <one hex>. Radius: <px>.
No purple or indigo, no gradients, no glow, no blur, no glassmorphism, no emoji,
no nested cards, no shadow stacks, no centered text after the hero, no stock
feature grid. Use the real copy and screenshots provided.
```
