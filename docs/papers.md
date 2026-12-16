# Papers behind deslop

Each entry says what the paper found and where it shows up in the code. Titles sit in code spans so the checker can read this file without tripping on their wording.

## Text quality and degeneration

| Year | Paper | Finding | Where it lands |
| --- | --- | --- | --- |
| 2019 | Holtzman et al., `The Curious Case of Neural Text Degeneration`, arXiv:1904.09751 | Likelihood driven decoding drifts into bland, repetitive text. Nucleus sampling was the fix they proposed. | `src/lexicon.rs` targets the bland, high probability wording that survives decoding |
| 2021 | Bender, Gebru, `McMillan-Major`, Shmitchell, `On the Dangers of Stochastic Parrots`, FAccT 2021, doi:10.1145/3442188.3445922 | Fluent output is not understanding. Scale amplifies whatever sits in the data. | Framing for the whole project: fluency is cheap, so check the content |
| 2024 | Kobak et al., `Delving into ChatGPT usage in academic writing through excess vocabulary`, arXiv:2406.07016 | Words like `delves`, `showcasing` and `underscores` jumped in PubMed abstracts after 2022. | Those words and their plain swaps are in `src/lexicon.rs` |
| 2024 | Liang et al., `Monitoring AI Modified Content at Scale`, arXiv:2403.07183 | Between 6.5% and 16.9% of peer review text at major AI venues was likely changed by a model. Adjectives like `commendable` and `meticulous` spiked. | Same lexicon, same swaps |
| 2024 | Liang et al., `Mapping the Increasing Use of LLMs in Scientific Papers`, arXiv:2404.01268 | Model edited text rose fastest in computer science papers, up to about 17.5%. | Motivation for running `deslop check` on docs in CI |

## Sycophancy and tone

| Year | Paper | Finding | Where it lands |
| --- | --- | --- | --- |
| 2023 | Sharma et al., `Towards Understanding Sycophancy in Language Models`, arXiv:2310.13548 | Preference training rewards answers that agree with the user, even when the user is wrong. | `Category::Sycophancy` entries such as `you're absolutely right` |
| 2023 | Wei et al., `Simple synthetic data reduces sycophancy in large language models`, arXiv:2308.03958 | A small finetune on synthetic data cuts the habit. | Background for treating flattery as a defect, not a style |

## Hallucination and grounding

| Year | Paper | Finding | Where it lands |
| --- | --- | --- | --- |
| 2022 | Ji et al., `Survey of Hallucination in Natural Language Generation`, arXiv:2202.03629 | Taxonomy of intrinsic and extrinsic hallucination across tasks. | `docs/topics.md`, section on facts |
| 2023 | Zhang et al., `Siren's Song in the AI Ocean`, arXiv:2309.01219 | Survey of hallucination in large models with detection and mitigation methods. | `docs/topics.md` |
| 2023 | Manakul et al., `SelfCheckGPT`, arXiv:2303.08896 | Sample the model several times. Claims that disagree across samples are likely invented. | Suggested workflow in `docs/topics.md` |
| 2023 | Min et al., `FActScore`, arXiv:2305.14251 | Split long answers into atomic facts and score each against a source. | Suggested workflow in `docs/topics.md` |
| 2024 | Spracklen et al., `We Have a Package for You!`, arXiv:2406.10279 | Code models invent package names often enough that attackers can register them. | Reason to read every import an assistant adds |

## Code written with assistants

| Year | Paper | Finding | Where it lands |
| --- | --- | --- | --- |
| 2021 | Pearce et al., `Asleep at the Keyboard?`, arXiv:2108.09293 | About 40% of Copilot completions in security relevant scenarios were vulnerable. | `src/code.rs` flags unfinished markers and stub bodies that hide missing work |
| 2022 | Perry et al., `Do Users Write More Insecure Code with AI Assistants?`, arXiv:2211.03622 | Participants with an assistant wrote less secure code and felt more confident about it. | Same module, plus the comment rule: the code has to explain itself |

## Detection, watermarks and their limits

| Year | Paper | Finding | Where it lands |
| --- | --- | --- | --- |
| 2023 | Kirchenbauer et al., `A Watermark for Large Language Models`, arXiv:2301.10226 | Bias sampling toward a secret green list of tokens, then test for it. | `docs/topics.md`, detection section |
| 2023 | Mitchell et al., `DetectGPT`, arXiv:2301.11305 | Machine text sits near local maxima of the model's log probability. | Same section |
| 2023 | Sadasivan et al., `Can AI Generated Text be Reliably Detected?`, arXiv:2303.11156 | Paraphrasing breaks most detectors and watermarks. | Why deslop fixes style instead of claiming to detect authorship |
| 2023 | Liang et al., `GPT detectors are biased against non native English writers`, arXiv:2304.02819 | Detectors flagged over half of TOEFL essays by human writers as machine made. | Same reason. deslop never labels a person, only patterns |

## Model collapse and the polluted web

| Year | Paper | Finding | Where it lands |
| --- | --- | --- | --- |
| 2023 | Shumailov et al., `The Curse of Recursion`, arXiv:2305.17493, later in Nature 631 (2024) as `AI models collapse when trained on recursively generated data` | Training on model output erases the tails of the distribution, generation after generation. | The case for keeping slop out of anything that might become training data |
| 2023 | Alemohammad et al., `Self Consuming Generative Models Go MAD`, arXiv:2307.01850 | Image models fed their own samples lose quality or diversity unless fresh real data keeps coming in. | `src/svg.rs` and `src/image.rs` keep generated art plain and traceable only by intent |
| 2024 | Gerstgrasser et al., `Is Model Collapse Inevitable?`, arXiv:2404.01413 | Collapse is avoided when synthetic data accumulates next to real data instead of replacing it. | `docs/topics.md`, data section |
| 2024 | Thompson et al., `A Shocking Amount of the Web is Machine Translated`, arXiv:2401.05749 | Much of the multilingual web is low quality machine translation of the same content. | Same section |

## The word itself

Simon Willison popularized `slop` in May 2024 as the name for unrequested, unreviewed model output, the way `spam` names unwanted email. That is the sense used here.
