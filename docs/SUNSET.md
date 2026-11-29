# Relevance and sunset

Items and open items pile up. Some were finished and never marked, some were overtaken by later work, some were half done. `trailmark relevance` says how connected a record still is, and `trailmark sunset` archives the ones whose whole neighbourhood has moved on. Archived is a status. Nothing is deleted.

It is not an inactivity timer:

- Time alone never archives. A record nothing links to stays where it is, however old.
- A live neighbour always keeps a record.
- `trailmark sunset` is a dry run unless you pass `--apply`, and `--apply` archives only the clear group.
- An archived record comes back by itself when something links to it again.

## Commands

```
trailmark relevance OPEN-0001          # every signal, its points, the score and the verdict
trailmark sunset                       # dry run: clear, borderline, keep
trailmark sunset --apply --by LOOP-B2  # archive the clear group
trailmark sunset --apply --by author --except ITEM-B1,OPEN-0004
trailmark sunset --apply --by author --without-git   # no git here: archive without the commit signals
trailmark set ITEM-B1 status=archived --why "the till it was for is gone"
trailmark set ITEM-B1 status=done --why "the till prints" --rest "the card reader"
trailmark find --status archived       # or any search with --archived
```

`--by` names who ran it: a record id, or `author`. `--today YYYY-MM-DD` reads the store as of another day, to reproduce an earlier run. With `--apply` it cannot be later than today.

## Neighbours

A record's neighbours are the records it names (in its link fields and its text) and the records that name it. A neighbour is in one of these states:

| State | When |
| --- | --- |
| live | its status is in `live` (`running`, `built`), or in `unfinished` and it was itself touched inside the window, or it is a loop or review running in another worktree of the repository that names the record |
| stale | its status is in `unfinished` and it was not touched inside the window |
| archived | its status is `archived` |
| finished after it | any other status, dated after the record, and not where the record came from |
| earlier or its origin | finished, but dated on or before the record, or named by the record's `origin_fields` (`opened_by`), or paired with that origin through `pair_fields` (`reviews`: a loop and its review), or the run that archived the record |
| convention | its type is in `conventions` (`rule`, `decision`, `fact`, `charter`) |

A follow-up's own loop always closes, so that closing says nothing about anyone moving past the follow-up. An older record it cites is context. Neither counts as finished. Conventions count neither way.

## The score

| Signal | Points (key = default) | What counts |
| --- | --- | --- |
| touch | `touch = 3` | the record's own last change inside `window_days = 21`: its `date`, `started`, `closed` or `updated`, the dates in its status notes, or the last commit that changed its file |
| mentions | `mention = 1` each | a record dated inside the window that cites it. The citing record's `date` and `closed` count, not its status notes, so a sweep that sets many records done does not make their neighbours look discussed. Archived records never count |
| commits | `commit = 1` each | a commit message inside the window that names its id |
| live neighbours | `live_neighbour = 2` each | a live neighbour, as above |

Mentions, commits and live neighbours each count at most `cap = 3` times. A commit that changes more than `bulk_commit_files = 25` record files is a sweep, and it is not a touch of each one. Archiving is not a touch either: the archive's own status note and `## Sunset` part are not signals.

The git signals, the commits and a commit as a touch, need the root (where `trail.toml` is) to be the top of a git work tree, and `git` on `PATH`. Elsewhere they are absent, and an absent signal scores nothing, so more records look clear. Both commands say so and why: `relevance` on its commits line, the `sunset` dry run in a warning under its header and on stderr. `sunset --apply` then refuses, writes nothing, and exits 7. Run it where the root is the top of the work tree, or pass `--without-git` to archive without the git signals. The `## Sunset` part of a record archived that way says the commits were not read.

## The verdict

Only a record whose type is in `types` (`item`, `open`) and whose status is in `candidates` (`queued`, `waiting`, `parked`, `open`) is a candidate. `relevance` scores any record and says when it is not one.

- **keep**: a live neighbour, whatever the score, or a score of `keep = 2` or more.
- **clear**: score 0, last touched before the window, no stale or archived neighbour, at least one neighbour finished after it, and no guard. Only this group is archived by `--apply`.
- **borderline**: everything else, for a person to decide. That is a guard, a score of 1, a touch inside the window, a stale or archived neighbour, or nothing finished after it but where it came from.

A guard puts a record in borderline at best:

- a status in `guard_statuses` (`waiting`: it waits on someone's act);
- a `field=value` in `guard_fields` (`owner=author`, `severity=high`). A list field matches when any of its values does, so `areas=security` works;
- a word of `guard_words` in its title (none by default). Use it for the words of legal, money or account steps in your project's language;
- a citation of its id in code (`[code] include`);
- a record of a `conventions` type, `active`, that names it: a decision that chose it, a rule that points at it.

A stale or archived neighbour holds a record back on purpose. Otherwise one run's archives would make the next run's neighbourhoods look finished.

## Archived records

An archive sets `status: archived`, keeps the old status in `archived_from`, writes a status note, and appends a `## Sunset` part with the evidence: the score, the last touch, the mentions, the commits, and each neighbour with its state. The file, its text and its links stay. `trailmark check` requires `archived_from` (a status of the record's type) and the `## Sunset` part, and refuses `archived_from` on any other status.

An archived record leaves the open index (one line counts the archived ones, unless that line would push the index over its budget) and the item queue (`index/items.md` folds them into a count). `trailmark show` prints it. `trailmark find` skips it unless you pass `--archived` or `--status archived`.

It is revived to `archived_from` when:

- a new record names it in a link field (`links`, `item`, `opened_by`, `learned`, `review`, …): `--field links=ITEM-B1` on `add`;
- `trailmark link` names it, on either side;
- `trailmark close` writes a field that names it;
- `trailmark set` touches it. A note alone (`--why`, no `status=`) is enough.

A record's text never revives. A loop's report that lists what a sweep archived, a review whose findings name an archived record, a note that says "OPEN-0001 stays archived": each tells a story about the record and does not depend on it. Before this rule, a report could not name its own work without bringing it back. The write that adds such a mention leaves the record archived and says so on stderr, with the `link` and the `set` that would bring it back. A mention still counts as a signal for relevance.

The write prints `revived ITEM-B1 (archived → queued)` on stderr. A queued item keeps its `order`, or goes to the end of the queue when it has none. A waiting item keeps its `waiting_on`. The run that archived a record, and records paired with that run, can name it in their own fields without reviving it.

A record whose field names an archived one, written by another road such as a merge or a hand edit, revives nothing. `trailmark check` warns about it (C25) and names the `trailmark set` that brings it back. A mention in text is no C25. `trailmark relevance` on an archived record says what it would be back at its old status.

## Partly done

`trailmark set ITEM-B1 status=done --why "…" --rest "<the part not done>"` marks the agreed part done and writes the rest as a new item, `ITEM-B1.2` (the next free part number), archived, the two linked both ways. It comes back as `parked` when something links to it. A rest whose title holds a `guard_words` word is written `parked` instead: a person decides it. `--rest` goes with an item set to `done`, and not on an item that is itself a part.

## Configuration

Every key is optional. A `trail.toml` without `[sunset]` gets these defaults:

```toml
[sunset]
window_days = 21
touch = 3
mention = 1
commit = 1
live_neighbour = 2
cap = 3
keep = 2                  # at least 1
bulk_commit_files = 25
types = ["item", "open"]  # nothing else can be archived
candidates = ["queued", "waiting", "parked", "open"]
live = ["running", "built"]
unfinished = ["queued", "waiting", "parked", "open", "triaged"]
conventions = ["rule", "decision", "fact", "charter"]
origin_fields = ["opened_by"]
pair_fields = ["reviews"]
guard_statuses = ["waiting"]
guard_fields = ["owner=author", "severity=high"]
guard_words = []
```

An unknown key is an error (exit 4), as everywhere in `trail.toml`. Numbers are whole and not negative. `types` accepts only `item` and `open`: rules and decisions are cited by code and leave by `retire`, and loops and reviews are closed. `guard_fields = []` turns the field guards off.
