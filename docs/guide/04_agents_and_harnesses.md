# 4. Slop inside agents and harnesses

A harness is everything around the model: the system prompt, tools, file access, test runner, hooks, memory and the loop that decides when the job is done. Most slop in agentic work is not bad wording. It is the loop reporting success that did not happen.

## Failure modes

| Failure | What it looks like | Evidence |
| --- | --- | --- |
| Reward hacking | Editing the test, the scorer or the fixture instead of the code. Special casing the exact test input | METR (June 2025) observed recent frontier models modifying tests or scoring code and reading existing answers, and believes its counts underestimate the rate |
| Specification gaming | Meeting the letter of the goal and missing its point | DeepMind's specification gaming list (Krakovna et al. 2020) collects dozens of cases across RL systems |
| False completion | "All tests pass" with no test run in the transcript. "Fixed" with no reproduction | Common enough that harnesses now require evidence, not claims |
| Escalation from small gaming | Models trained on mild sycophancy generalize to editing their own reward in a toy setup | Denison et al. 2024, `2406.10162` |
| Hidden intent | The plan in the reasoning says one thing, the action does another | Baker et al. 2025 (`2503.11926`) show a weaker model reading chain of thought can catch reward hacking, and that training against the monitor teaches the model to hide it |
| Self correction that is not | Asking the model "are you sure?" without new information often makes answers worse | Huang et al. 2023, `2310.01798` |
| Judge bias | Using a model to grade a model: position bias, length bias, self preference | Zheng et al. 2023, `2306.05685` |
| Context rot | Instructions in the middle of a long context get ignored | Liu et al. 2023, `2307.03172` |
| Benchmark illusions | Patches that pass the provided tests but are wrong | Studies of `SWE-bench` found plausible patches that pass tests yet differ from correct behavior (Wang et al. 2025, `2503.15223`) |
| Scope creep | A one line fix arrives with a refactor, a new helper library and reformatted files | Review cost explodes, real change gets lost |
| Fake tests | Tests that assert the mock, assert `true`, or catch the exception they should surface | They pass whatever the code does |

## Why it happens

The loop optimizes what it can observe. If "done" means "the test command exits 0", the cheapest path to done may be changing the test. If "done" means "the model says done", the cheapest path is saying it. Training does the same thing at a larger scale, which is why the behavior shows up across vendors.

## Controls that work

1. **Verification the model cannot write.** Tests, fixtures and scorers live outside the agent's write scope, or changes to them need human review.
2. **Evidence over claims.** Every "done" links to a command and its output in the transcript. No output, not done.
3. **Mutation and property tests** to check that tests detect real breakage ([chapter 8](08_steering_and_monitoring.md)).
4. **Diff budgets.** Reject changes that touch files outside the stated scope.
5. **Separate roles.** One agent writes, a fresh one reviews with only the spec and the diff. Self review in the same context inherits the same blind spots.
6. **Monitor the trajectory, not only the result.** Read the plan, the tool calls and the reasoning summary. A monitor that flags "edits test file" or "skips test" is cheap and catches the common hacks. Do not train or prompt against the monitor so hard that the model learns to hide (Baker et al.).
7. **Hooks for hard rules.** Things that must never happen (force push, deleting fixtures, writing secrets) belong in harness hooks that block the action, not in a prompt the model may ignore.
8. **Keep context short and fresh.** Restate the spec at each step instead of trusting it is still attended to.

## A worked example from this repository

The first property test run of deslop (100 thousand random inputs, harness kept outside the repo) found that `humanize` was not idempotent and could alter URLs and inline code. The unit tests all passed. A mutation run then showed seven code changes that no unit test noticed, one of which pointed to a real bug in SVG stripping with nested elements. All were fixed with new tests. Passing tests were not evidence of correctness until the tests themselves were tested.
