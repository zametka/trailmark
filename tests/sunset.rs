//! Relevance and sunset on a small synthetic store built here. "Today" is passed with
//! `--today` so every verdict is fixed: 2026-06-30, a window of 21 days from 2026-06-09.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

const TODAY: &str = "2026-06-30";

struct Root {
    path: PathBuf,
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn trailmark(root: &Path, args: &[&str]) -> trailmark::Outcome {
    let mut v = vec!["--root".to_string(), root.display().to_string()];
    v.extend(args.iter().map(|s| (*s).to_string()));
    trailmark::run(&v, "")
}

fn expect(out: &trailmark::Outcome, code: i32, what: &str) {
    assert_eq!(
        out.code, code,
        "{what}\nstdout:\n{}\nstderr:\n{}",
        out.stdout, out.stderr
    );
}

fn write(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
}

fn read(root: &Path, rel: &str) -> String {
    std::fs::read_to_string(root.join(rel)).unwrap()
}

const TOML: &str = r#"name = "Sample"
requires = ">=0.1.0"
store = "store"

[areas]
app = { keywords = ["page"], paths = ["src/**"] }

[sunset]
window_days = 21
guard_fields = ["owner=author"]
guard_words = ["legal"]
"#;

fn loop_rec(key: &str, status: &str, date: &str, item: &str) -> String {
    let done = if status == "done" {
        format!("closed: {date}\ngates: [\"tests pass\"]\nreview: owed\n")
    } else {
        String::new()
    };
    format!(
        "---\nid: LOOP-{key}\ntype: loop\ntitle: {key} — a slice of work\ndate: {date}\nstatus: {status}\nitem: {item}\nplatform: [docs]\nstarted: {date}\n{done}---\n## Brief\n\nBuild the slice.\n\n## Built\n\nThe slice.\n\n## Verified\n\nThe page.\n\n## Gates\n\nThe tests pass.\n\n## Not verified\n\nNothing else.\n\n## Lessons\n\nNone.\n"
    )
}

fn item(key: &str, status: &str, date: &str, extra: &str, body: &str) -> String {
    format!(
        "---\nid: ITEM-{key}\ntype: item\ntitle: Item {key} for the page\ndate: {date}\nstatus: {status}\nasked_by: author\n{extra}---\n{body}\n"
    )
}

fn open(n: &str, title: &str, date: &str, owner: &str) -> String {
    format!(
        "---\nid: OPEN-{n}\ntype: open\ntitle: {title}\ndate: {date}\nstatus: open\nkind: follow-up\nseverity: low\nowner: {owner}\nopened_by: LOOP-A1\nareas: [app]\n---\n## What\n\nSomething small is owed.\n\n## How to close\n\nDo it and say so.\n"
    )
}

fn fixture() -> Root {
    static N: AtomicU64 = AtomicU64::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("trailmark-sunset-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    let r = &path;
    write(r, "trail.toml", TOML);
    write(
        r,
        "store/reservations/LOOP-A1.toml",
        "[[reservation]]\ntype = \"open\"\nfrom = 1\nto = 10\nfor = \"LOOP-A1\"\ndate = \"2026-05-01\"\n",
    );
    write(
        r,
        "store/loops/A1.md",
        &loop_rec("A1", "done", "2026-05-02", "ITEM-A1"),
    );
    write(
        r,
        "store/loops/B1.md",
        &loop_rec("B1", "running", "2026-06-25", "ITEM-B1"),
    );
    // A2: later work that saw OPEN-0001 and finished without needing it.
    write(
        r,
        "store/loops/A2.md",
        &loop_rec("A2", "done", "2026-05-10", "ITEM-A1").replace(
            "## Built\n\nThe slice.",
            "## Built\n\nThe slice; OPEN-0001 left as it is.",
        ),
    );
    // A1: its one loop is done, nothing since: clear.
    write(
        r,
        "store/items/A1.md",
        &item(
            "A1",
            "queued",
            "2026-05-01",
            "order: 1\n",
            "The first slice.",
        ),
    );
    // B1: a running loop works on it: keep.
    write(
        r,
        "store/items/B1.md",
        &item(
            "B1",
            "queued",
            "2026-05-01",
            "order: 2\n",
            "The second slice.",
        ),
    );
    // C1: old, but nothing around it at all: time alone never archives.
    write(
        r,
        "store/items/C1.md",
        &item("C1", "parked", "2026-05-01", "", "An idea."),
    );
    // D1: waits on someone's act: a guard.
    write(
        r,
        "store/items/D1.md",
        &item(
            "D1",
            "waiting",
            "2026-05-01",
            "waiting_on: author\n",
            "After LOOP-A1.",
        ),
    );
    // E1: one recent discussion names it: a weak signal, borderline.
    write(
        r,
        "store/items/E1.md",
        &item("E1", "queued", "2026-05-01", "order: 3\n", "After LOOP-A1."),
    );
    write(
        r,
        "store/discussions/0001.md",
        "---\nid: DSC-0001\ntype: discussion\ntitle: A remark on the page\ndate: 2026-06-28\nstatus: done\nfrom: author\nareas: [app]\n---\nWhat about ITEM-E1?\n",
    );
    write(
        r,
        "store/open/0001.md",
        &open(
            "0001",
            "A follow-up nobody needs now",
            "2026-05-02",
            "next-loop",
        ),
    );
    write(
        r,
        "store/open/0002.md",
        &open(
            "0002",
            "A step only the owner can take",
            "2026-05-02",
            "author",
        ),
    );
    write(
        r,
        "store/open/0003.md",
        &open("0003", "A fresh follow-up", "2026-06-20", "next-loop"),
    );
    write(
        r,
        "store/open/0004.md",
        &open(
            "0004",
            "The legal page names the host",
            "2026-05-02",
            "next-loop",
        ),
    );
    Root { path }
}

fn section<'a>(text: &'a str, head: &str) -> &'a str {
    let start = text.find(&format!("## {head}")).expect(head);
    let rest = &text[start + 3..];
    match rest.find("\n## ") {
        Some(end) => &rest[..end],
        None => rest,
    }
}

#[test]
fn the_fixture_checks_clean() {
    let root = fixture();
    let out = trailmark(&root.path, &["check"]);
    expect(&out, 0, "check");
    assert!(out.stdout.contains("0 errors") || out.stderr.contains("0 errors"));
}

#[test]
fn relevance_prints_every_signal_and_the_verdict() {
    let root = fixture();
    let out = trailmark(&root.path, &["relevance", "ITEM-A1", "--today", TODAY]);
    expect(&out, 0, "relevance");
    let t = &out.stdout;
    assert!(t.contains("score 0"), "{t}");
    assert!(t.contains("→ clear"), "{t}");
    assert!(
        t.contains("touch       2026-05-01 (date), 60 days ago"),
        "{t}"
    );
    assert!(t.contains("finished after it: LOOP-A1 (done)"), "{t}");
    assert!(t.contains("(no git signals)"), "{t}");

    let out = trailmark(
        &root.path,
        &["relevance", "ITEM-B1", "OPEN-0003", "--today", TODAY],
    );
    expect(&out, 0, "relevance two");
    assert!(
        out.stdout.contains("live: LOOP-B1 (running)"),
        "{}",
        out.stdout
    );
    assert!(
        out.stdout.contains("→ keep: 1 live neighbour"),
        "{}",
        out.stdout
    );
    assert!(out.stdout.contains("score 3"), "{}", out.stdout);

    let out = trailmark(&root.path, &["relevance", "ITEM-NOPE", "--today", TODAY]);
    expect(&out, 1, "unknown id");
}

#[test]
fn the_dry_run_groups_and_writes_nothing() {
    let root = fixture();
    let before = read(&root.path, "store/items/A1.md");
    let out = trailmark(&root.path, &["sunset", "--today", TODAY]);
    expect(&out, 0, "sunset");
    let t = &out.stdout;
    assert!(t.contains("dry run"), "{t}");
    let clear = section(t, "Clear");
    let border = section(t, "Borderline");
    let keep = section(t, "Keep");
    for id in ["ITEM-A1 ", "OPEN-0001 "] {
        assert!(clear.contains(id), "{id} clear:\n{t}");
    }
    for id in [
        "ITEM-C1 ",
        "ITEM-D1 ",
        "ITEM-E1 ",
        "OPEN-0002 ",
        "OPEN-0004 ",
    ] {
        assert!(border.contains(id), "{id} borderline:\n{t}");
    }
    for id in ["ITEM-B1 ", "OPEN-0003 "] {
        assert!(keep.contains(id), "{id} keep:\n{t}");
    }
    assert!(border.contains("time alone never archives"), "{t}");
    assert!(border.contains("owner is author"), "{t}");
    assert!(border.contains("its title says 'legal'"), "{t}");
    assert!(border.contains("status waiting (on author)"), "{t}");
    assert_eq!(read(&root.path, "store/items/A1.md"), before);
    // Loops and discussions are never candidates.
    assert!(!t.contains("LOOP-A1 "), "{t}");
}

#[test]
fn apply_archives_the_clear_group_only_and_check_accepts_it() {
    let root = fixture();
    let out = trailmark(&root.path, &["sunset", "--apply", "--today", TODAY]);
    expect(&out, 2, "apply needs --by");
    let out = trailmark(
        &root.path,
        &["sunset", "--apply", "--dry-run", "--by", "author"],
    );
    expect(&out, 2, "both flags");
    let out = trailmark(
        &root.path,
        &[
            "sunset",
            "--apply",
            "--by",
            "author",
            "--today",
            "2999-01-01",
        ],
    );
    expect(&out, 2, "a later today is for a dry run");
    let out = trailmark(
        &root.path,
        &[
            "sunset",
            "--apply",
            "--by",
            "author",
            "--without-git",
            "--today",
            TODAY,
        ],
    );
    expect(&out, 0, "apply");
    assert!(out.stdout.contains("archived 2 records"), "{}", out.stdout);
    let a1 = read(&root.path, "store/items/A1.md");
    assert!(a1.contains("status: archived"), "{a1}");
    assert!(a1.contains("archived_from: queued"), "{a1}");
    assert!(a1.contains("order: 1"), "{a1}");
    assert!(a1.contains("queued → archived: sunset:"), "{a1}");
    assert!(a1.contains("## Sunset"), "{a1}");
    assert!(a1.contains("LOOP-A1 done"), "{a1}");
    assert!(read(&root.path, "store/open/0001.md").contains("status: archived"));
    for kept in [
        "store/items/B1.md",
        "store/items/C1.md",
        "store/open/0002.md",
    ] {
        assert!(!read(&root.path, kept).contains("archived"), "{kept}");
    }
    let out = trailmark(&root.path, &["check"]);
    expect(&out, 0, "check after apply");

    // Out of the open index and the queue; still readable and findable on request.
    expect(&trailmark(&root.path, &["index"]), 0, "index");
    let open_index = read(&root.path, "store/index/open.md");
    assert!(!open_index.contains("OPEN-0001"), "{open_index}");
    assert!(open_index.contains("1 archived open items"), "{open_index}");
    let items = read(&root.path, "store/index/items.md");
    assert!(!items.contains("ITEM-A1"), "{items}");
    assert!(items.contains("1 archived items"), "{items}");
    let out = trailmark(&root.path, &["show", "ITEM-A1"]);
    expect(&out, 0, "show");
    let out = trailmark(&root.path, &["find", "follow-up", "nobody"]);
    assert!(!out.stdout.contains("OPEN-0001"), "{}", out.stdout);
    let out = trailmark(&root.path, &["find", "follow-up", "nobody", "--archived"]);
    assert!(out.stdout.contains("OPEN-0001"), "{}", out.stdout);
    let out = trailmark(&root.path, &["find", "--status", "archived"]);
    assert!(out.stdout.contains("ITEM-A1") && out.stdout.contains("OPEN-0001"));

    // A second run finds nothing new to archive.
    let out = trailmark(&root.path, &["sunset", "--today", TODAY]);
    assert!(
        section(&out.stdout, "Clear").contains("(0)"),
        "{}",
        out.stdout
    );
}

#[test]
fn except_leaves_a_clear_record_alone() {
    let root = fixture();
    let out = trailmark(
        &root.path,
        &[
            "sunset",
            "--apply",
            "--by",
            "author",
            "--without-git",
            "--except",
            "ITEM-A1",
            "--today",
            TODAY,
        ],
    );
    expect(&out, 0, "apply");
    assert!(out.stdout.contains("(--except) ITEM-A1"), "{}", out.stdout);
    assert!(!read(&root.path, "store/items/A1.md").contains("archived"));
    assert!(read(&root.path, "store/open/0001.md").contains("status: archived"));
}

#[test]
fn a_new_link_a_new_record_or_a_set_brings_it_back() {
    let root = fixture();
    expect(
        &trailmark(
            &root.path,
            &[
                "sunset",
                "--apply",
                "--by",
                "author",
                "--without-git",
                "--today",
                TODAY,
            ],
        ),
        0,
        "apply",
    );
    // A new record that names it.
    write(
        &root.path,
        "note.md",
        "Back to ITEM-A1, it matters again.\n",
    );
    let note = root.path.join("note.md").display().to_string();
    let out = trailmark(
        &root.path,
        &[
            "add",
            "discussion",
            "--title",
            "A1 again",
            "--areas",
            "app",
            "--field",
            "from=author",
            "--body",
            &note,
        ],
    );
    expect(&out, 0, "add");
    // A mention in the text is a mention: it stays archived, and the write says how back.
    assert!(!out.stderr.contains("revived"), "{}", out.stderr);
    assert!(
        out.stderr
            .contains("DSC-0002 names ITEM-A1 (archived) in its text")
            && out
                .stderr
                .contains("trailmark link DSC-0002 ITEM-A1 --rel links"),
        "{}",
        out.stderr
    );
    assert!(read(&root.path, "store/items/A1.md").contains("status: archived"));
    // A new record whose own field names it.
    let out = trailmark(
        &root.path,
        &[
            "add",
            "discussion",
            "--title",
            "A1 again, linked",
            "--areas",
            "app",
            "--field",
            "from=author",
            "--field",
            "links=ITEM-A1",
            "--body",
            &note,
        ],
    );
    expect(&out, 0, "add with a link field");
    assert!(
        out.stderr.contains("revived ITEM-A1 (archived → queued)"),
        "{}",
        out.stderr
    );
    let a1 = read(&root.path, "store/items/A1.md");
    assert!(
        a1.contains("status: queued") && !a1.contains("archived_from"),
        "{a1}"
    );
    assert!(
        a1.contains("archived → queued: revived: DSC-0003 links to it"),
        "{a1}"
    );
    assert!(a1.contains("## Sunset"), "the evidence stays: {a1}");

    // A link to it.
    let out = trailmark(
        &root.path,
        &["link", "ITEM-B1", "OPEN-0001", "--rel", "links"],
    );
    expect(&out, 0, "link");
    assert!(
        out.stderr.contains("revived OPEN-0001 (archived → open)"),
        "{}",
        out.stderr
    );
    expect(&trailmark(&root.path, &["check"]), 0, "check");
}

#[test]
fn a_set_note_revives_and_a_set_can_archive_by_hand() {
    let root = fixture();
    let out = trailmark(
        &root.path,
        &[
            "set",
            "ITEM-C1",
            "status=archived",
            "--why",
            "obsolete: the page it was for is gone",
        ],
    );
    expect(&out, 0, "archive by hand");
    let c1 = read(&root.path, "store/items/C1.md");
    assert!(c1.contains("archived_from: parked"), "{c1}");
    assert!(
        c1.contains("## Sunset") && c1.contains("obsolete: the page it was for is gone"),
        "{c1}"
    );
    expect(&trailmark(&root.path, &["check"]), 0, "check");
    let out = trailmark(&root.path, &["set", "ITEM-C1", "--why", "the page is back"]);
    expect(&out, 0, "note");
    assert!(
        out.stderr.contains("revived ITEM-C1 (archived → parked)"),
        "{}",
        out.stderr
    );
    assert!(read(&root.path, "store/items/C1.md").contains("status: parked"));
    expect(&trailmark(&root.path, &["check"]), 0, "check");
}

#[test]
fn done_with_a_rest_archives_the_part_not_done() {
    let root = fixture();
    let out = trailmark(
        &root.path,
        &[
            "set",
            "ITEM-B1",
            "status=done",
            "--why",
            "the first half shipped",
            "--rest",
            "the second half, harder to place",
            "--by",
            "LOOP-B1",
        ],
    );
    expect(&out, 0, "rest");
    let rest = read(&root.path, "store/items/B1.2.md");
    assert!(rest.contains("id: ITEM-B1.2"), "{rest}");
    assert!(
        rest.contains("title: \"the second half, harder to place\""),
        "{rest}"
    );
    assert!(
        rest.contains("status: archived") && rest.contains("archived_from: parked"),
        "{rest}"
    );
    assert!(rest.contains("links: [ITEM-B1]"), "{rest}");
    let b1 = read(&root.path, "store/items/B1.md");
    assert!(
        b1.contains("status: done") && b1.contains("ITEM-B1.2"),
        "{b1}"
    );
    expect(&trailmark(&root.path, &["check"]), 0, "check");
    let out = trailmark(&root.path, &["show", "ITEM-B1.2"]);
    expect(&out, 0, "show rest");
    let out = trailmark(
        &root.path,
        &[
            "set",
            "ITEM-A1",
            "status=queued",
            "--why",
            "x",
            "--rest",
            "y",
        ],
    );
    expect(&out, 2, "rest needs done");
    // Something names the rest again: it comes back as parked, for a person to place.
    let out = trailmark(
        &root.path,
        &["link", "ITEM-E1", "ITEM-B1.2", "--rel", "links"],
    );
    expect(&out, 0, "link rest");
    assert!(read(&root.path, "store/items/B1.2.md").contains("status: parked"));
}

#[test]
fn check_requires_archived_from_and_a_sunset_part() {
    let root = fixture();
    write(
        &root.path,
        "store/items/F1.md",
        &item("F1", "archived", "2026-05-01", "", "No evidence."),
    );
    write(
        &root.path,
        "store/items/G1.md",
        &item(
            "G1",
            "parked",
            "2026-05-01",
            "archived_from: queued\n",
            "Wrong.",
        ),
    );
    let out = trailmark(&root.path, &["check"]);
    expect(&out, 1, "check");
    let all = format!("{}{}", out.stdout, out.stderr);
    assert!(
        all.contains("archived_from is required when status is archived"),
        "{all}"
    );
    assert!(all.contains("needs a ## Sunset part"), "{all}");
    assert!(
        all.contains("archived_from goes with status archived"),
        "{all}"
    );
}

#[test]
fn a_live_neighbour_keeps_whatever_the_threshold() {
    let root = fixture();
    write(
        &root.path,
        "trail.toml",
        &TOML.replace("window_days = 21", "window_days = 21\nkeep = 100"),
    );
    let out = trailmark(&root.path, &["relevance", "ITEM-B1", "--today", TODAY]);
    expect(&out, 0, "relevance");
    assert!(
        out.stdout.contains("→ keep: 1 live neighbour"),
        "{}",
        out.stdout
    );
}

#[test]
fn the_settings_are_checked() {
    let root = fixture();
    write(
        &root.path,
        "trail.toml",
        &TOML.replace("window_days = 21", "window_dayz = 21"),
    );
    let out = trailmark(&root.path, &["check"]);
    expect(&out, 4, "unknown key");
    assert!(out.stderr.contains("sunset.window_dayz"), "{}", out.stderr);
    write(
        &root.path,
        "trail.toml",
        &TOML.replace("window_days = 21", "types = [\"rule\"]"),
    );
    let out = trailmark(&root.path, &["check"]);
    expect(&out, 4, "rules are not archived");
}

fn git(root: &Path, args: &[&str], date: &str) {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .env("GIT_AUTHOR_DATE", format!("{date}T12:00:00Z"))
        .env("GIT_COMMITTER_DATE", format!("{date}T12:00:00Z"))
        .env("GIT_AUTHOR_NAME", "Sample")
        .env("GIT_AUTHOR_EMAIL", "sample@example.invalid")
        .env("GIT_COMMITTER_NAME", "Sample")
        .env("GIT_COMMITTER_EMAIL", "sample@example.invalid")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn commits_count_and_a_sweep_is_not_a_touch() {
    let root = fixture();
    let r = &root.path;
    git(r, &["init", "-q"], "2026-05-01");
    git(r, &["add", "-A"], "2026-05-01");
    git(r, &["commit", "-q", "-m", "the store"], "2026-05-01");
    // A sweep that edits many record files, recently: not a touch of each.
    let s = read(r, "store/items/A1.md").replace("The first slice.", "The first slice, reworded.");
    write(r, "store/items/A1.md", &s);
    git(r, &["add", "-A"], "2026-06-20");
    git(
        r,
        &[
            "-c",
            "core.hooksPath=/dev/null",
            "commit",
            "-q",
            "-m",
            "reword",
        ],
        "2026-06-20",
    );
    let out = trailmark(r, &["relevance", "ITEM-A1", "--today", TODAY]);
    expect(&out, 0, "relevance");
    assert!(
        out.stdout.contains("2026-06-20 (commit)"),
        "a small commit is a touch: {}",
        out.stdout
    );

    let root2 = fixture();
    let r = &root2.path;
    write(
        r,
        "trail.toml",
        &TOML.replace(
            "window_days = 21",
            "window_days = 21\nbulk_commit_files = 0",
        ),
    );
    git(r, &["init", "-q"], "2026-05-01");
    git(r, &["add", "-A"], "2026-05-01");
    git(r, &["commit", "-q", "-m", "the store"], "2026-05-01");
    let s = read(r, "store/items/A1.md").replace("The first slice.", "The first slice, reworded.");
    write(r, "store/items/A1.md", &s);
    git(r, &["add", "-A"], "2026-06-20");
    git(
        r,
        &["commit", "-q", "-m", "a sweep; ITEM-A1 is still owed"],
        "2026-06-20",
    );
    let out = trailmark(r, &["relevance", "ITEM-A1", "--today", TODAY]);
    expect(&out, 0, "relevance");
    let t = &out.stdout;
    assert!(
        t.contains("2026-05-01 (date)"),
        "a sweep is not a touch: {t}"
    );
    assert!(t.contains("commits     1 citing it"), "{t}");
    assert!(t.contains("→ borderline"), "{t}");
}

#[test]
fn where_it_came_from_or_an_older_record_closing_is_not_moving_past() {
    let root = fixture();
    // Opened by LOOP-A1 (done) and named by nothing since: its own loop closing says nothing.
    write(
        &root.path,
        "store/open/0005.md",
        &open(
            "0005",
            "A follow-up only its own loop named",
            "2026-05-02",
            "next-loop",
        ),
    );
    // Cites an older closed record as context: that record finished before it existed.
    write(
        &root.path,
        "store/open/0006.md",
        &open(
            "0006",
            "A follow-up that cites older work",
            "2026-05-20",
            "next-loop",
        )
        .replace(
            "Something small is owed.",
            "Like LOOP-A2's case, something small is owed.",
        ),
    );
    expect(&trailmark(&root.path, &["check"]), 0, "check");
    let out = trailmark(
        &root.path,
        &["relevance", "OPEN-0005", "OPEN-0006", "--today", TODAY],
    );
    expect(&out, 0, "relevance");
    let t = &out.stdout;
    assert!(
        t.contains("earlier or its origin: LOOP-A1 (done, where it came from)"),
        "{t}"
    );
    assert!(
        t.contains("LOOP-A2 (done, 2026-05-10, not after it)"),
        "{t}"
    );
    assert!(!t.contains("→ clear"), "{t}");
    assert!(t.contains("time alone never archives"), "{t}");
    // The same with a review of the loop that opened it: paired through `reviews`.
    write(
        &root.path,
        "store/reviews/A1.md",
        "---\nid: REV-A1\ntype: review\ntitle: Review of A1\ndate: 2026-05-03\nstatus: done\nreviews: [LOOP-A1]\nverdict: go\ngates: [\"tests pass\"]\n---\n## Verdict\n\nGo. OPEN-0005 stands.\n",
    );
    let out = trailmark(&root.path, &["relevance", "OPEN-0005", "--today", TODAY]);
    assert!(
        out.stdout.contains("REV-A1 (done, where it came from)"),
        "{}",
        out.stdout
    );
    assert!(!out.stdout.contains("→ clear"), "{}", out.stdout);
}

#[test]
fn an_unfinished_or_archived_neighbour_holds_it_out_of_the_clear_group() {
    let root = fixture();
    // OPEN-0007: later work finished around it, but it links OPEN-0001, still open.
    write(
        &root.path,
        "store/open/0007.md",
        &open(
            "0007",
            "A follow-up beside another",
            "2026-05-02",
            "next-loop",
        )
        .replace(
            "Something small is owed.",
            "Something small is owed, with OPEN-0001.",
        ),
    );
    write(
        &root.path,
        "store/loops/A3.md",
        &loop_rec("A3", "done", "2026-05-12", "ITEM-A1").replace(
            "## Built\n\nThe slice.",
            "## Built\n\nThe slice; OPEN-0007 left.",
        ),
    );
    expect(&trailmark(&root.path, &["check"]), 0, "check");
    let out = trailmark(&root.path, &["sunset", "--today", TODAY]);
    let border = section(&out.stdout, "Borderline");
    assert!(border.contains("OPEN-0007 "), "{}", out.stdout);
    assert!(
        border.contains("1 unfinished or archived neighbour"),
        "{}",
        out.stdout
    );
    // Archiving OPEN-0001 does not make OPEN-0007 clear on the next run (no cascade).
    let out = trailmark(
        &root.path,
        &["set", "OPEN-0001", "status=archived", "--why", "set aside"],
    );
    expect(&out, 0, "archive by hand");
    assert!(read(&root.path, "store/open/0001.md").contains("status: archived"));
    let out = trailmark(&root.path, &["sunset", "--today", TODAY]);
    assert!(
        !section(&out.stdout, "Clear").contains("OPEN-0007"),
        "{}",
        out.stdout
    );
    let out = trailmark(&root.path, &["relevance", "OPEN-0007", "--today", TODAY]);
    assert!(out.stdout.contains("archived: OPEN-0001"), "{}", out.stdout);
}

#[test]
fn a_convention_in_force_that_names_it_is_a_guard() {
    let root = fixture();
    write(
        &root.path,
        "store/decisions/0001.md",
        "---\nid: DEC-0001\ntype: decision\ntitle: The page keeps its first slice\ndate: 2026-05-02\nstatus: active\ndecided_by: author\nbasis: word\nquote: \"keep it\"\nareas: [app]\n---\n## Decision\n\nITEM-A1 is how the page gets its first slice.\n\n## Why\n\nThe owner said so.\n",
    );
    expect(&trailmark(&root.path, &["check"]), 0, "check");
    let out = trailmark(&root.path, &["relevance", "ITEM-A1", "--today", TODAY]);
    let t = &out.stdout;
    assert!(t.contains("→ borderline"), "{t}");
    assert!(t.contains("named by DEC-0001, an active decision"), "{t}");
}

#[test]
fn a_rest_a_guard_word_names_stays_parked() {
    let root = fixture();
    let out = trailmark(
        &root.path,
        &[
            "set",
            "ITEM-B1",
            "status=done",
            "--why",
            "the first half shipped",
            "--rest",
            "the legal page for it",
            "--by",
            "LOOP-B1",
        ],
    );
    expect(&out, 0, "rest");
    let rest = read(&root.path, "store/items/B1.2.md");
    assert!(rest.contains("status: parked"), "{rest}");
    assert!(!rest.contains("status: archived"), "{rest}");
    assert!(rest.contains("its title says 'legal'"), "{rest}");
    expect(&trailmark(&root.path, &["check"]), 0, "check");
}

#[test]
fn the_archive_and_the_run_that_made_it_are_not_signals() {
    let root = fixture();
    write(
        &root.path,
        "store/loops/S1.md",
        &loop_rec("S1", "running", TODAY, "ITEM-A1"),
    );
    let out = trailmark(
        &root.path,
        &[
            "sunset",
            "--apply",
            "--by",
            "LOOP-S1",
            "--without-git",
            "--today",
            TODAY,
        ],
    );
    expect(&out, 0, "apply");
    // The run's report names what it archived (its own close, written by hand here).
    let report = read(&root.path, "store/loops/S1.md").replace(
        "## Built\n\nThe slice.",
        "## Built\n\nArchived OPEN-0001 with its evidence.",
    );
    write(&root.path, "store/loops/S1.md", &report);
    let out = trailmark(&root.path, &["relevance", "OPEN-0001", "--today", TODAY]);
    expect(&out, 0, "relevance");
    let t = &out.stdout;
    // The archive's own note is not a touch, the run is no mention and no neighbour that
    // moved on, and the record says what it would be back at its old status.
    assert!(t.contains("2026-05-02 (date)"), "{t}");
    assert!(
        t.contains("LOOP-S1 (running, the run that archived it)"),
        "{t}"
    );
    assert!(!t.contains("live: LOOP-S1"), "{t}");
    assert!(t.contains("0 dated inside the window"), "{t}");
    assert!(t.contains("back as open it would be"), "{t}");
    // The run's own report is no C25; a record written later by hand, which revived nothing, is
    // (the archive note carries the day it was written, not --today: a far date is "later").
    let out = trailmark(&root.path, &["check"]);
    expect(&out, 0, "check");
    assert!(!out.stdout.contains("cites OPEN-0001"), "{}", out.stdout);
    write(
        &root.path,
        "store/discussions/0002.md",
        "---\nid: DSC-0002\ntype: discussion\ntitle: The follow-up again\ndate: 2999-01-01\nstatus: open\nfrom: author\nareas: [app]\nlinks: [OPEN-0001]\n---\nOPEN-0001 matters after all.\n",
    );
    let out = trailmark(&root.path, &["check"]);
    expect(&out, 0, "check warns, no error");
    assert!(
        out.stdout.contains("C25")
            && !out.stdout.contains("C15")
            && out.stdout.contains("cites OPEN-0001, archived ")
            && out.stdout.contains("trailmark set OPEN-0001 --why"),
        "{}",
        out.stdout
    );
}

#[test]
fn the_archived_count_never_pushes_the_open_index_over_its_budget() {
    let root = fixture();
    let out = trailmark(
        &root.path,
        &["set", "OPEN-0001", "status=archived", "--why", "set aside"],
    );
    expect(&out, 0, "archive by hand");
    // The smallest budget the index fits in, and whether that index carries the count line.
    let mut fits_without = None;
    let mut fits_with = None;
    for budget in (20..400).step_by(2) {
        write(
            &root.path,
            "trail.toml",
            &TOML.replace(
                "[areas]",
                &format!("[budgets]\nopen_index = {budget}\n\n[areas]"),
            ),
        );
        if trailmark(&root.path, &["index"]).code != 0 {
            continue;
        }
        let open = read(&root.path, "store/index/open.md");
        if open.contains("archived open items") {
            fits_with.get_or_insert(budget);
            break;
        }
        fits_without.get_or_insert(budget);
    }
    let (without, with) = (
        fits_without.expect("fits without"),
        fits_with.expect("fits with"),
    );
    assert!(without < with, "{without} {with}");
}

#[test]
fn without_a_sunset_table_the_defaults_hold() {
    let root = fixture();
    let plain = TOML.split("[sunset]").next().unwrap().to_string();
    write(&root.path, "trail.toml", &plain);
    write(
        &root.path,
        "store/open/0008.md",
        &open("0008", "A follow-up rated high", "2026-05-02", "next-loop")
            .replace("severity: low", "severity: high"),
    );
    expect(&trailmark(&root.path, &["check"]), 0, "check");
    let before = read(&root.path, "store/open/0001.md");
    for args in [
        &["sunset", "--today", TODAY][..],
        &["sunset", "--dry-run", "--today", TODAY][..],
    ] {
        let out = trailmark(&root.path, args);
        expect(&out, 0, "sunset");
        let t = &out.stdout;
        assert!(t.contains("window 21 days"), "{t}");
        assert!(section(t, "Clear").contains("OPEN-0001 "), "{t}");
        let border = section(t, "Borderline");
        // The default guards: an item owed by the author, and a high one.
        assert!(border.contains("OPEN-0002 ") && border.contains("owner is author"));
        assert!(border.contains("OPEN-0008 ") && border.contains("severity is high"));
        // No guard word by default.
        assert!(!t.contains("its title says"), "{t}");
    }
    assert_eq!(read(&root.path, "store/open/0001.md"), before);
}

#[test]
fn a_revived_record_returns_to_its_exact_status() {
    let root = fixture();
    // Waiting, with what it waits on: archived by hand, named in a loop's close, then linked.
    let out = trailmark(
        &root.path,
        &[
            "set",
            "ITEM-D1",
            "status=archived",
            "--why",
            "nobody asked again",
        ],
    );
    expect(&out, 0, "archive by hand");
    let d1 = read(&root.path, "store/items/D1.md");
    assert!(
        d1.contains("archived_from: waiting") && d1.contains("waiting_on: author"),
        "{d1}"
    );
    let built = root.path.join("built.md");
    std::fs::write(&built, "The slice, and ITEM-D1 can start now.\n").unwrap();
    let built = built.display().to_string();
    let out = trailmark(
        &root.path,
        &[
            "close",
            "LOOP-B1",
            "--gates",
            "tests pass",
            "--review",
            "owed",
            "--part",
            &format!("built={built}"),
        ],
    );
    expect(&out, 0, "close");
    assert!(!out.stderr.contains("revived"), "{}", out.stderr);
    assert!(
        out.stderr
            .contains("LOOP-B1 names ITEM-D1 (archived) in its text"),
        "{}",
        out.stderr
    );
    assert!(read(&root.path, "store/items/D1.md").contains("status: archived"));
    // The command the line names is the one that brings it back: `link` refuses without --rel.
    let said = "trailmark link LOOP-B1 ITEM-D1 --rel links";
    assert!(out.stderr.contains(said), "{}", out.stderr);
    let args: Vec<&str> = said.split(' ').skip(1).collect();
    let out = trailmark(&root.path, &args);
    expect(&out, 0, "link");
    assert!(
        out.stderr.contains("revived ITEM-D1 (archived → waiting)"),
        "{}",
        out.stderr
    );
    let d1 = read(&root.path, "store/items/D1.md");
    assert!(
        d1.contains("status: waiting")
            && d1.contains("waiting_on: author")
            && !d1.contains("archived_from"),
        "{d1}"
    );
    // Queued: it keeps its place in the queue.
    let out = trailmark(
        &root.path,
        &["set", "ITEM-E1", "status=archived", "--why", "set aside"],
    );
    expect(&out, 0, "archive E1");
    let out = trailmark(&root.path, &["set", "ITEM-E1", "--why", "wanted again"]);
    expect(&out, 0, "revive E1");
    let e1 = read(&root.path, "store/items/E1.md");
    assert!(
        e1.contains("status: queued") && e1.contains("order: 3"),
        "{e1}"
    );
    assert!(e1.contains("archived → queued: wanted again"), "{e1}");
    expect(&trailmark(&root.path, &["check"]), 0, "check");
}

#[test]
fn a_citation_in_code_is_a_guard() {
    let root = fixture();
    write(
        &root.path,
        "trail.toml",
        &format!("{TOML}\n[code]\ninclude = [\"src/**\"]\n"),
    );
    write(
        &root.path,
        "src/page.js",
        "// OPEN-0001: the follow-up this line waits on.\n",
    );
    let out = trailmark(&root.path, &["relevance", "OPEN-0001", "--today", TODAY]);
    expect(&out, 0, "relevance");
    assert!(out.stdout.contains("→ borderline"), "{}", out.stdout);
    assert!(
        out.stdout.contains("cited in code (src/page.js:1)"),
        "{}",
        out.stdout
    );
}

const CUSTOM: &str = r#"name = "Custom"
requires = ">=0.1.0"
store = "store"

[ids]
item = "TASK"
open = "TODO"
loop = "RUN"
review = "CHK"

[areas]
app = { keywords = ["page"], paths = ["src/**"] }

[code]
include = []
"#;

fn custom_fixture() -> Root {
    static N: AtomicU64 = AtomicU64::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let path =
        std::env::temp_dir().join(format!("trailmark-sunset-ids-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    let r = &path;
    write(r, "trail.toml", CUSTOM);
    write(
        r,
        "store/reservations/RUN-A1.toml",
        "[[reservation]]\ntype = \"open\"\nfrom = 1\nto = 10\nfor = \"RUN-A1\"\ndate = \"2026-05-01\"\n",
    );
    let task = |key: &str, status: &str, extra: &str| {
        format!(
            "---\nid: TASK-{key}\ntype: item\ntitle: Task {key} for the page\ndate: 2026-05-01\nstatus: {status}\nasked_by: author\n{extra}---\nA slice.\n"
        )
    };
    write(
        r,
        "store/loops/A1.md",
        &loop_rec("A1", "done", "2026-05-02", "TASK-A1").replace("id: LOOP-A1", "id: RUN-A1"),
    );
    write(r, "store/items/A1.md", &task("A1", "queued", "order: 1\n"));
    write(r, "store/items/B1.md", &task("B1", "queued", "order: 2\n"));
    write(r, "store/items/C1.md", &task("C1", "parked", ""));
    Root { path }
}

#[test]
fn configured_ids_archive_split_and_revive() {
    let root = custom_fixture();
    let r = &root.path;
    expect(&trailmark(r, &["check"]), 0, "check");
    let out = trailmark(r, &["sunset", "--today", TODAY]);
    expect(&out, 0, "sunset");
    assert!(
        section(&out.stdout, "Clear").contains("TASK-A1 "),
        "{}",
        out.stdout
    );
    assert!(
        section(&out.stdout, "Borderline").contains("TASK-C1 "),
        "{}",
        out.stdout
    );
    let out = trailmark(
        r,
        &[
            "sunset",
            "--apply",
            "--by",
            "author",
            "--without-git",
            "--today",
            TODAY,
        ],
    );
    expect(&out, 0, "apply");
    assert!(read(r, "store/items/A1.md").contains("status: archived"));
    let out = trailmark(r, &["link", "TASK-B1", "TASK-A1", "--rel", "links"]);
    expect(&out, 0, "link");
    assert!(
        out.stderr.contains("revived TASK-A1 (archived → queued)"),
        "{}",
        out.stderr
    );
    let out = trailmark(
        r,
        &[
            "set",
            "TASK-B1",
            "status=done",
            "--why",
            "half shipped",
            "--rest",
            "the other half",
        ],
    );
    expect(&out, 0, "rest");
    let rest = read(r, "store/items/B1.2.md");
    assert!(
        rest.contains("id: TASK-B1.2") && rest.contains("status: archived"),
        "{rest}"
    );
    assert!(rest.contains("links: [TASK-B1]"), "{rest}");
    expect(&trailmark(r, &["check"]), 0, "check");
}

#[test]
fn a_loop_running_in_another_worktree_keeps_what_it_links() {
    let root = custom_fixture();
    let r = &root.path;
    // TASK-A1 is clear here; a loop next door that links it is a live neighbour.
    git(r, &["init", "-q"], "2026-05-01");
    git(r, &["add", "-A"], "2026-05-01");
    git(r, &["commit", "-q", "-m", "the store"], "2026-05-01");
    let other = r.with_file_name(format!("{}-next", r.file_name().unwrap().to_string_lossy()));
    let _ = std::fs::remove_dir_all(&other);
    git(
        r,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "next",
            &other.display().to_string(),
        ],
        "2026-06-29",
    );
    let next = Root { path: other };
    write(
        &next.path,
        "store/reservations/RUN-W1.toml",
        "[[reservation]]\ntype = \"open\"\nfrom = 11\nto = 20\nfor = \"RUN-W1\"\ndate = \"2026-06-29\"\n",
    );
    write(
        &next.path,
        "store/loops/W1.md",
        &loop_rec("W1", "running", "2026-06-29", "TASK-A1").replace("id: LOOP-W1", "id: RUN-W1"),
    );
    let out = trailmark(r, &["relevance", "TASK-A1", "--today", TODAY]);
    expect(&out, 0, "relevance");
    let name = next.path.file_name().unwrap().to_string_lossy().to_string();
    assert!(
        out.stdout
            .contains(&format!("live: RUN-W1 (running in {name})")),
        "{}",
        out.stdout
    );
    assert!(out.stdout.contains("→ keep"), "{}", out.stdout);
    git(
        r,
        &[
            "worktree",
            "remove",
            "--force",
            &next.path.display().to_string(),
        ],
        "2026-06-29",
    );
}

#[test]
fn time_alone_never_archives() {
    let root = fixture();
    // Ten years on, nothing else changed: only the records with later work finished around
    // them are clear. An idea nothing links stays for a person, however old.
    let out = trailmark(&root.path, &["sunset", "--today", "2036-06-30"]);
    expect(&out, 0, "sunset");
    let clear = section(&out.stdout, "Clear");
    assert!(clear.contains("(3)"), "{}", out.stdout);
    for id in ["ITEM-A1 ", "ITEM-E1 ", "OPEN-0001 "] {
        assert!(clear.contains(id), "{id}: {}", out.stdout);
    }
    let border = section(&out.stdout, "Borderline");
    assert!(
        border
            .contains("ITEM-C1  parked  score 0  no neighbours at all (time alone never archives)"),
        "{}",
        out.stdout
    );
    // A follow-up whose only finished neighbour is the loop that opened it.
    assert!(
        border
            .contains("OPEN-0003  open  score 0  nothing finished after it but where it came from"),
        "{}",
        out.stdout
    );
}

/// A store committed once, on a day before the window: git answers and nothing is recent.
fn commit_all(r: &Path) {
    git(r, &["init", "-q"], "2026-05-01");
    git(r, &["add", "-A"], "2026-05-01");
    git(r, &["commit", "-q", "-m", "the store"], "2026-05-01");
}

#[test]
fn without_git_the_dry_run_warns_and_apply_refuses() {
    let root = fixture();
    let r = &root.path;
    let before = read(r, "store/items/A1.md");
    let out = trailmark(r, &["sunset", "--today", TODAY]);
    expect(&out, 0, "the dry run still runs");
    let t = &out.stdout;
    // Under the header, before the groups, and on stderr: not a clause at the end of a line.
    let warning = t.find("warning: no git signals:").expect(t);
    assert!(warning < t.find("## Clear").unwrap(), "{t}");
    assert!(t.contains("is not in a git work tree"), "{t}");
    assert!(t.contains("more records look clear"), "{t}");
    assert!(t.contains("--without-git"), "{t}");
    assert!(
        out.stderr.contains("warning: no git signals:"),
        "{}",
        out.stderr
    );
    let out = trailmark(r, &["relevance", "ITEM-A1", "--today", TODAY]);
    assert!(
        out.stdout.contains("(no git signals)")
            && out
                .stdout
                .contains("is not in a git work tree; commits that changed its file"),
        "{}",
        out.stdout
    );

    let out = trailmark(
        r,
        &["sunset", "--apply", "--by", "author", "--today", TODAY],
    );
    expect(&out, 7, "apply refuses without git signals");
    assert!(out.stdout.is_empty(), "{}", out.stdout);
    let e = &out.stderr;
    assert!(e.contains("refused, nothing written"), "{e}");
    assert!(e.contains("is not in a git work tree"), "{e}");
    assert!(e.contains("top of a git work tree"), "{e}");
    assert!(e.contains("--without-git"), "{e}");
    assert_eq!(read(r, "store/items/A1.md"), before);

    // Asked for by name, it archives, and the evidence says the commits were not read.
    let out = trailmark(
        r,
        &[
            "sunset",
            "--apply",
            "--by",
            "author",
            "--without-git",
            "--today",
            TODAY,
        ],
    );
    expect(&out, 0, "apply --without-git");
    assert!(
        out.stdout.contains("warning: no git signals:"),
        "{}",
        out.stdout
    );
    assert!(out.stdout.contains("archived 2 records"), "{}", out.stdout);
    let a1 = read(r, "store/items/A1.md");
    assert!(a1.contains("status: archived"), "{a1}");
    assert!(
        a1.contains("- Commits: not read; there were no git signals."),
        "{a1}"
    );
    // No local path goes into the record.
    assert!(!a1.contains(&r.display().to_string()), "{a1}");
    expect(&trailmark(r, &["check"]), 0, "check");
}

#[test]
fn apply_refuses_when_the_root_is_not_the_top_of_the_work_tree() {
    let root = fixture();
    let r = &root.path;
    // The repository is one level up; trail.toml and the store live in `inner/`.
    std::fs::create_dir_all(r.join("inner")).unwrap();
    for name in ["trail.toml", "store"] {
        std::fs::rename(r.join(name), r.join("inner").join(name)).unwrap();
    }
    commit_all(r);
    let inner = r.join("inner");
    let out = trailmark(&inner, &["sunset", "--today", TODAY]);
    expect(&out, 0, "dry run");
    assert!(
        out.stdout
            .contains("(where trail.toml is) is not the top of its git work tree"),
        "{}",
        out.stdout
    );
    let out = trailmark(
        &inner,
        &["sunset", "--apply", "--by", "author", "--today", TODAY],
    );
    expect(&out, 7, "apply refuses");
    assert!(
        out.stderr.contains("not the top of its git work tree")
            && out.stderr.contains("--without-git"),
        "{}",
        out.stderr
    );
    assert!(!read(&inner, "store/items/A1.md").contains("archived"));
}

#[test]
fn at_the_top_of_the_work_tree_apply_needs_no_flag() {
    let root = fixture();
    let r = &root.path;
    commit_all(r);
    let out = trailmark(r, &["sunset", "--today", TODAY]);
    expect(&out, 0, "dry run");
    assert!(!out.stdout.contains("no git signals"), "{}", out.stdout);
    assert!(out.stderr.is_empty(), "{}", out.stderr);
    let out = trailmark(
        r,
        &["sunset", "--apply", "--by", "author", "--today", TODAY],
    );
    expect(&out, 0, "apply");
    assert!(out.stdout.contains("archived 2 records"), "{}", out.stdout);
    let a1 = read(r, "store/items/A1.md");
    assert!(
        a1.contains("- Commits citing it inside the window: 0."),
        "{a1}"
    );
}

#[test]
fn apply_refuses_when_git_is_not_on_the_path() {
    let root = fixture();
    let r = &root.path;
    commit_all(r);
    let empty = r.join("no-tools");
    std::fs::create_dir_all(&empty).unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_trailmark"))
            .arg("--root")
            .arg(r)
            .args(args)
            .env("PATH", &empty)
            .output()
            .unwrap()
    };
    let out = run(&["sunset", "--today", TODAY]);
    assert_eq!(out.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("warning: no git signals: git is not installed, or not on PATH"),
        "{stdout}"
    );
    let out = run(&["sunset", "--apply", "--by", "author", "--today", TODAY]);
    assert_eq!(out.status.code(), Some(7));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("git is not installed") && stderr.contains("--without-git"),
        "{stderr}"
    );
    assert!(!read(r, "store/items/A1.md").contains("archived"));
}

#[test]
fn citing_an_archived_record_is_c25_and_not_c15() {
    let root = fixture();
    let r = &root.path;
    let out = trailmark(
        r,
        &["set", "OPEN-0001", "status=archived", "--why", "set aside"],
    );
    expect(&out, 0, "archive by hand");
    // Written after the archive by hand, as a merge would bring it: it revived nothing.
    write(
        r,
        "store/discussions/0002.md",
        "---\nid: DSC-0002\ntype: discussion\ntitle: The follow-up again\ndate: 2999-01-01\nstatus: open\nfrom: author\nareas: [app]\nlinks: [OPEN-0001]\n---\nOPEN-0001 matters after all.\n",
    );
    let out = trailmark(r, &["check"]);
    expect(&out, 0, "a warning, not an error");
    let lines: Vec<&str> = out
        .stdout
        .lines()
        .filter(|l| l.contains("OPEN-0001"))
        .collect();
    assert_eq!(lines.len(), 1, "{}", out.stdout);
    assert!(
        lines[0].starts_with("discussions/0002.md: C25 warning: cites OPEN-0001, archived "),
        "{}",
        out.stdout
    );
    assert!(!out.stdout.contains("C15"), "{}", out.stdout);
    let out = trailmark(r, &["check", "--format", "json"]);
    assert!(
        out.stdout.contains(r#""code":"C25""#) && out.stdout.contains(r#""severity":"warning""#),
        "{}",
        out.stdout
    );
    // The help names the code and the way back.
    let out = trailmark::run(&["help".to_string(), "sunset".to_string()], "");
    assert!(
        out.stdout.contains("warns (C25)") && !out.stdout.contains("C15"),
        "{}",
        out.stdout
    );
}

/// A report that lists what was archived, or a finding that names an archived record, tells a
/// story about it: its text neither brings the record back nor draws C25. Its fields do, and
/// so does a link or a set. The mention still counts as a signal for relevance.
#[test]
fn a_mention_in_text_neither_revives_nor_warns() {
    let root = fixture();
    let r = &root.path;
    let out = trailmark(
        r,
        &["set", "OPEN-0001", "status=archived", "--why", "set aside"],
    );
    expect(&out, 0, "archive by hand");
    // A later review, through trail, whose findings name it in prose.
    expect(
        &trailmark(r, &["add", "review", "--for", "LOOP-A1"]),
        0,
        "add review",
    );
    let part = |name: &str, text: &str| {
        let path = r.join(format!("{name}.md"));
        std::fs::write(&path, text).unwrap();
        format!("{name}={}", path.display())
    };
    let parts = [
        part("findings", "OPEN-0001 was archived, and that holds.\n"),
        part("verdict", "go.\n"),
        part("read-and-run-no-change", "The loop's report.\n"),
        part("gates", "tests pass.\n"),
        part("not-verified", "Nothing else.\n"),
    ];
    let mut args = vec![
        "close",
        "REV-A1",
        "--verdict",
        "go",
        "--gates",
        "tests pass",
    ];
    for p in &parts {
        args.extend(["--part", p.as_str()]);
    }
    let out = trailmark(r, &args);
    expect(&out, 0, "close the review");
    assert!(!out.stderr.contains("revived"), "{}", out.stderr);
    assert!(read(r, "store/open/0001.md").contains("status: archived"));
    // The same mention written by hand, as a merge would bring it: no C25.
    write(
        r,
        "store/discussions/0002.md",
        "---\nid: DSC-0002\ntype: discussion\ntitle: A list\ndate: 2999-01-01\nstatus: open\nfrom: author\nareas: [app]\n---\nArchived: OPEN-0001.\n",
    );
    let out = trailmark(r, &["check"]);
    expect(&out, 0, "check");
    assert!(!out.stdout.contains("C25"), "{}", out.stdout);
    // It is still a mention: relevance counts it.
    let out = trailmark(r, &["relevance", "OPEN-0001"]);
    expect(&out, 0, "relevance");
    assert!(out.stdout.contains("DSC-0002"), "{}", out.stdout);
}

/// Low open items spread over many area sets fold into one line per set; when those
/// lines alone overflow the budget, they fold into a single count, and the index is
/// still written with every owner's item and every medium or high one listed.
#[test]
fn low_items_over_many_area_sets_fold_into_one_line() {
    let root = fixture();
    let areas = ["b", "c", "d", "e", "f", "g"];
    let mut toml = TOML.to_string();
    for area in areas {
        toml = toml.replace(
            "[sunset]",
            &format!("{area} = {{ keywords = [\"{area}word\"], paths = [] }}\n\n[sunset]"),
        );
    }
    for (i, area) in areas.iter().enumerate() {
        let n = format!("{:04}", i + 5);
        let rec = open(
            &n,
            &format!("A small thing in {area}"),
            "2026-06-20",
            "next-loop",
        )
        .replace("areas: [app]", &format!("areas: [app, {area}]"));
        write(&root.path, &format!("store/open/{n}.md"), &rec);
    }
    // The smallest budget the index fits in: there the low items are one line.
    let mut fitted = None;
    for budget in (20..600).step_by(2) {
        let with_budget = toml.replace(
            "[sunset]",
            &format!("[budgets]\nopen_index = {budget}\n\n[sunset]"),
        );
        write(&root.path, "trail.toml", &with_budget);
        if trailmark(&root.path, &["index"]).code == 0 {
            fitted = Some(read(&root.path, "store/index/open.md"));
            break;
        }
    }
    let open = fitted.expect("the index fits some budget");
    assert!(
        open.contains("OPEN-0002"),
        "the author's item is listed\n{open}"
    );
    assert!(
        open.contains("low open items (") && !open.contains("low open items in"),
        "folded into one line\n{open}"
    );
}
