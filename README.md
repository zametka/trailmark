# trailmark

[![crates.io](https://img.shields.io/crates/v/trailmark.svg?color=blue)](https://crates.io/crates/trailmark) [![docs.rs](https://img.shields.io/docsrs/trailmark?color=blue)](https://docs.rs/trailmark) ![ci](https://github.com/zametka/trailmark/actions/workflows/ci.yml/badge.svg)

`trailmark` keeps a project's rules, decisions, loop reports, reviews, deploys and facts as small records with ids. Code cites those ids at the lines they protect, and `trailmark why` turns a citation back into the rule. It also prints a bundle of the records that share a task's words, checks the store (`trailmark check`), and can install a read guard so an agent asks `trailmark` instead of opening the store as one file.

It is a record book, a bundle, a checker and a guard. It is not a search engine. Finding one rule from a vaguely worded task does not beat a random draw on specific hits. The numbers are under [What it does not do](#what-it-does-not-do).

Version 0.1.3. License: MIT OR Apache-2.0 (see `LICENSE-MIT` and `LICENSE-APACHE`). Copyright 2026 Konstantin Gorodinskii. Source: https://github.com/zametka/trailmark.

## How this is meant to work

Search cannot be relied on to find a rule, so a rule reaches an agent at the line it protects. The tool is built around that.

1. Something goes wrong and you write the lesson down with `trailmark add rule`. It prints an id, say `RULE-12`.
2. You put that id in a comment at the line the rule protects: `// RULE-12: a gluten-free tray never shares a rack.` If a test can enforce the rule, write the test and cite the id there. A test fails whether or not anyone remembers the rule.
3. `trailmark check` fails on a cited id that does not exist, warns on one that was retired, and warns when a live rule is cited by no code (C24).
4. The next agent to change that line finds the id in the code it is already reading. `trailmark why kitchen/rack.ts:5` says what the id is and where it came from.

Skip the citation and two things go wrong. A rule cited nowhere waits to be found, and the [numbers](#what-it-does-not-do) say it will not be, so nobody meets it. And an agent that never met the rule learns the lesson again and writes the same rule a second time, because it does not remember the last session.

`trailmark add` warns when a new rule reads like a live one, and `trailmark find` shows what is there. Both work on words: they catch a rule repeated in much the same words and miss one said differently. They are the backstop. The citation is the design.

A rule that protects no line, such as "a complaint is answered the same day", goes in an area with `paths = []`. `trailmark init` gives you one, `process`, and `check` does not ask for a citation there.

## Install

```
cargo install trailmark --locked
```

That puts the `trailmark` binary on the cargo bin path. The crates.io name `trail` is already taken by an unrelated crate, and other programs already install a binary named `trail`.

A project that runs it by another name sets `command = "<name>"` in `trail.toml` and installs a link by that name (`ln -s trailmark ~/.cargo/bin/<name>`). Everything trailmark prints or writes then names that command.

The adapters are compiled into the binary. A copied binary still installs them. `TRAIL_ADAPTERS=<dir>` reads a folder instead.

`trailmark` finds `trail.toml` by walking up from the working directory. `--root <dir>` and `TRAIL_ROOT` override that.

## Five minutes

In an empty directory. In a real repository the commands are the same, and the citation goes in your own code:

```
trailmark init
echo "Give the first slice a record." > brief.md
trailmark add loop P1 --title "First slice" --item none --platform docs --part brief=brief.md
echo "A renamed tray code lost a morning's orders." > incident.md
echo "A saved name stays as it is." > rule.md
trailmark add rule --for P1 --title "Names stay stable" --areas app --part incident=incident.md --part rule=rule.md
mkdir -p src
echo "// RULE-1: the tray code stays as saved." > src/orders.js
trailmark check
trailmark adapter install claude-code
```

`trailmark check` ends with `0 errors, 0 warnings, 2 records, 1 code references`.

`trailmark init` writes `trail.toml`, `docs/records/`, and `AGENTS.md` when that file is absent. It does not replace an existing `trail.toml`. The first rule on an empty store is `RULE-1`. The command prints the id. Cite that id at the line the rule protects, as `src/orders.js` does above.

`--part` reads a file and copies its text into the record, so the file can go afterwards. Write every part when you add a record. A part left out is written as `Pending.`, `trailmark check` warns (C12), and a record is not edited after it is added. A loop is the one to finish later: `add loop` takes the brief, and `trailmark close` takes the rest.

In code, `trailmark check` only sees citations in the files `[code] include` names in `trail.toml`, and `trailmark init` sets that to `src/**`, `tests/**`, `test/**`, and `spec/**`. If your code is elsewhere, set it, for example `include = ["lib/**", "app/**"]`. In a monorepo, `include = ["**/src/**", "**/tests/**"]`. When no file matches, or the files that match cite no id, `check` warns (C23). `include = []` says the repo has no code to scan. When some files match and others are missed, nothing tells you: a dead id in a missed file passes, and a rule cited only there counts as uncited.

`check` reads every id-shaped word in those files, comment or not, so sample data fails it: `ITEM-1234` in a test is a dead citation (C10). `trailmark init` leaves `**/fixtures/**`, `**/testdata/**`, and `**/__snapshots__/**` out in `[code] exclude`. Add your own folders there, or a waiver for one line.

When some code cites ids, `check` also names the live rules no code cites, on one line, with a count and the first five ids (C24). `--strict` makes a warning fail the check, except this one: a project can have good reason to leave a rule uncited, so C24 is a list of work and never fails. To gate on it, `trailmark check --format json | grep '"C24"'`. A rule is meant to stand uncited when every area it names has `paths = []`. To move a rule there, edit `areas:` in its file. No command does that, and `check` accepts it. For one rule in a code area, a waiver with `code = "C24"` and `written = "RULE-7"` says the same, and `check` prints it each run.

The line stops at five ids. For all of them, in one area:

```
trailmark find --type rule --area app --limit 100000 | cut -d' ' -f1 | sort > rules.txt
grep -rhoE 'RULE-[0-9]+' src tests | sort -u | comm -23 rules.txt -
```

`trailmark context` prints a bundle, capped around 8,000 tokens (characters / 4). `trailmark show RULE-1` prints one record. `trailmark check` prints findings. A warning does not fail. An error does.

The source repository includes a filled example, a fictional bakery called Oven, in `examples/bakery`. Every rule there that protects a line is cited at that line, `RULE-12` is also enforced by a test, and the rules about people and habits sit in the `process` area, so `check` has no uncited rule to name:

```
git clone https://github.com/zametka/trailmark
cd trailmark/examples/bakery
trailmark context "a gluten-free tin sat under wheat flour"
trailmark show RULE-12
trailmark why kitchen/rack.ts:5
trailmark check
```

## Commands

Five minutes already ran `init`, and a second `init` is refused. The other rows run in order from where it stopped, in the same directory, once these files exist. `close`, `figure`, `set`, and `terms` need them:

```
for part in built verified gates not-verified lessons; do echo "Write what happened here." > $part.md; done
echo "The pass scale reads heavy." > what.md
echo "Replace the scale and weigh a tray." > how.md
mkdir -p docs/records/figures
touch docs/records/figures/scale.png
printf '[[term]]\nname = "tray code"\narea = "app"\nsays = ["renamed field"]\nids = ["RULE-1"]\n' > docs/records/terms.toml
```

| Command | Example |
| --- | --- |
| `init` | `trailmark init` |
| `add` | `trailmark add rule --for P1 --title "Trays are weighed empty" --areas app --part incident=incident.md --part rule=rule.md` |
| `add` | `trailmark add open --for P1 --title "The pass scale reads heavy" --areas app --kind follow-up --severity low --owner author --part what=what.md --part how-to-close=how.md` |
| `show` | `trailmark show RULE-1` |
| `find` | `trailmark find stable --type rule` |
| `context` | `trailmark context "a saved name changed"` |
| `check` | `trailmark check` |
| `index` | `trailmark index` |
| `terms` | `trailmark terms` |
| `close` | `trailmark close P1 --review owed --gates "trailmark check" --part built=built.md --part verified=verified.md --part gates=gates.md --part not-verified=not-verified.md --part lessons=lessons.md` |
| `set` | `trailmark set OPEN-0001 status=closed --why "the scale was replaced" --by LOOP-P1` |
| `relevance` | `trailmark relevance OPEN-0001` |
| `sunset` | `trailmark sunset` |
| `link` | `trailmark link LOOP-P1 RULE-1 --rel missed` |
| `tag` | `trailmark tag RULE-1 --add worktree` |
| `retire` | `trailmark retire RULE-1 --why "superseded"` |
| `figure` | `trailmark figure RULE-1 --add "figures/scale.png \| the pass scale"` |
| `reserve` | `trailmark reserve rule 10 --for LOOP-P1` |
| `why` | `trailmark why src/orders.js:1` |
| `measure` | `trailmark measure` |
| `adapter` | `trailmark adapter install claude-code` |

`close` refuses a loop while any part still says `Pending.`, and names those parts, so each one the loop does not have yet needs its `--part`. A `figure` path is relative to the store, and the file has to be there first. `why` takes `<file>:<line>`, a whole `<file>`, or a commit; for a record, use `trailmark show RULE-1 --links`. A citation usually sits on the comment above the code, so a line with none names what the file does cite. `tag` adds a word `find` and `context` then reach a rule by.

`add` of a rule prints a line on stderr saying to cite the new id at the line it protects, unless `check` would not ask for one (`paths = []`, or `include = []`). `add` of a rule or a decision prints a warning on stderr when it reads like a live one, naming up to three with their titles. It does the same with `--format json`, where stdout stays one object. It writes the record anyway, refuses nothing, and exits 0.

`relevance` prints why a record is kept or could be archived. `sunset` lists what could be archived and writes nothing without `--apply`. Both are under [Relevance and sunset](#relevance-and-sunset).

`trailmark add <type> --help` lists what that type requires. `trailmark help adapter` says what `--force` replaces. A new project starts with `trailmark init` and `trailmark add`.

## Record types

Ids are minted. The defaults:

| Type | Id | What it is |
| --- | --- | --- |
| rule | `RULE-N` | A lesson, with an incident and a rule |
| charter | `CHARTER-N` | Standing text. `CHARTER-1`, pinned, is the non-negotiables |
| decision | `DEC-0001` | A ruling. `basis` is `word`, `silence`, or `ruling` |
| discussion | `DSC-0001` | Remarks |
| open | `OPEN-0001` | Something owed |
| loop | `LOOP-P1` | The report of a piece of work. Reserves 10 rule numbers and 10 open numbers |
| review | `REV-P1` | The review of that loop |
| item | `ITEM-P1` | A queue entry |
| fact | `FACT-slug` | A trap, a tool, a recipe |
| incident | `INC-0001` | Something that went wrong |
| deploy | `DEP-N` | A deploy. Refused unless a person has given the word. `target` is `web`, `mobile` (or `phone`, the same), or `infra` |

`[ids]` in `trail.toml` changes the prefixes. `rule_style = "section"` numbers rules `<prefix>-2.N` instead of `<prefix>-N`. Omitted, the table is the defaults above.

A loop's numbers live in `docs/records/reservations/<id>.toml`, and in a ledger under the git common directory so two worktrees do not take the same block. The ledger is not committed.

`index/` is a local cache. `trailmark index` writes it, with its own `.gitignore`. `commit_index = true` commits the index and `trailmark check` refuses a stale file.

## Relevance and sunset

Items and open items pile up. `trailmark relevance <id>` scores how connected one still is, from four named signals: its own recent touch, recent records that cite it, recent commits that name it, and live neighbours. `trailmark sunset` sorts the items and open items into clear, borderline and keep, and writes nothing. `trailmark sunset --apply --by <id>` archives the clear group only. It refuses when the git signals are absent, because more records then look clear: run it where `trail.toml` is at the top of the git work tree, or pass `--without-git`.

A record is clear when nothing recent touched or named it, nothing around it is unfinished, at least one neighbour finished after it was written, and no guard holds it. Time alone never archives, and a live neighbour always keeps a record. The guards are a status (`waiting`), a field (`owner=author`, `severity=high`), title words, a citation in code, and a rule or decision in force that names the record.

Archived is a status, never a deletion. The record keeps its file, names its old status in `archived_from`, and carries its evidence in a `## Sunset` part. It leaves the open index and the item queue, and `find --archived` reaches it. A new record that names it in a link field, a `link`, or a `set` brings it back to the status it had. A mention in a record's text does not, so a report can list what was archived; the write says how to bring it back. `check` warns (C25) about a field that names it and came by another road, such as a merge. `set ITEM-B1 status=done --rest "<the part not done>"` archives the rest as `ITEM-B1.2`.

`[sunset]` in `trail.toml` sets the window, the points, which statuses are live, and the guards. Without it the defaults apply. [`docs/SUNSET.md`](docs/SUNSET.md) has the model, every key, and its default.

## The read guard, and its limits

`trailmark adapter install claude-code` copies hook scripts into `.claude/hooks/` and a skill into `.claude/skills/trailmark/`. When `.claude/settings.json` is absent, the install writes it, with or without `--force`, so the guard is active. When that file already exists, it is never replaced: the block to merge is printed on stderr and the command exits 0. `--force` replaces the copied hook and skill files. Without `--force`, a copied file that differs is left alone and the command exits 7, having written nothing else.

The guard blocks a whole read of a path in `never_whole`, a text file over 100,000 characters, and a git-history read of a removed document. Other reads of the store are logged. Logging is not blocking. Exit 0 lets the tool run. Exit 2, after the tool, tells the agent which `trailmark` command to use.

The guard is a convenience. It is not a security boundary. A person who can run a shell can read the files.

It now logs three shapes that used to pass unseen: `find <store> | xargs cat`, `find <store> -exec cat`, and `bash -c` / `sh -c` whose script reads a record. Still not logged, and accepted as limits:

- a wrapper other than `bash -c` / `sh -c` (`eval`, `env`, `time`, `nice`, `command`, `/bin/cat`)
- a reader not on the list (`sort`, `diff`, `perl`, `ruby`, `node`, `strings`, `base64`, …)
- a write by `echo`, `printf`, or `tee` into a record
- `grep -f <record>`, or a grep with no path
- a tab where a space was expected, or a command past 4,000 characters
- `TRAIL_ALLOW=brief` anywhere in the command text, including an `echo`
- `git diff <rev> -- <removed document>`, which is neither blocked nor logged

A waiver is an entry in `docs/records/_migration/waivers.toml` that tells `trailmark check` to accept one named finding, and records who accepted it, when, and why. `check` prints every waiver in force.

A waiver matches a citation by path and by the cited text. If the waived citation is deleted and a new citation of the same text is added in that file, the waiver covers the new one. `trailmark check` does not say so.

## Harnesses

| Harness | What you get |
| --- | --- |
| Claude Code | Hooks and a skill, via `trailmark adapter install claude-code`. The hook is what enforces the guard |
| Codex, Gemini CLI, Grok, Cursor, anything else | `AGENTS.md` only. `trailmark init` writes it when the file is absent. Nothing enforces it |

`trailmark adapter install generic` writes the same block to `.trail/agents-block.md` and does not edit `AGENTS.md`.

## What it does not do

These numbers were measured on one private project, over frozen briefs, against a wrong-brief control, a shuffled store, and a random ranker of the same bundle sizes. No query text and no record text from that project is in this repository. They are not a claim about `examples/bakery`.

`python3 -I eval/trail_eval.py synthetic target/release/trailmark --random 40` is a smoke test of that harness against the bakery records. The tasks are written in the records' own words. The margin it prints is the harness running on its own example. It is not a recall claim, and it is not the measurement below.

Specific means: the needed record is in the bundle, and at most one eighth of the wrong briefs also show it. A random ranker scores specific hits, because a bundle shows a slice of the store and the threshold is about that slice. Its margin is about zero. Margin is the measure that is not fooled by that.

On the held low-overlap briefs, a random ranker scored 4.9 specific hits out of 80, range 2–9. On literal briefs, 5.0 out of 80, range 1–8. On a paraphrase set, 5.8, range 1–11, with no denominator of its own recorded here; the two rows before it are out of 80. The word ranking's specific count on that paraphrase set was 4 of 69. That is not a direct comparison. This README has no random count on those same 69 briefs. If the 5.8 is out of 80, the two are about 6% and about 7%. Either way the count sits inside the random range, so the word ranking does not beat a random draw there. The word ranking's margin on the held low-overlap briefs was −0.004: no content signal above structure and chance. On literal briefs, hits fell from 41 to 31 when titles and bodies were shuffled among records, so a literal brief does find some of what the records say, and a large share of what it shows is structure.

Meaning search (a local embedding model) was measured and is not in this release. Hybrid specific hits were 5 of 80, the random row. Meaning-only was 9 of 80, inside the random range. Its margin over the word ranking on the held low-overlap briefs was +0.100, interval −0.001 to +0.197.

A term index, where an agent rewrites the task into the project's words, was measured and not adopted as part of ranking. Its paired margin over the plain bundle was +0.079 [+0.017, +0.147] on held low-overlap briefs, +0.130 [+0.032, +0.242] on a fresh query set, and +0.133 on a blind need set. A placebo index, every term pointing at another term's records, sat within +0.025 and +0.022 of it, both intervals crossing zero. On literal briefs the real index beat the placebo by +0.086. The words carried the gain. Where the terms pointed did not. `trailmark terms` still ships as an optional aid: a project that writes a term file can ask `trailmark context --terms`. That is not a measured gain.

`trailmark context` still returns a bundle. Use it for the rules a task's words actually share with the store, for the checks, and for the ids code can cite. Do not expect it to retrieve a specific rule from a vague sentence. That is why a rule goes at the line it protects.

`trailmark check` knows whether a cited id exists and is live. It does not know which id you meant. A typo that lands on another live id, `RULE-2` written for `RULE-12`, passes. It counts citations, and cannot tell whether one sits on the right line. A citation is a comment: an agent that changes the line without reading it meets nothing, unless a test fails.

The warning from `add` compares words, so it is limited the way search is. On invented rules (`eval/data/lookalike.json`: 44 repeats, and 46 new rules written to share the store's words) it found 12 of 12 near-copies, 12 of 16 rewordings, and 0 of 16 rules restated in other words. With five sentences of explanation added to every rule, near-copies stayed at 12 of 12 (11 of 12 on a store of 5,068) and rewordings fell to 6 of 16. Rules in real use are long, so expect it to catch a repeated title and miss most rewordings. False alarms were 0 of 46 on a store of 68 rules and 2 of 46 on 5,068. The cut-offs were chosen on half the cases; these figures are for all of them. It is a small invented set and not a claim about your project. `python3 -I eval/lookalike_eval.py target/release/trailmark --filler 5000 --long 5` reproduces one row.

## Configuration

`docs/START.md` lists every `trail.toml` key. Unknown keys are an error. `.trail/local.toml` (gitignored) overlays the committed file for paths that differ per machine.

Areas in `trail.toml` are the only areas a record may name. `platform` is separate: `web`, `server`, `mobile`, `infra`, or `docs`.

## Development

```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
RUSTFLAGS="--remap-path-prefix=$HOME/.cargo/registry=/cargo/registry --remap-path-prefix=$HOME/.cargo/git=/cargo/git --remap-path-prefix=$HOME/.rustup=/rustup --remap-path-prefix=$PWD=/trailmark" cargo build --release
python3 -I eval/trail_eval.py synthetic target/release/trailmark --random 40
python3 -I eval/lookalike_eval.py target/release/trailmark
```

The release flags keep a home directory out of the binary. The eval is the synthetic example only. It needs `python3` and the standard library. It checks that the harness runs. It does not measure recall.

A new version is published by publishing a GitHub release of the version tag (`0.1.3`). That runs fmt, clippy, and the tests, then `cargo publish --locked`. The steps are in `CONTRIBUTING.md`.
