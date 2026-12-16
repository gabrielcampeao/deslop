# Contributing

1. Run `bash scripts/ci-local.sh` before every commit. It must print `ci-local: success`.
2. No comments in source files. Put the reason in names, tests or `docs/`.
3. No unfinished markers or stub bodies. Ship working code or nothing.
4. New lexicon entries need a source: a paper, a dataset or a measured count. Add it to `docs/papers.md`.
5. Images are flat SVG with five colors or fewer, no filters or gradients, and pass `deslop check`.
6. Commit messages are in English and follow Conventional Commits (`feat`, `fix`, `docs`, `test`, `refactor`, `chore`).
