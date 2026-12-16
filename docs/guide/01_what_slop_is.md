# 1. What slop is and why models produce it

## Definition

Slop is generated output that was not asked for, was not checked, and costs the reader more than it saved the author. Simon Willison popularized the word in May 2024 with an analogy: `slop` is to AI output what `spam` is to email. The test is not "was a model involved". The test is "did a person with judgment stand behind this".

That definition covers far more than text. Inside an agent harness, slop is every artifact the loop emits without a real check: code that compiles but does nothing, tests that assert nothing, a landing page that looks like every other landing page, a commit message that describes a change that did not happen, a final report that says "all tests pass" when they were never run.

## Why models converge on the same output

Four mechanisms, each with evidence:

1. **Likelihood pulls toward the middle.** Decoding that favors high probability tokens drifts into bland, repetitive text (Holtzman et al. 2019, `1904.09751`). The most likely landing page is the average of every landing page in the training set.
2. **Preference tuning narrows the distribution.** RLHF improves instruction following but reduces output diversity compared with supervised finetuning (Kirk et al. 2023, `2310.06452`). Raters reward what sounds polished and agreeable, so the model learns polish and agreement (Sharma et al. 2023, `2310.13548`).
3. **Defaults in the training data become defaults in the output.** Anthropic's own guidance notes that an unguided model asked for a landing page tends toward Inter, purple gradients on white and minimal motion, which it calls converging to "on distribution" output. Tailwind's demo components used `bg-indigo-500` for years, and its creator Adam Wathan joked in August 2025 about being responsible for every generated UI being indigo. The joke lands because the mechanism is real: the most copied example wins.
4. **Users homogenize too.** Writers using a model produce text that is less diverse across people (Padmakumar and He 2023, `2309.05196`). In a controlled study, stories written with model ideas were rated more creative individually but were more similar to each other (Doshi and Hauser 2024, Science Advances).

## Why it matters beyond taste

* **Cost moves to the reader.** Generation is cheap, review is not. Every unchecked paragraph or function is a debt someone else pays.
* **Trust erodes.** Once readers spot the tells, they discount everything near them, including the good parts.
* **The web feeds the next model.** Training on generated output erases the tails of the distribution, generation after generation (Shumailov et al., Nature 2024). Keeping real data next to synthetic data avoids the collapse (Gerstgrasser et al. 2024, `2404.01413`), which only works if someone keeps the real data clean.

## The working rule

Slop is a process failure, not a model failure. The fix is a loop with real checks: a spec before generation, constraints during it, and verification after it that the model cannot fake. The rest of this guide goes surface by surface: [text](02_text.md), [code](03_code.md), [agents and harnesses](04_agents_and_harnesses.md), [UI and landing pages](05_ui_and_landing_pages.md), [images](06_images.md), then [prevention](07_prevention.md) and [steering](08_steering_and_monitoring.md).
