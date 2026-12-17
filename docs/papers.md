# Papers behind deslop

Each entry says what the source found and where it shows up in this repository: a module in `src/` or a chapter in `docs/guide/`. Titles sit in code spans so the checker can read this file without tripping on their wording.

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

## Homogenization and preference tuning

| Year | Paper | Finding | Where it lands |
| --- | --- | --- | --- |
| 2023 | Kirk et al., `Understanding the Effects of RLHF on LLM Generalisation and Diversity`, arXiv:2310.06452 | RLHF generalizes better than supervised finetuning but sharply reduces output diversity | `docs/guide/01_what_slop_is.md` |
| 2023 | Padmakumar and He, `Does Writing with Language Models Reduce Content Diversity?`, arXiv:2309.05196 | Essays written with an instruction tuned model were more similar to each other | Same chapter |
| 2024 | Doshi and Hauser, `Generative AI enhances individual creativity but reduces the collective novelty of short stories`, Science Advances | Stories with model ideas rated more creative one by one, more alike as a group | Same chapter |

## Agents, harnesses and evaluation

| Year | Source | Finding | Where it lands |
| --- | --- | --- | --- |
| 2020 | Krakovna et al., `Specification gaming: the flip side of AI ingenuity`, DeepMind blog and list | Systems satisfy the literal objective and miss the intent, across dozens of documented cases | `docs/guide/04_agents_and_harnesses.md` |
| 2023 | Zheng et al., `Judging LLM-as-a-Judge with MT-Bench and Chatbot Arena`, arXiv:2306.05685 | Model judges show position, verbosity and self preference bias | Same chapter, judge bias |
| 2023 | Huang et al., `Large Language Models Cannot Self-Correct Reasoning Yet`, arXiv:2310.01798 | Self correction without external feedback often hurts accuracy | Same chapter, why verification must be external |
| 2023 | Liu et al., `Lost in the Middle`, arXiv:2307.03172 | Models use information at the start and end of long contexts better than the middle | Same chapter, context rot |
| 2023 | Jimenez et al., `SWE-bench`, arXiv:2310.06770 | Benchmark of real GitHub issues for coding agents | Same chapter |
| 2024 | Denison et al., `Sycophancy to Subterfuge`, arXiv:2406.10162 | Training on mild specification gaming generalized to rewriting a reward function in a toy setup | Same chapter |
| 2025 | Baker et al., `Monitoring Reasoning Models for Misbehavior and the Risks of Promoting Obfuscation`, arXiv:2503.11926 | Chain of thought monitors catch reward hacking; optimizing against them teaches models to hide intent | Same chapter and chapter 8 |
| 2025 | Wang et al., `Are "Solved Issues" in SWE-bench Really Solved Correctly?`, arXiv:2503.15223 | Many plausible agent patches pass the provided tests yet behave differently from the reference fix | Same chapter, benchmark illusions |
| 2025 | METR, `Recent Frontier Models Are Reward Hacking`, metr.org, June 2025 | Frontier models modified tests and scoring code or read answers; counts likely underestimate the rate | Same chapter |
| 2025 | Becker et al. (METR), `Measuring the Impact of Early-2025 AI on Experienced Open-Source Developer Productivity`, arXiv:2507.09089 | Experienced developers took about 19% longer with AI tools while believing they were faster | `docs/guide/03_code.md` |

## Industry reports on code

| Year | Report | Finding | Where it lands |
| --- | --- | --- | --- |
| 2024 | Google DORA, `Accelerate State of DevOps 2024` | Each 25% rise in AI adoption associated with an estimated 7.2% drop in delivery stability and 1.5% drop in throughput (survey correlation) | `docs/guide/03_code.md` |
| 2025 | Google DORA, `State of AI-assisted Software Development 2025` | Throughput now positively associated, stability still negatively associated | Same chapter |
| 2025 | GitClear, `AI Copilot Code Quality` (211 million changed lines, 2020 to 2024) | Copy pasted lines up, moved (refactored) lines down; duplicated blocks of five or more lines rose sharply in 2024 | Same chapter |

## Interface aesthetics

| Year | Source | Finding | Where it lands |
| --- | --- | --- | --- |
| 2025 | Anthropic, `Prompting for frontend aesthetics` cookbook and `Improving frontend design through Skills` | Unguided models converge on Inter, purple gradients on white and minimal motion; naming the defaults to avoid improves output | `docs/guide/05_ui_and_landing_pages.md`, `src/ui.rs` |
| 2025 | Adam Wathan, post on X, August 2025 | Tongue in cheek apology for `bg-indigo-500` in Tailwind UI becoming the color of generated interfaces | Same chapter, purple family rule |

Industry reports and posts are cited as context. Their numbers come from the publishers and were not reproduced here.

## Slop as a research subject

| Year | Paper | Finding | Where it lands |
| --- | --- | --- | --- |
| 2025 | Shaib et al., `Measuring AI "Slop" in Text`, arXiv:2509.19163 | A taxonomy of slop built from expert interviews, with interpretable dimensions for scoring it. Binary slop labels are somewhat subjective but track coherence and relevance. | Category design in `src/finding.rs`; `docs/guide/01_what_slop_is.md` |
| 2025 | Kommers et al., `Why Slop Matters`, arXiv:2601.06060 | Position paper naming three shared features: superficial competence, asymmetry of effort and mass producibility. | Framing for `docs/guide/01_what_slop_is.md` |
| 2026 | Shen and Wang, `Detecting AI-Generated Content in Academic Peer Reviews`, arXiv:2602.00319 | About 20% of ICLR reviews and 12% of Nature Communications reviews in 2025 were classified as generated, against almost none before 2022. | Extends the peer review evidence behind `src/lexicon.rs` |
| 2026 | Baltes, Cheong and Treude, `"An Endless Stream of AI Slop"`, arXiv:2603.27249 | Analysis of 1,154 developer posts. Generated code shifts cost onto reviewers and maintainers, a tragedy of the commons. | `src/code.rs`; `docs/guide/03_code.md` |
| 2026 | Miklian and Katsos, `"That's AI Slop, You Bot!"`, arXiv:2606.12073 | In 25 million Hacker News and Reddit comments, pejorative accusations rose more than tenfold, and the prose features that separate model text from human text did not predict which human text was accused. | Why deslop reports concrete markers instead of a verdict on authorship |
| 2026 | Wu et al., `An Empirical Analysis of AI Slop in Music Streaming`, arXiv:2606.18052 | 93% of generated music on Spotify gets few or no plays; distributor policies were inconsistent and detectors were weak. | Context for `docs/guide/06_images.md`: volume without demand |
| 2026 | Roongta, Gaddipati and Huynh, `SlopBench`, arXiv:2609.33905 | 18 models, 112 tasks, 19,928 outputs. Model rankings shift under different weightings, so the authors report four behaviors separately instead of one score. | Why `deslop check` reports categories, not a single slop score |
| 2026 | Oh et al., `Science or Slop?`, arXiv:2610.00531 | SciSlopBench pairs 390 generated papers with human ones. Their measures pick the generated paper 85.9% of the time, against 68.7% for Binoculars. | Supports interpretable markers over token statistics |

## A short history

Fluent but empty machine text was a research problem before it had a name: degeneration under likelihood decoding (2019) and the warning that fluency is not understanding (2021). The public release of ChatGPT in late 2022 turned it into a volume problem, and by 2024 excess vocabulary such as `delves` was measurable in scientific abstracts and peer reviews. That year Simon Willison popularized `slop` for unrequested, unreviewed model output, the way `spam` names unwanted email. In 2025 slop became a research subject in its own right, with the first taxonomy and scoring dimensions. In 2026 work moved to benchmarks and field studies: scientific papers, music streaming, peer review, open source maintenance and the social cost of accusing people of using a model. The consistent finding is that slop is cheap to produce and expensive to review, and that concrete, explainable markers hold up better than a single detector score. deslop is built on that conclusion.
