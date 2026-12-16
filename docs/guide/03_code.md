# 3. Code slop

## What it looks like

| Pattern | Why it hurts |
| --- | --- |
| Comments that restate the next line | Noise that drifts out of date. Names should carry the meaning |
| Unfinished markers and stub bodies (`todo!()`, `pass`, `raise NotImplementedError`) | Compiles, ships, fails in production |
| Sample secrets and placeholder data (`your_api_key`, lorem ipsum) | Leaks into config and docs |
| Defensive code for cases that cannot happen | Hides real error paths, adds branches nobody tests |
| Duplicated blocks instead of a shared function | GitClear's 2025 report on 211 million changed lines found copy pasted lines rising and moved (refactored) lines falling between 2021 and 2024 |
| New dependencies for trivial work | Attack surface and invented packages (Spracklen et al. 2024, `2406.10279`) |
| Over abstraction: factories, managers, interfaces with one implementation | Shape of enterprise code without the reason for it |
| Tests that test the mock | Pass forever, prove nothing |
| Tests weakened to pass | The assertion is deleted or loosened instead of fixing the code |
| Silent catch blocks and default returns | Errors disappear |

## What the research says

* Pearce et al. 2021 (`2108.09293`): about 40% of Copilot completions in security relevant scenarios were vulnerable.
* Perry et al. 2022 (`2211.03622`): participants with an assistant wrote less secure code and were more confident in it.
* DORA 2024: each 25% increase in AI adoption was associated with an estimated 7.2% drop in delivery stability. The 2025 report found throughput improving but stability still negatively related. Both are correlations from surveys, not causal effects.
* METR 2025 (Becker et al., `2507.09089`): experienced open source developers using early 2025 tools on their own repositories took about 19% longer, while believing they were faster.

The common thread: generated code is cheap to write and expensive to verify, and people underestimate the verification cost.

## How to keep code clean

1. **Spec first.** Inputs, outputs, error cases, and what must not change. A model fills gaps with the average of its training data.
2. **Test first, and check the tests.** Write the failing test before the code. Then break the code on purpose and confirm the test fails. A test that survives the break is fake (see mutation testing in [chapter 8](08_steering_and_monitoring.md)).
3. **Small diffs.** Review effort grows faster than diff size. Reject changes you cannot read in one sitting.
4. **Ban the tells mechanically.** Lint for comments, markers and stubs. This repository runs `deslop check src tests scripts` on every commit.
5. **Audit every new dependency** against the registry before installing it.
6. **No silent fallbacks.** An error you did not plan for should crash in tests, not return a default.

## What deslop does here

`src/code.rs` runs a lexer per language family that understands strings, raw strings, char literals and lifetimes, then reports every comment, unfinished marker and stub with line and column.
