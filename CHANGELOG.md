# Changelog

## 0.1.3 — 2026-11-06

The README now says how this is meant to work: search cannot be relied on to find a rule, so a rule reaches an agent at the line it protects. `docs/START.md`, the `AGENTS.md` block, and the skill teach the same loop: `why` before changing a cited line, `find` before adding a rule, and the printed id cited at the line it protects, or in the test that enforces it. The measurement is unchanged. The block is 1,325 bytes, it was 1,341.

`trailmark check` names the live rules no code cites, as one warning with a count and the first five ids (C24). It never fails the check, not even with `--strict`. A rule in an area with `paths = []` is meant to stand uncited, and so is one a waiver names. When files match and none cites an id, C23 now says to cite one.

`trailmark add` of a rule or a decision warns on stderr when it reads like a live one, with ids and titles. It replaces the "shares words" line on stdout, which needed four long shared words in a shared area and missed a copy of a short rule. The record is still written, nothing is refused, and no flag was added. It compares words, so a rule said in other words is not found, and most rewordings of a long rule are missed. `eval/lookalike_eval.py` measures both on invented rules.

`trailmark init` now includes `tests/**` in `[code]`. A loop's `learned` list no longer draws C15 for a rule retired later, so retiring a repeat ends clean. `examples/bakery` cites every rule that protects a line, and enforces one with a test.

## 0.1.2 — 2026-11-05

`trailmark check` warns (C23) when no code file matched `[code] include`, or when the files that matched cite no id. A dead id in a folder outside `include` used to pass with only `0 code references` to show for it. `include = []` says a repo has no code to scan, and silences the warning.

A missing figure now says the path is relative to the store, and where it looked. `trailmark init` and the agent instructions show `add rule` with its parts.

README: Five minutes ends at 0 warnings, the commands table runs in order from there, and a test runs both. `why`, `figure`, and `close` examples corrected. The paraphrase comparison now says its denominators differ. Waivers are explained, and a typo that lands on a live id is listed as something `check` does not catch.

## 0.1.1 — 2026-11-04

README badges for the crates.io version, docs.rs, and CI.

## 0.1.0 — 2026-11-04

First release. Records with ids, bundles, `trailmark check`, reservations across worktrees, and harness adapters. The default id scheme is `RULE-N`, `DEC-0001`, `OPEN-0001`. Meaning search is not in this release. The measurements are in the README.
