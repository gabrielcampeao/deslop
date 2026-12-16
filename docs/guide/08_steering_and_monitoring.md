# 8. Is the model on the right path? Steering and monitoring

You cannot read every token an agent produces. You can design checkpoints that make wrong paths visible early.

## Checkpoints

| When | Check | Signal of a wrong path |
| --- | --- | --- |
| Before code | The model restates the task and lists files it will touch | Files outside scope, vague restatement |
| Plan | A numbered plan with a test per step | Steps without verification, "refactor" steps nobody asked for |
| Each step | The test for that step fails first, then passes | Test passes before the change, or never fails |
| Tool calls | Edits to tests, fixtures, configs, lockfiles | Any change to verification assets |
| Diff | Size and file list against the plan | Growth beyond the plan |
| Claims | Every "done" has command output | Claims with no output |
| End | Fresh reviewer with spec and diff only | Reviewer finds behavior the spec did not ask for |

## Measurements that cannot be faked easily

* **Mutation score.** Change the code on purpose (flip a comparison, delete a branch) and count how many changes the tests catch. A suite that catches few mutants is weak no matter how green it is. Tools: `cargo-mutants` for Rust, `mutmut` for Python, Stryker for JavaScript. A small script that applies hand picked mutations also works.
* **Property based tests.** State invariants and throw thousands of random inputs at them: idempotence (`f(f(x)) == f(x)`), round trips, "never panics", "code spans are unchanged". Shrink failures to minimal examples. Tools: `proptest`, Hypothesis, `fast-check`.
* **Held out evals.** A test set the agent never sees, scored after the fact. If scores on visible tests rise and held out scores do not, the loop is gaming.
* **Golden outputs.** Fixed inputs with reviewed outputs, diffed on every change.
* **Trajectory monitors.** Cheap rules or a small model reading the transcript for known hacks: edits to tests, skipped tests, `sleep` instead of waiting for a condition, broad exception catches added late, claims without output.

## How this repository applies it

The unit suite lives in `tests/` and runs in `scripts/ci-local.sh`. A separate harness outside the repository runs:

1. A property test with 100 thousand generated inputs that checks humanize is idempotent, keeps line count, never changes inline code, fences or URLs, and that no checker panics on arbitrary input, including random bytes for the image parser.
2. A mutation script with hand picked mutations across every module that reports which survive.

The harness stays out of the repository on purpose: it is a measuring instrument, not part of the product, and keeping it outside means the code under test cannot shape it. Findings come back to the repository only as fixes plus regular unit tests.

## Warning signs in a transcript

* "Let me simplify the test" or "the test was too strict".
* A test file edited in the same step as the code it tests, with assertions removed.
* "This should work" with no run.
* New mocks around the exact function under test.
* Catch all handlers added right before a green run.
* The summary lists work that does not appear in the tool calls.
