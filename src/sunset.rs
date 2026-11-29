//! Relevance and sunset: connections keep a record alive; a record whose whole
//! neighbourhood is finished and that nobody has touched or named for a while is archived,
//! never deleted, and comes back as soon as something links to it again.
//!
//! The model, in four named signals and a few thresholds (`[sunset]` in trail.toml):
//!
//! - **touch**: the record's own last change (its `date`, `closed`, the dates its status notes
//!   carry, and the last commit that changed its file, sweeps of many files excluded) inside
//!   `window_days` scores `touch` points;
//! - **mentions**: each record dated inside the window that cites it scores `mention`;
//! - **commits**: each commit message inside the window that cites it scores `commit`;
//! - **live neighbours**: each record it links or that links it and is live (a status in
//!   `live`, or in `unfinished` and itself touched inside the window, or a running loop in
//!   another worktree) scores `live_neighbour`.
//!
//! Each count stops at `cap`. A score at `keep` or above keeps the record. A live neighbour
//! always keeps it. **Time alone never archives**: a record is clear for archiving only when
//! its score is 0, it is older than the window, no neighbour is unfinished, at least one
//! neighbour finished *after* it was written and is not where it came from (its origin, named
//! by `origin_fields`, closing says nothing: a follow-up's own loop always closes), and no
//! guard (a status, a field or a title word from trail.toml, a citation in code, or a
//! convention in force that names it) holds it. Archived and earlier neighbours count neither
//! way. Everything else that is not kept is borderline: for a person.
//!
//! Only item and open records are ever archived; rules and decisions are cited by code and
//! leave by `retire`. An archived record keeps its file, its text and its links; it leaves the
//! open index and the item queue, and `archived_from` names the status it returns to.

use crate::config::Sunset as Settings;
use crate::frontmatter::Value;
use crate::id::Id;
use crate::issue::Problem;
use crate::record::{self, Record};
use crate::scan;
use crate::store::Store;
use crate::util;
use crate::util::TM;
use std::collections::{BTreeMap, BTreeSet};

/// Days since 1970-01-01 for a `YYYY-MM-DD` date.
pub fn day_number(date: &str) -> Option<i64> {
    if date.len() < 10 || !util::valid_date(&date[..10]) || &date[..10] == "unknown" {
        return None;
    }
    let y: i64 = date[0..4].parse().ok()?;
    let m: i64 = date[5..7].parse().ok()?;
    let d: i64 = date[8..10].parse().ok()?;
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

/// The date `n` days before `date`.
fn days_before(date: &str, n: i64) -> String {
    let Some(z) = day_number(date) else {
        return date.to_string();
    };
    let z = z - n + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

fn first_date(s: &str) -> Option<String> {
    let head = s.get(..10)?;
    day_number(head).map(|_| head.to_string())
}

// ---------------------------------------------------------------------------------------
// The archived status: what `check` requires of it.

/// `archived` needs `archived_from` (a status of its type to return to) and a `## Sunset`
/// part (why it was archived); `archived_from` goes with `archived` only.
pub fn check_archived(rec: &Record) -> Vec<Problem> {
    let mut out = Vec::new();
    let from = rec.fm.get_str("archived_from");
    if rec.status() != "archived" {
        if from.is_some() {
            out.push(Problem::error(
                "C02",
                rec.rel.clone(),
                rec.field_line("archived_from"),
                "archived_from goes with status archived",
            ));
        }
        return out;
    }
    match from {
        None => out.push(Problem::error(
            "C02",
            rec.rel.clone(),
            rec.field_line("status"),
            "archived_from is required when status is archived",
        )),
        Some(f) => {
            let ok: Vec<&str> = crate::check::statuses(rec.type_name())
                .into_iter()
                .filter(|s| *s != "archived" && !record::is_tombstone(s))
                .collect();
            if !ok.contains(&f) {
                out.push(Problem::error(
                    "C02",
                    rec.rel.clone(),
                    rec.field_line("archived_from"),
                    format!("archived_from '{f}' not one of {}", ok.join(", ")),
                ));
            }
        }
    }
    let parts = record::parts_of(rec);
    if record::find_part(&parts, "sunset").is_none() {
        out.push(Problem::error(
            "C12",
            rec.rel.clone(),
            0,
            "an archived record needs a ## Sunset part (why, with its evidence)",
        ));
    }
    out
}

// ---------------------------------------------------------------------------------------
// The signals.

/// What one run reads once: git dates, commit citations, who cites whom.
pub struct Signals {
    pub today: String,
    pub window_start: String,
    /// Store-relative path → the newest commit date that changed it (sweeps excluded).
    file_dates: BTreeMap<String, String>,
    /// Id → the recent commits whose message cites it: (short hash, date).
    commits: BTreeMap<String, Vec<(String, String)>>,
    incoming: BTreeMap<String, BTreeSet<String>>,
    outgoing: BTreeMap<String, BTreeSet<String>>,
    /// Id → the running loops and reviews in other worktrees that cite it: (id, worktree).
    elsewhere: BTreeMap<String, Vec<(String, String)>>,
    /// Id → code places that cite it.
    code: BTreeMap<String, Vec<String>>,
    /// Id → the records paired with it through `pair_fields`, both ways.
    pairs: BTreeMap<String, BTreeSet<String>>,
    /// Why the git signals are absent (git missing, or the root not the top of a work tree),
    /// or `None` when git answered. Absent signals make more records look clear.
    pub git_absent: Option<String>,
}

impl Signals {
    pub fn git(&self) -> bool {
        self.git_absent.is_none()
    }
}

/// A record's body without its `## Sunset` parts: the evidence an archive wrote names the
/// run that archived it and the neighbours as they were, which are not connections.
fn without_sunset(body: &str) -> Option<String> {
    if !body.contains("## Sunset") {
        return None;
    }
    let mut out = String::new();
    let mut skipping = false;
    for line in body.lines() {
        if line.starts_with("## ") {
            skipping = line.trim_end() == "## Sunset";
        }
        if skipping {
            // Keep the line count so citation lines stay true.
            out.push('\n');
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    Some(out)
}

/// The ids a record names, in its link fields and its text (not its status notes, not its
/// `## Sunset` evidence).
pub fn refs_of(store: &Store, rec: &Record) -> BTreeSet<String> {
    let me = rec.id_str();
    let mut out = BTreeSet::new();
    let body_hits = match without_sunset(&rec.body) {
        Some(body) => {
            let mut bare = rec.clone();
            bare.body = body;
            scan::body_hits(store, &bare)
        }
        None => scan::body_hits(store, rec),
    };
    for hit in scan::field_hits(store, rec).into_iter().chain(body_hits) {
        if hit.ambiguous {
            continue;
        }
        for id in hit.ids {
            if id != me {
                out.insert(id);
            }
        }
    }
    out
}

/// The ids a record names in its link fields (`links`, `item`, `opened_by`, `learned`, …), not
/// in its text. Only these bring an archived record back, and only these draw C25. A loop's
/// report, a review or a note that mentions an archived record in its prose is telling a story
/// about it (a list of what a sweep archived, a finding that names one), not depending on it:
/// a mention in text revived what the report listed, so a report could not name its own
/// work. A mention still counts as a signal of relevance (`refs_of`).
pub fn field_refs_of(store: &Store, rec: &Record) -> BTreeSet<String> {
    let me = rec.id_str();
    scan::field_hits(store, rec)
        .into_iter()
        .filter(|hit| !hit.ambiguous)
        .flat_map(|hit| hit.ids)
        .filter(|id| *id != me)
        .collect()
}

pub fn gather(store: &Store, today: &str) -> Signals {
    let s = &store.config.sunset;
    let window_start = days_before(today, s.window_days);
    let mut incoming: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut outgoing: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for rec in &store.records {
        let from = rec.id_str();
        let refs = refs_of(store, rec);
        for to in &refs {
            incoming.entry(to.clone()).or_default().insert(from.clone());
        }
        outgoing.insert(from, refs);
    }
    let mut pairs: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for rec in &store.records {
        for f in &s.pair_fields {
            for v in rec.fm.strings(f) {
                if let Some(other) = Id::parse(v.trim()).map(|i| i.canonical()) {
                    pairs.entry(other.clone()).or_default().insert(rec.id_str());
                    pairs.entry(rec.id_str()).or_default().insert(other);
                }
            }
        }
    }
    let mut elsewhere: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for (rec, worktree) in crate::ledger::running_records_elsewhere(store) {
        for to in refs_of(store, &rec) {
            elsewhere
                .entry(to)
                .or_default()
                .push((rec.id_str(), worktree.clone()));
        }
    }
    let mut code: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for hit in store.code_hits().iter() {
        for id in &hit.ids {
            code.entry(id.clone())
                .or_default()
                .push(format!("{}:{}", hit.path, hit.line));
        }
    }
    let (file_dates, git_files) = file_dates(store, s.bulk_commit_files);
    let (commits, git_log) = commit_citations(store, &window_start, today);
    Signals {
        today: today.to_string(),
        window_start,
        file_dates,
        commits,
        incoming,
        outgoing,
        elsewhere,
        code,
        pairs,
        git_absent: if git_files && git_log {
            None
        } else {
            Some(crate::gitinfo::why_absent(&store.root))
        },
    }
}

fn file_dates(store: &Store, bulk: usize) -> (BTreeMap<String, String>, bool) {
    let mut out = BTreeMap::new();
    let args: Vec<String> = [
        "log",
        "--format=%x00%cs",
        "--name-only",
        "--",
        store.config.store_rel.as_str(),
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let Some(text) = crate::gitinfo::output(&store.root, &args) else {
        return (out, false);
    };
    let prefix = format!("{}/", store.config.store_rel.trim_end_matches('/'));
    let mut commits: Vec<(String, Vec<String>)> = Vec::new();
    for line in text.lines() {
        if let Some(date) = line.strip_prefix('\0') {
            commits.push((date.trim().to_string(), Vec::new()));
        } else if !line.trim().is_empty() {
            if let (Some(last), Some(rel)) = (commits.last_mut(), line.strip_prefix(&prefix)) {
                last.1.push(rel.to_string());
            }
        }
    }
    // Newest first: the first commit seen for a file is its last touch.
    for (date, files) in commits {
        if files.len() > bulk {
            continue;
        }
        for f in files {
            out.entry(f).or_insert_with(|| date.clone());
        }
    }
    (out, true)
}

fn commit_citations(
    store: &Store,
    since: &str,
    today: &str,
) -> (BTreeMap<String, Vec<(String, String)>>, bool) {
    let mut out: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    let args: Vec<String> = vec![
        "log".into(),
        format!("--since={since}T00:00:00"),
        "--format=%x00%h %cs%n%B".into(),
    ];
    let Some(text) = crate::gitinfo::output(&store.root, &args) else {
        return (out, false);
    };
    for block in text.split('\0').filter(|b| !b.trim().is_empty()) {
        let mut lines = block.lines();
        let head = lines.next().unwrap_or("");
        let (hash, date) = head.split_once(' ').unwrap_or((head, ""));
        if date < since || date > today {
            continue;
        }
        let message: String = lines.collect::<Vec<_>>().join("\n");
        let mut seen = BTreeSet::new();
        let ids = scan::id_regex();
        for m in ids.find_iter(&message) {
            let raw = m.as_str().split('#').next().unwrap_or("");
            if let Some(id) = Id::parse(raw) {
                let id = id.canonical();
                if store.get(&id).is_some() && seen.insert(id.clone()) {
                    out.entry(id)
                        .or_default()
                        .push((hash.to_string(), date.to_string()));
                }
            }
        }
    }
    (out, true)
}

/// A record's own last touch and where that date came from.
pub fn last_touch(sig: &Signals, rec: &Record) -> Option<(String, String)> {
    let mut best: Option<(String, String)> = None;
    let mut consider = |date: Option<String>, from: &str| {
        if let Some(d) = date {
            if d.as_str() <= sig.today.as_str()
                && best.as_ref().map(|(b, _)| d > *b).unwrap_or(true)
            {
                best = Some((d, from.to_string()));
            }
        }
    };
    for key in ["date", "started", "closed", "updated"] {
        consider(rec.fm.get_str(key).and_then(first_date), key);
    }
    // Archiving is not a touch: the note an archive wrote does not make the record look
    // fresh (so `relevance` can say what it would be if it came back).
    let not_archive = |n: &String| !n.contains("→ archived");
    consider(
        rec.fm
            .get_str("status_note")
            .map(|n| n.to_string())
            .filter(not_archive)
            .and_then(|n| first_date(&n)),
        "status_note",
    );
    for note in rec.fm.strings("status_history") {
        if not_archive(&note) {
            consider(first_date(&note), "status_history");
        }
    }
    consider(sig.file_dates.get(&rec.rel).cloned(), "commit");
    best
}

/// The date a citing record speaks from: when it was written or closed, not when a sweep
/// last edited its status.
fn spoken(rec: &Record) -> Option<String> {
    let a = rec.fm.get_str("date").and_then(first_date);
    let b = rec.fm.get_str("closed").and_then(first_date);
    a.max(b)
}

#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Live(String),
    Stale(String),
    /// Finished after the record was written, and not where it came from: the work around it
    /// moved on. Only these count toward "every neighbour finished".
    Finished(String),
    /// Finished, but it is the record's origin (or paired with it), or it finished before the
    /// record was written: a follow-up's own loop always closes, and an older record it cites
    /// is context. It says nothing about moving past the record, so it counts neither way.
    Earlier(String),
    /// Archived itself: set aside, not finished. It keeps nothing alive, but it is not "moved
    /// past" either, so like an unfinished neighbour it holds the record out of the clear
    /// group (otherwise one run's archives would make the next run's neighbourhoods finished).
    Archived,
    Convention,
}

fn state_of(settings: &Settings, sig: &Signals, rec: &Record) -> State {
    let status = rec.status();
    if settings.conventions.iter().any(|t| t == rec.type_name()) {
        return State::Convention;
    }
    if status == "archived" {
        return State::Archived;
    }
    if settings.live.iter().any(|s| s == status) {
        return State::Live(status.to_string());
    }
    if settings.unfinished.iter().any(|s| s == status) {
        return match last_touch(sig, rec) {
            Some((d, _)) if d >= sig.window_start => State::Live(format!("{status}, touched {d}")),
            Some((d, _)) => State::Stale(format!("{status}, untouched since {d}")),
            None => State::Stale(format!("{status}, no date")),
        };
    }
    State::Finished(status.to_string())
}

const ARCHIVED_IT: &str = "the run that archived it";

/// What a finished neighbour can be that says nothing about moving past a record, by id: where
/// the record came from (the ids its `origin_fields` name) and the runs that archived it (named
/// in its archive notes; their reports name it), each with the records paired with it through
/// `pair_fields` (a loop and its review), either way.
pub fn origin_of(sig: &Signals, rec: &Record, settings: &Settings) -> BTreeMap<String, String> {
    let canon = |raw: &str| Id::parse(raw.trim()).map(|i| i.canonical());
    let mut out: BTreeMap<String, String> = BTreeMap::new();
    let mut add = |id: String, why: &str| {
        for paired in sig.pairs.get(&id).into_iter().flatten() {
            out.entry(paired.clone()).or_insert_with(|| why.to_string());
        }
        out.entry(id).or_insert_with(|| why.to_string());
    };
    for v in settings
        .origin_fields
        .iter()
        .flat_map(|f| rec.fm.strings(f))
    {
        if let Some(id) = canon(&v) {
            add(id, "where it came from");
        }
    }
    for v in archivers(rec) {
        if let Some(id) = canon(&v) {
            add(id, ARCHIVED_IT);
        }
    }
    out.remove(&rec.id_str());
    out
}

/// A neighbour's state as seen from `rec`: a finished neighbour that is its origin, or that
/// finished before `rec` was written, is `Earlier`.
fn neighbour_state(
    settings: &Settings,
    sig: &Signals,
    other: &Record,
    origin: &BTreeMap<String, String>,
    own_date: Option<&str>,
) -> State {
    let state = state_of(settings, sig, other);
    if origin
        .get(&other.id_str())
        .map(|w| w == ARCHIVED_IT)
        .unwrap_or(false)
    {
        // The run that archived it keeps nothing alive and moved nothing on.
        if let State::Live(w) | State::Stale(w) | State::Finished(w) = &state {
            return State::Earlier(format!("{w}, {ARCHIVED_IT}"));
        }
    }
    match state {
        State::Finished(w) => {
            if let Some(why) = origin.get(&other.id_str()) {
                return State::Earlier(format!("{w}, {why}"));
            }
            match (spoken(other), own_date) {
                // Strictly after: a record of the same day is its context more often than not
                // (the deploy it was written during, the loop that wrote it).
                (Some(d), Some(o)) if d.as_str() <= o => {
                    State::Earlier(format!("{w}, {d}, not after it"))
                }
                (None, _) => State::Earlier(format!("{w}, no date")),
                _ => State::Finished(w),
            }
        }
        st => st,
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Verdict {
    Clear,
    Borderline,
    Keep,
    /// Not of a type or status `[sunset]` archives; scored all the same.
    NotCandidate,
}

pub struct Assessment {
    pub id: String,
    pub type_name: String,
    pub status: String,
    pub title: String,
    pub touch: Option<(String, String)>,
    pub age: Option<i64>,
    /// (citing id, its date, recent, its status)
    pub mentions: Vec<(String, Option<String>, bool, String)>,
    pub commits: Vec<(String, String)>,
    pub neighbours: Vec<(String, State)>,
    pub code: Vec<String>,
    pub guards: Vec<String>,
    pub points: Vec<(&'static str, i64, String)>,
    pub score: i64,
    pub verdict: Verdict,
    pub reason: String,
}

impl Assessment {
    fn count(&self, f: impl Fn(&State) -> bool) -> usize {
        self.neighbours.iter().filter(|(_, s)| f(s)).count()
    }
    pub fn live(&self) -> usize {
        self.count(|s| matches!(s, State::Live(_)))
    }
    pub fn stale(&self) -> usize {
        self.count(|s| matches!(s, State::Stale(_)))
    }
    pub fn finished(&self) -> usize {
        self.count(|s| matches!(s, State::Finished(_)))
    }
    pub fn earlier(&self) -> usize {
        self.count(|s| matches!(s, State::Earlier(_)))
    }
    pub fn archived(&self) -> usize {
        self.count(|s| matches!(s, State::Archived))
    }
}

/// The `guard_words` a title holds, as guard lines.
pub fn title_guards(s: &Settings, title: &str) -> Vec<String> {
    let words: BTreeSet<String> = title
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| w.to_string())
        .collect();
    s.guard_words
        .iter()
        .filter(|w| words.contains(*w))
        .map(|w| format!("its title says '{w}'"))
        .collect()
}

pub fn is_candidate(settings: &Settings, rec: &Record) -> bool {
    settings.types.iter().any(|t| t == rec.type_name())
        && settings.candidates.iter().any(|s| s == rec.status())
}

pub fn assess(store: &Store, sig: &Signals, rec: &Record) -> Assessment {
    let s = &store.config.sunset;
    let id = rec.id_str();
    let today = day_number(&sig.today).unwrap_or(0);
    let touch = last_touch(sig, rec);
    let age = touch
        .as_ref()
        .and_then(|(d, _)| day_number(d))
        .map(|d| today - d);
    let touched_recently = touch
        .as_ref()
        .map(|(d, _)| *d >= sig.window_start)
        .unwrap_or(false);

    let origin = origin_of(sig, rec, s);
    let mut mentions = Vec::new();
    for from in sig.incoming.get(&id).into_iter().flatten() {
        let Some(other) = store.get(from) else {
            continue;
        };
        // The run that archived it names it in its report; that is not a discussion of it.
        if origin.get(from).map(|w| w == ARCHIVED_IT).unwrap_or(false) {
            continue;
        }
        // An archived record speaks for nothing: its own Sunset part names its neighbours.
        if other.status() == "archived" {
            continue;
        }
        let when = spoken(other);
        let recent = when
            .as_ref()
            .map(|d| *d >= sig.window_start && *d <= sig.today)
            .unwrap_or(false);
        mentions.push((from.clone(), when, recent, other.status().to_string()));
    }
    mentions.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));

    let commits = sig.commits.get(&id).cloned().unwrap_or_default();

    let mut ids: BTreeSet<String> = sig.outgoing.get(&id).cloned().unwrap_or_default();
    ids.extend(sig.incoming.get(&id).into_iter().flatten().cloned());
    let own_date = rec.fm.get_str("date").and_then(first_date);
    let mut neighbours: Vec<(String, State)> = ids
        .into_iter()
        .filter_map(|n| {
            store
                .get(&n)
                .map(|r| (n, neighbour_state(s, sig, r, &origin, own_date.as_deref())))
        })
        .collect();
    for (other, worktree) in sig.elsewhere.get(&id).into_iter().flatten() {
        neighbours.retain(|(n, _)| n != other);
        neighbours.push((other.clone(), State::Live(format!("running in {worktree}"))));
    }
    neighbours.sort_by(|a, b| a.0.cmp(&b.0));

    let code = sig.code.get(&id).cloned().unwrap_or_default();

    let mut guards = Vec::new();
    // An archived record is judged as the status it would return to.
    let as_status = if rec.status() == "archived" {
        return_status(rec)
    } else {
        rec.status().to_string()
    };
    if s.guard_statuses.contains(&as_status) {
        let on = rec
            .fm
            .get_str("waiting_on")
            .map(|w| format!(" (on {w})"))
            .unwrap_or_default();
        guards.push(format!("status {as_status}{on}"));
    }
    for (k, v) in &s.guard_fields {
        if rec.fm.strings(k).iter().any(|x| x == v) {
            guards.push(format!("{k} is {v}"));
        }
    }
    guards.extend(title_guards(s, rec.title()));
    if !code.is_empty() {
        guards.push(format!("cited in code ({})", code[0]));
    }
    // A convention in force that names it (a decision that chose it, a rule that points at
    // it) is the same kind of hold as code that cites it.
    for from in sig.incoming.get(&id).into_iter().flatten() {
        if let Some(c) = store.get(from) {
            if s.conventions.iter().any(|t| t == c.type_name()) && c.status() == "active" {
                guards.push(format!("named by {from}, an active {}", c.type_name()));
            }
        }
    }

    let cap = s.cap.max(0) as usize;
    let recent_mentions = mentions.iter().filter(|m| m.2).count();
    let live = neighbours
        .iter()
        .filter(|(_, st)| matches!(st, State::Live(_)))
        .count();
    let mut points: Vec<(&'static str, i64, String)> = Vec::new();
    points.push((
        "touch",
        if touched_recently { s.touch } else { 0 },
        format!("{} per own touch inside the window", s.touch),
    ));
    points.push((
        "mentions",
        recent_mentions.min(cap) as i64 * s.mention,
        format!("{} per recent citing record, at most {cap}", s.mention),
    ));
    points.push((
        "commits",
        commits.len().min(cap) as i64 * s.commit,
        format!("{} per recent commit citing it, at most {cap}", s.commit),
    ));
    points.push((
        "neighbours",
        live.min(cap) as i64 * s.live_neighbour,
        format!("{} per live neighbour, at most {cap}", s.live_neighbour),
    ));
    let score: i64 = points.iter().map(|p| p.1).sum();

    let mut a = Assessment {
        id,
        type_name: rec.type_name().to_string(),
        status: rec.status().to_string(),
        title: rec.title().to_string(),
        touch,
        age,
        mentions,
        commits,
        neighbours,
        code,
        guards,
        points,
        score,
        verdict: Verdict::Keep,
        reason: String::new(),
    };
    let (verdict, reason) = judge(s, &a, touched_recently);
    a.verdict = if is_candidate(s, rec) {
        verdict.clone()
    } else {
        Verdict::NotCandidate
    };
    a.reason = if a.verdict == Verdict::NotCandidate && a.status == "archived" {
        let back = match verdict {
            Verdict::Clear => "clear",
            Verdict::Borderline => "borderline",
            _ => "keep",
        };
        format!(
            "already archived; a new link or a `{TM} set` brings it back (back as {as_status} it would be {back}: {reason})"
        )
    } else if a.verdict == Verdict::NotCandidate {
        format!(
            "status {} of a {} is not archived by sunset ([sunset] types, candidates)",
            a.status, a.type_name
        )
    } else {
        reason
    };
    a
}

fn judge(s: &Settings, a: &Assessment, touched_recently: bool) -> (Verdict, String) {
    let live = a.live();
    if live > 0 {
        return (
            Verdict::Keep,
            format!("{live} live neighbour{}", plural(live)),
        );
    }
    if a.score >= s.keep {
        return (Verdict::Keep, format!("score {} ≥ {}", a.score, s.keep));
    }
    if !a.guards.is_empty() {
        return (Verdict::Borderline, a.guards.join("; "));
    }
    if a.score > 0 || touched_recently {
        let mut why = Vec::new();
        if touched_recently {
            why.push("touched inside the window".to_string());
        }
        let m = a.mentions.iter().filter(|m| m.2).count();
        if m > 0 {
            why.push(format!("{m} recent mention{}", plural(m)));
        }
        if !a.commits.is_empty() {
            why.push(format!(
                "{} recent commit{}",
                a.commits.len(),
                plural(a.commits.len())
            ));
        }
        return (Verdict::Borderline, why.join("; "));
    }
    if a.stale() + a.archived() > 0 {
        // "Every neighbour finished" means every one: an unfinished or archived neighbour,
        // however old, is something around it that nobody has moved past either.
        let n = a.stale() + a.archived();
        return (
            Verdict::Borderline,
            format!(
                "{n} unfinished or archived neighbour{} (not everything around it finished)",
                plural(n)
            ),
        );
    }
    if a.finished() == 0 {
        // Time alone never archives: nothing around it finished after it was written, so
        // nothing says we moved on. Its own origin closing does not count.
        let why = if a.neighbours.is_empty() {
            "no neighbours at all (time alone never archives)".to_string()
        } else if a.earlier() > 0 {
            format!(
                "nothing finished after it but where it came from or older records ({}) (time alone never archives)",
                a.earlier()
            )
        } else {
            "no finished neighbour (time alone never archives)".to_string()
        };
        return (Verdict::Borderline, why);
    }
    let age = a
        .age
        .map(|d| format!("untouched {d} days"))
        .unwrap_or_else(|| "no date".into());
    let mut why = format!(
        "{age}; {} neighbour{} finished after it",
        a.finished(),
        plural(a.finished())
    );
    why.push_str("; no recent mention or commit");
    (Verdict::Clear, why)
}

fn plural(n: usize) -> &'static str {
    if n == 1 {
        ""
    } else {
        "s"
    }
}

fn list_cut(items: &[String], n: usize) -> String {
    let mut out = items
        .iter()
        .take(n)
        .cloned()
        .collect::<Vec<_>>()
        .join(" · ");
    if items.len() > n {
        out.push_str(&format!(" · +{} more", items.len() - n));
    }
    out
}

fn verdict_word(v: &Verdict) -> &'static str {
    match v {
        Verdict::Clear => "clear (sunset --apply archives it)",
        Verdict::Borderline => "borderline (for a person to decide)",
        Verdict::Keep => "keep",
        Verdict::NotCandidate => "not a candidate",
    }
}

/// `trailmark relevance <id>`: every signal, its points, and the verdict.
pub fn render(store: &Store, sig: &Signals, a: &Assessment) -> String {
    let s = &store.config.sunset;
    let mut out = format!(
        "{}  {}  {}  {}\n",
        a.id,
        a.type_name,
        a.status,
        util::cut_words(&a.title, 100)
    );
    out.push_str(&format!(
        "score {} (keeps at {}; window {} days, {} to {}) → {}: {}\n",
        a.score,
        s.keep,
        s.window_days,
        sig.window_start,
        sig.today,
        verdict_word(&a.verdict),
        a.reason
    ));
    let pts = |name: &str| {
        a.points
            .iter()
            .find(|p| p.0 == name)
            .map(|p| format!("+{}  ({})", p.1, p.2))
            .unwrap_or_default()
    };
    let touch = match (&a.touch, a.age) {
        (Some((d, from)), Some(age)) => format!("{d} ({from}), {age} days ago"),
        _ => "no date".into(),
    };
    out.push_str(&format!("  touch       {touch}   {}\n", pts("touch")));
    let recent = a.mentions.iter().filter(|m| m.2).count();
    out.push_str(&format!(
        "  mentions    {} citing record{}, {recent} dated inside the window   {}\n",
        a.mentions.len(),
        plural(a.mentions.len()),
        pts("mentions")
    ));
    if !a.mentions.is_empty() {
        let lines: Vec<String> = a
            .mentions
            .iter()
            .map(|(id, d, _, st)| format!("{id} {} {st}", d.as_deref().unwrap_or("no date")))
            .collect();
        out.push_str(&format!("              {}\n", list_cut(&lines, 6)));
    }
    out.push_str(&format!(
        "  commits     {} citing it inside the window{}   {}\n",
        a.commits.len(),
        if sig.git() { "" } else { " (no git signals)" },
        pts("commits")
    ));
    if let Some(why) = &sig.git_absent {
        out.push_str(&format!(
            "              {why}; commits that changed its file are not read either, so the score may be too low\n"
        ));
    }
    if !a.commits.is_empty() {
        let lines: Vec<String> = a.commits.iter().map(|(h, d)| format!("{h} {d}")).collect();
        out.push_str(&format!("              {}\n", list_cut(&lines, 6)));
    }
    let conventions = a.count(|s| matches!(s, State::Convention));
    out.push_str(&format!(
        "  neighbours  {}: {} live, {} stale, {} archived, {} finished after it; not counted: {} earlier or its origin, {conventions} convention{}   {}\n",
        a.neighbours.len(),
        a.live(),
        a.stale(),
        a.archived(),
        a.finished(),
        a.earlier(),
        plural(conventions),
        pts("neighbours")
    ));
    for (label, pick) in [
        ("live", 0),
        ("stale", 1),
        ("archived", 4),
        ("finished after it", 2),
        ("earlier or its origin", 3),
    ] {
        let lines: Vec<String> = a
            .neighbours
            .iter()
            .filter_map(|(id, st)| match (st, pick) {
                (State::Live(w), 0)
                | (State::Stale(w), 1)
                | (State::Finished(w), 2)
                | (State::Earlier(w), 3) => Some(format!("{id} ({w})")),
                (State::Archived, 4) => Some(id.clone()),
                _ => None,
            })
            .collect();
        if !lines.is_empty() {
            out.push_str(&format!("              {label}: {}\n", list_cut(&lines, 6)));
        }
    }
    if !a.code.is_empty() {
        out.push_str(&format!(
            "  code        cited {} time{}: {}\n",
            a.code.len(),
            plural(a.code.len()),
            list_cut(&a.code, 3)
        ));
    }
    out.push_str(&format!(
        "  guards      {}\n",
        if a.guards.is_empty() {
            "none".to_string()
        } else {
            a.guards.join("; ")
        }
    ));
    out
}

/// One line of a sunset listing.
pub fn line(a: &Assessment) -> String {
    format!(
        "{}  {}  score {}  {}  — {}\n",
        a.id,
        a.status,
        a.score,
        a.reason,
        util::cut_words(&a.title, 90)
    )
}

/// The `## Sunset` part an archive writes: the date, who, why, and the evidence.
pub fn evidence(store: &Store, sig: &Signals, a: &Assessment, why: &str, by: &str) -> String {
    let s = &store.config.sunset;
    let mut out = format!("{}, by {by}: {why}\n\n", sig.today);
    out.push_str(&format!(
        "- Score {} (keeps at {}; window {} days to {}).\n",
        a.score, s.keep, s.window_days, sig.today
    ));
    match (&a.touch, a.age) {
        (Some((d, from)), Some(age)) => {
            out.push_str(&format!("- Last touch: {d} ({from}), {age} days before.\n"))
        }
        _ => out.push_str("- Last touch: no date.\n"),
    }
    let recent = a.mentions.iter().filter(|m| m.2).count();
    out.push_str(&format!(
        "- Mentions: {} citing record{}, {recent} dated inside the window.\n",
        a.mentions.len(),
        plural(a.mentions.len())
    ));
    match &sig.git_absent {
        None => out.push_str(&format!(
            "- Commits citing it inside the window: {}.\n",
            a.commits.len()
        )),
        // The reason names local paths, which do not belong in a record.
        Some(_) => out.push_str("- Commits: not read; there were no git signals.\n"),
    }
    let named: Vec<String> = a
        .neighbours
        .iter()
        .filter_map(|(id, st)| match st {
            State::Live(w) => Some(format!("{id} live ({w})")),
            State::Stale(w) => Some(format!("{id} ({w})")),
            State::Finished(w) => Some(format!("{id} {w}")),
            State::Earlier(w) => Some(format!("{id} ({w}; not counted)")),
            State::Archived => Some(format!("{id} archived")),
            State::Convention => None,
        })
        .collect();
    out.push_str(&format!(
        "- Neighbours: {} live, {} stale or archived, {} finished after it{}.\n",
        a.live(),
        a.stale() + a.archived(),
        a.finished(),
        if named.is_empty() {
            String::new()
        } else {
            format!(": {}", list_cut(&named, 8))
        }
    ));
    out.push_str(
        &format!("\nArchived, not deleted: a new record that links to it, or `{TM} set` on it, brings it back to its earlier status.\n"),
    );
    out
}

// ---------------------------------------------------------------------------------------
// Writes: archive and revive. The callers (mutate.rs) validate and commit.

fn push_note(rec: &mut Record, note: String) {
    if let Some(earlier) = rec.fm.get_str("status_note").map(|s| s.to_string()) {
        let mut history = rec.fm.strings("status_history");
        history.push(earlier);
        rec.fm.set(
            "status_history",
            Value::List(history.into_iter().map(Value::String).collect()),
        );
    }
    rec.fm.set("status_note", Value::String(note));
}

/// Archive `rec`: its status moves to `archived`, `archived_from` keeps the old one, the
/// note says why, and a `## Sunset` part carries the evidence.
pub fn archive(rec: &mut Record, today: &str, why: &str, part: &str, by: Option<&str>) {
    let from = rec.status().to_string();
    rec.fm.set("status", Value::String("archived".into()));
    rec.fm.set("archived_from", Value::String(from.clone()));
    rec.fm
        .keys
        .retain(|(k, _)| k != "waiting_on" || from == "waiting");
    let mut note = format!("{today} {from} → archived: {why}");
    if let Some(b) = by {
        note.push_str(&format!(" (by {b})"));
    }
    push_note(rec, note);
    if !rec.body.ends_with('\n') {
        rec.body.push('\n');
    }
    rec.body
        .push_str(&format!("\n## Sunset\n{}", part.trim_end()));
    rec.body.push('\n');
    crate::mutate::sync(rec);
}

/// The status an archived record returns to.
pub fn return_status(rec: &Record) -> String {
    rec.fm
        .get_str("archived_from")
        .map(|s| s.to_string())
        .unwrap_or_else(|| {
            if rec.type_name() == "open" {
                "open".into()
            } else {
                "parked".into()
            }
        })
}

/// The next free place at the end of the item queue.
pub fn next_order(store: &Store) -> i64 {
    store
        .records
        .iter()
        .filter(|r| r.type_name() == "item")
        .filter_map(|r| match r.fm.get("order") {
            Some(Value::Int(n)) => Some(*n),
            Some(Value::String(s)) => s.parse().ok(),
            _ => None,
        })
        .max()
        .unwrap_or(0)
        + 1
}

/// Bring an archived record back to its earlier status, with a note. Returns that status.
pub fn revive(rec: &mut Record, today: &str, why: &str, by: Option<&str>, order: i64) -> String {
    let to = return_status(rec);
    rec.fm.set("status", Value::String(to.clone()));
    rec.fm.keys.retain(|(k, _)| k != "archived_from");
    if to == "queued" && rec.fm.get("order").is_none() {
        rec.fm.set("order", Value::Int(order));
    }
    if to == "waiting" && rec.fm.get("waiting_on").is_none() {
        rec.fm.set("waiting_on", Value::String("author".into()));
    }
    let mut note = format!("{today} archived → {to}: revived: {why}");
    if let Some(b) = by {
        note.push_str(&format!(" (by {b})"));
    }
    push_note(rec, note);
    crate::mutate::sync(rec);
    to
}

/// Every run that ever archived the record, from the notes `archive` wrote.
fn archivers(rec: &Record) -> Vec<String> {
    let mut notes = rec.fm.strings("status_history");
    notes.extend(rec.fm.get_str("status_note").map(|s| s.to_string()));
    notes
        .iter()
        .filter(|n| n.contains("→ archived"))
        .filter_map(|n| {
            let start = n.rfind("(by ")?;
            Some(n[start + 4..].trim_end_matches(')').to_string())
        })
        .collect()
}

/// Whether `by` is a run that archived `target`, or a record paired with one (its review):
/// their reports name what they archived without bringing it back.
fn made_the_archive(store: &Store, target: &Record, by: &Record) -> bool {
    let runs = archivers(target);
    let me = by.id_str();
    if runs.contains(&me) {
        return true;
    }
    store.config.sunset.pair_fields.iter().any(|f| {
        by.fm.strings(f).iter().any(|v| {
            Id::parse(v.trim())
                .map(|i| runs.contains(&i.canonical()))
                .unwrap_or(false)
        })
    })
}

/// C25: a record written after an archive that names the archived record did not bring it
/// back when it came by another road (a merge, a branch that knew it open, a hand edit): `check`
/// says so, with the command that does.
pub fn check_cited_after_archive(store: &Store) -> Vec<Problem> {
    let mut when: BTreeMap<String, String> = BTreeMap::new();
    for r in store.records.iter().filter(|r| r.status() == "archived") {
        let mut notes = r.fm.strings("status_history");
        notes.extend(r.fm.get_str("status_note").map(|s| s.to_string()));
        if let Some(d) = notes
            .iter()
            .filter(|n| n.contains("→ archived"))
            .filter_map(|n| first_date(n))
            .max()
        {
            when.insert(r.id_str(), d);
        }
    }
    let Some(earliest) = when.values().min().cloned() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for rec in &store.records {
        if rec.status() == "archived" {
            continue;
        }
        let Some(said) = spoken(rec) else { continue };
        if said <= earliest {
            continue;
        }
        for id in field_refs_of(store, rec) {
            let Some(archived_on) = when.get(&id) else {
                continue;
            };
            let Some(target) = store.get(&id) else {
                continue;
            };
            if said > *archived_on && !made_the_archive(store, target, rec) {
                out.push(Problem::warning(
                    "C25",
                    rec.rel.clone(),
                    0,
                    format!(
                        "cites {id}, archived {archived_on}; written after the archive, it did not bring it back (a merge or a hand edit): {TM} set {id} --why \"<why>\" brings it back, or leave it archived if the mention needs nothing"
                    ),
                ));
            }
        }
    }
    out
}

/// After a write, revive every archived record that a new or changed record now names and
/// did not name before. Returns (id, status it returned to, the record that named it).
pub fn revive_new_refs(before: &Store, next: &mut Store) -> Vec<(String, String, String)> {
    let mut wake: Vec<(String, String)> = Vec::new();
    for rec in &next.records {
        let old = before.records.iter().find(|r| r.rel == rec.rel);
        if old.map(|r| r.raw == rec.raw).unwrap_or(false) || rec.status() == "archived" {
            continue;
        }
        let was = old.map(|r| field_refs_of(before, r)).unwrap_or_default();
        for id in field_refs_of(next, rec).difference(&was) {
            let Some(target) = next.get(id) else { continue };
            if target.status() != "archived" {
                continue;
            }
            if made_the_archive(next, target, rec) {
                continue;
            }
            if !wake.iter().any(|(t, _)| t == id) {
                wake.push((id.clone(), rec.id_str()));
            }
        }
    }
    let today = util::today_utc();
    let mut out = Vec::new();
    for (id, by) in wake {
        let order = next_order(next);
        if let Some(rec) = next.records.iter_mut().find(|r| r.id_str() == id) {
            let to = revive(rec, &today, &format!("{by} links to it"), Some(&by), order);
            out.push((id, to, by));
        }
    }
    if !out.is_empty() {
        next.invalidate();
    }
    out
}

/// The lines a write prints for an archived record that a new or changed record now names in
/// its text only: the mention stays a mention, and the line says how to bring it back.
pub fn mentioned_lines(before: &Store, after: &Store) -> String {
    let mut out = String::new();
    for rec in &after.records {
        let old = before.records.iter().find(|r| r.rel == rec.rel);
        if old.map(|r| r.raw == rec.raw).unwrap_or(false) || rec.status() == "archived" {
            continue;
        }
        let was = old.map(|r| refs_of(before, r)).unwrap_or_default();
        let fields = field_refs_of(after, rec);
        for id in refs_of(after, rec).difference(&was) {
            if fields.contains(id) {
                continue;
            }
            let Some(target) = after.get(id) else {
                continue;
            };
            if target.status() != "archived" || made_the_archive(after, target, rec) {
                continue;
            }
            let me = rec.id_str();
            out.push_str(&format!(
                "{me} names {id} (archived) in its text, which leaves it archived; `{TM} link {me} {id} --rel links` or `{TM} set {id} --why \"<why>\"` brings it back\n"
            ));
        }
    }
    out
}

/// The lines a write prints for the records it brought back.
pub fn revived_lines(before: &Store, after: &Store) -> String {
    let mut out = String::new();
    for rec in &after.records {
        if let Some(old) = before.get(&rec.id_str()) {
            if old.status() == "archived" && rec.status() != "archived" {
                out.push_str(&format!(
                    "revived {} (archived → {})\n",
                    rec.id_str(),
                    rec.status()
                ));
            }
        }
    }
    out
}

/// The archived records, for `find --archived` and the indexes.
pub fn archived_count(store: &Store, type_name: &str) -> usize {
    store
        .records
        .iter()
        .filter(|r| r.type_name() == type_name && r.status() == "archived")
        .count()
}

/// `today`, or the `--today` a caller passed (to reproduce a run).
pub fn today_or(arg: Option<String>) -> Result<String, String> {
    match arg {
        None => Ok(util::today_utc()),
        Some(d) if day_number(&d).is_some() && d.len() == 10 => Ok(d),
        Some(d) => Err(format!("--today {d}: expected YYYY-MM-DD")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_numbers_round_trip() {
        assert_eq!(day_number("1970-01-01"), Some(0));
        assert_eq!(
            day_number("2026-03-01").unwrap() - day_number("2026-02-28").unwrap(),
            1
        );
        assert_eq!(days_before("2026-03-01", 1), "2026-02-28");
        assert_eq!(days_before("2026-01-10", 21), "2025-12-20");
        assert_eq!(day_number("unknown"), None);
    }
}
