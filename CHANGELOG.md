# Changelog

## 0.2.0

- `generate` produced only -1; all generators and mutations now use SplitMix64. Sequences differ from 0.1.0.
- `score` returns `Result`; an empty pattern or bad weights have no score (empty used to score high).
- Generators, `Muse::new`, `MutationEngine::new`, `create_and_evolve` and `variants` return `Result`.
- `add_rule` takes two `Ternary` values; a misspelled source used to do nothing.
- `overlay` with a huge offset no longer overflows; `insert_mutate` can append.

## 0.1.0

First release.
