# Changelog

## 0.2.0 — 2026-11-29

`trailmark relevance <id>` says how connected a record still is. It prints four named signals with their points: the record's own recent touch, recent records that cite it, recent commits that name it, and live neighbours, then the score and the verdict. `trailmark sunset` sorts the items and open items into clear, borderline and keep. It is a dry run unless you pass `--apply --by <id>`, and `--apply` archives the clear group only. Without git signals (no `git`, or a root that is not the top of its work tree) more records look clear, so the dry run warns and `--apply` refuses with exit 7 unless `--without-git` is passed. Time alone never archives: a record is clear only when at least one neighbour finished after it was written, none is unfinished or archived, nothing recent touched or named it, and no guard holds it. A live neighbour always keeps a record. `docs/SUNSET.md` explains the model.

`archived` is a new status of items and open items. An archived record keeps its file and text, names its old status in `archived_from`, and carries its evidence in a `## Sunset` part, which `check` requires. It leaves the open index and the item queue, `show` prints it, and `find` reaches it with `--archived` or `--status archived`. A new record that names it in a link field, a `link` on either side, a field `close` writes, or a `set` brings it back to the status it had, and the write says so on stderr. A mention in a record's text (a report listing what a sweep archived, a finding) leaves it archived, and the write says which `link` or `set` would bring it back. `set <id> status=archived --why "…"` archives by hand. `set <id> status=done --rest "…"` marks an item done and writes the part not done as `<id>.2`, archived and linked both ways. `check` warns with a new code, C25, when a record written after an archive names the archived one in a field and did not bring it back, and names the `set` that does. C15 keeps its one meaning, a citation of a retired or superseded record.

`[sunset]` in `trail.toml` sets the window, the points, the candidate, live and unfinished statuses, the fields that name a record's origin, and the guards. Every key has a default. A loop or review running in another worktree is now found by the configured `[ids]` prefixes; before, only `LOOP-` and `REV-` were read.

`command = "<name>"` in `trail.toml` says what the project runs the binary by. Help, refusals, the indexes, the bundles, the text written into records (a revive note, a `## Sunset` part) and the hook scripts `adapter install` copies then spell that command; the indexes and bundles start `<!-- <name>:generated` and `<!-- <name>:context`. The version line still says `trailmark`. Without the key, nothing changes.

`check` and every write are faster on a large store. The id scheme is shared instead of copied for each id read, and the citation pattern is built once per scheme: `check` of a store of 4,000 records went from 11 s to under 5 s. A write checks the store before it only when the store after it has an error, which halves the time of `set`, `link` and `tag` on a clean store.

`find` prints each hit's status after its type, and for an open item its severity and owner: `OPEN-0001  open  open low author  2026-04-02  app  …`. `--format json` carries `status`, `severity` and `owner`. A script that split a text line on its columns reads the date one column later; the id stays the first.

`link <id> trail.toml --rel links` links a file at the repository root. A path without a slash was refused as a malformed id; a word with an extension that is no id and names a root file is now that file, and `check` reports it when it is gone.

A deploy's `target: phone` is read as `target: mobile`: it needs the same fields, and it takes the mobile place in the deploys index and in the one-live-deploy-per-target check. A store written before the name `mobile` checks clean.

Upgrading from 0.1.3:

- A script that read `find`'s text by column position reads the date, areas and title one column later. JSON keeps every key it had.
- A `trail.toml` without `[sunset]` works as before. Nothing is archived until someone runs `trailmark sunset --apply` or sets `status=archived`.
- Records written before keep validating. `archived_from` is a new known field, and `archived` a new status.
- The default guards hold an open item with `owner: author` or `severity: high`, and an item that is `waiting`. Set `guard_fields = []` to drop the field guards, or add `guard_words` in your project's language.
- An older trailmark refuses `[sunset]` and `command` as unknown keys (exit 4), and its `check` reports an archived record as an error (C02). Upgrade every checkout before the first archive lands.

## 0.1.3 — 2026-11-06 (never published; its changes ship in 0.2.0)

The README now says how this is meant to work: search cannot be relied on to find a rule, so a rule reaches an agent at the line it protects. `docs/START.md`, the `AGENTS.md` block, and the skill teach the same loop: `why` before changing a cited line, `find` before adding a rule, and the printed id cited at the line it protects, or in the test that enforces it. The measurement is unchanged. The block is 1,325 bytes, it was 1,341.

`trailmark check` names the live rules no code cites, as one warning with a count and the first five ids (C24). It never fails the check, not even with `--strict`. A rule in an area with `paths = []` is meant to stand uncited, and so is one a waiver names. When files match and none cites an id, C23 now says to cite one.

`trailmark add` of a rule or a decision warns on stderr when it reads like a live one, with ids and titles. It replaces the "shares words" line on stdout, which needed four long shared words in a shared area and missed a copy of a short rule. The record is still written, nothing is refused, and no flag was added. `add` of a rule also says on stderr to cite the new id at the line it protects, unless `check` would not ask for one. It compares words, so a rule said in other words is not found, and most rewordings of a long rule are missed. `eval/lookalike_eval.py` measures both on invented rules.

`trailmark init` now includes `tests/**`, `test/**`, and `spec/**` in `[code]`, and leaves `**/fixtures/**`, `**/testdata/**`, and `**/__snapshots__/**` out, because an id-shaped word in sample data is a dead citation (C10). A loop's `learned` list no longer draws C15 for a rule retired later, so retiring a repeat ends clean. `examples/bakery` cites every rule that protects a line, and enforces one with a test.

`trailmark find` now reaches a rule by a word `trailmark tag` gave it. Finding `trail.toml` by walking up never worked: from any subdirectory every command exited 4. It works now, and `why` takes a path from where you stand as well as the one `check` printed. `why <file>:<line>` on a line with no citation names what the file does cite, and it reads a file that is not UTF-8, as `check` does. `add --format json` gives the record's own path; for a rule it gave the loop's.

Upgrading from 0.1.2:

- A script that read the "shares words" line from stdout of `add` has to read stderr. `add` of a rule now usually prints on stderr, in every format, so a script that treats any stderr as failure needs a look. Stdout and the exit code are as they were.
- `check` can print a warning it did not print before (C24). It does not change the exit code, with or without `--strict`.
- An existing `trail.toml` is not touched. To scan tests, add your test folders to `[code] include` yourself, and the sample-data folders to `exclude`.
- With `commit_index = true`, `check` fails with C08 until you run `trailmark index` once, because the generated start text changed.
- The new agent instructions do not reach an installed copy. `trailmark adapter install claude-code --force` replaces the skill, and `trailmark adapter install generic` writes the block to paste into `AGENTS.md`.

## 0.1.2 — 2026-11-05

`trailmark check` warns (C23) when no code file matched `[code] include`, or when the files that matched cite no id. A dead id in a folder outside `include` used to pass with only `0 code references` to show for it. `include = []` says a repo has no code to scan, and silences the warning.

A missing figure now says the path is relative to the store, and where it looked. `trailmark init` and the agent instructions show `add rule` with its parts.

README: Five minutes ends at 0 warnings, the commands table runs in order from there, and a test runs both. `why`, `figure`, and `close` examples corrected. The paraphrase comparison now says its denominators differ. Waivers are explained, and a typo that lands on a live id is listed as something `check` does not catch.

## 0.1.1 — 2026-11-04

README badges for the crates.io version, docs.rs, and CI.

## 0.1.0 — 2026-11-04

First release. Records with ids, bundles, `trailmark check`, reservations across worktrees, and harness adapters. The default id scheme is `RULE-N`, `DEC-0001`, `OPEN-0001`. Meaning search is not in this release. The measurements are in the README.
