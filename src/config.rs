use crate::id::{AliasPattern, IdScheme};
use regex::Regex;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Area {
    pub keywords: Vec<String>,
    /// Accepted on an area so a project can name the paths it covers. The scanner reads `[code]`.
    #[allow(dead_code)]
    pub paths: Vec<String>,
    /// `paths = []`, said on purpose: this area holds no code, so its rules protect no line.
    pub no_code: bool,
}

#[derive(Clone, Debug)]
pub struct Budgets {
    pub core: usize,
    pub context_default: usize,
    pub context_max: usize,
    /// `trailmark terms`: the whole term index an agent reads before `--terms`.
    pub terms: usize,
    pub rules_area_index: usize,
    pub hot_rules: usize,
    pub open_index: usize,
    pub decisions_index: usize,
    pub loops_index: usize,
    pub deploys_index: usize,
    pub items_index: usize,
    /// `index/start.md`: the pointer a harness's own memory index can be replaced with.
    pub start_index: usize,
    pub record_warn: BTreeMap<String, usize>,
    /// Lines of most-cited rules in the core. The rest is in `index/rules-hot.md`.
    pub core_hot_rules: usize,
    /// Fold an area index that cannot list every rule (top-cited lines, then a count)
    /// instead of failing. Off by default, as the spec says; a host turns it on in
    /// `trail.toml` and `trailmark index` names every folded file.
    pub fold_rules_area: bool,
}

impl Default for Budgets {
    fn default() -> Self {
        let mut record_warn = BTreeMap::new();
        record_warn.insert("rule".into(), 2000);
        record_warn.insert("loop".into(), 10000);
        record_warn.insert("review".into(), 10000);
        Self {
            core: 2500,
            context_default: 8000,
            context_max: 20000,
            terms: 3200,
            rules_area_index: 3000,
            hot_rules: 1200,
            open_index: 2500,
            decisions_index: 3000,
            loops_index: 1500,
            deploys_index: 800,
            items_index: 4000,
            start_index: 400,
            record_warn,
            core_hot_rules: 15,
            fold_rules_area: false,
        }
    }
}

/// `[sunset]`: how relevance is scored and which records may be archived. Every key has a
/// default, so a `trail.toml` without the table behaves as before the feature; `sunset.rs`
/// explains the model.
#[derive(Clone, Debug)]
pub struct Sunset {
    /// A touch, a mention or a commit counts when it is at most this many days old.
    pub window_days: i64,
    /// Points for the record's own last touch inside the window.
    pub touch: i64,
    /// Points per recent record that cites it.
    pub mention: i64,
    /// Points per recent commit message that cites it.
    pub commit: i64,
    /// Points per live neighbour.
    pub live_neighbour: i64,
    /// Mentions, commits and live neighbours each count at most this many times.
    pub cap: i64,
    /// A score at or above this keeps the record.
    pub keep: i64,
    /// A commit that changes more record files than this is a sweep, not a touch of each.
    pub bulk_commit_files: usize,
    /// The record types that can be archived.
    pub types: Vec<String>,
    /// The statuses that make a record of those types a candidate.
    pub candidates: Vec<String>,
    /// A neighbour in one of these statuses is live: it always keeps the record.
    pub live: Vec<String>,
    /// A neighbour in one of these statuses is live only when it was itself touched inside
    /// the window; untouched, it is listed as stale and keeps nothing.
    pub unfinished: Vec<String>,
    /// Record types that are conventions (rules, decisions): a link to one is neither a live
    /// nor a finished neighbour, and one in force that names a record guards it.
    pub conventions: Vec<String>,
    /// `field=value` pairs that make a record borderline at most (`owner=author`). A list
    /// field matches when any of its values does.
    pub guard_fields: Vec<(String, String)>,
    /// Statuses that make a record borderline at most (`waiting`: it waits on someone's act).
    pub guard_statuses: Vec<String>,
    /// Words in a title that make a record borderline at most.
    pub guard_words: Vec<String>,
    /// Fields that name where a record came from (`opened_by`). That record, and the records
    /// paired with it through `pair_fields`, finishing says nothing about moving past it: a
    /// follow-up's own loop always closes.
    pub origin_fields: Vec<String>,
    /// Fields that pair two records as one piece of work (a review's `reviews: [LOOP-X]`).
    pub pair_fields: Vec<String>,
}

impl Default for Sunset {
    fn default() -> Self {
        let v = |xs: &[&str]| xs.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        Self {
            window_days: 21,
            touch: 3,
            mention: 1,
            commit: 1,
            live_neighbour: 2,
            cap: 3,
            keep: 2,
            bulk_commit_files: 25,
            types: v(&["item", "open"]),
            candidates: v(&["queued", "waiting", "parked", "open"]),
            live: v(&["running", "built"]),
            unfinished: v(&["queued", "waiting", "parked", "open", "triaged"]),
            conventions: v(&["rule", "decision", "fact", "charter"]),
            guard_fields: vec![
                ("owner".into(), "author".into()),
                ("severity".into(), "high".into()),
            ],
            guard_statuses: v(&["waiting"]),
            guard_words: Vec::new(),
            origin_fields: v(&["opened_by"]),
            pair_fields: v(&["reviews"]),
        }
    }
}

pub const SUNSET_KEYS: &[&str] = &[
    "window_days",
    "touch",
    "mention",
    "commit",
    "live_neighbour",
    "cap",
    "keep",
    "bulk_commit_files",
    "types",
    "candidates",
    "live",
    "unfinished",
    "conventions",
    "guard_fields",
    "guard_statuses",
    "guard_words",
    "origin_fields",
    "pair_fields",
];

fn sunset_from(v: Option<&toml::Value>) -> Result<Sunset, String> {
    let mut s = Sunset::default();
    let Some(t) = v else { return Ok(s) };
    if !t.is_table() {
        return Err("trail.toml: sunset must be a table ([sunset])".into());
    }
    let int = |key: &str, d: i64| -> Result<i64, String> {
        match t.get(key) {
            None => Ok(d),
            Some(x) => x
                .as_integer()
                .filter(|n| *n >= 0)
                .ok_or_else(|| format!("trail.toml: sunset.{key} must be a whole number >= 0")),
        }
    };
    s.window_days = int("window_days", s.window_days)?;
    s.touch = int("touch", s.touch)?;
    s.mention = int("mention", s.mention)?;
    s.commit = int("commit", s.commit)?;
    s.live_neighbour = int("live_neighbour", s.live_neighbour)?;
    s.cap = int("cap", s.cap)?;
    s.keep = int("keep", s.keep)?.max(1);
    s.bulk_commit_files = int("bulk_commit_files", s.bulk_commit_files as i64)? as usize;
    let list = |key: &str, d: &mut Vec<String>| -> Result<(), String> {
        match t.get(key) {
            None => Ok(()),
            Some(x) if x.as_array().is_some_and(|a| a.iter().all(|i| i.is_str())) => {
                *d = string_list(Some(x));
                Ok(())
            }
            Some(_) => Err(format!(
                "trail.toml: sunset.{key} must be a list of strings"
            )),
        }
    };
    list("types", &mut s.types)?;
    list("candidates", &mut s.candidates)?;
    list("live", &mut s.live)?;
    list("unfinished", &mut s.unfinished)?;
    list("conventions", &mut s.conventions)?;
    list("guard_statuses", &mut s.guard_statuses)?;
    list("guard_words", &mut s.guard_words)?;
    list("origin_fields", &mut s.origin_fields)?;
    list("pair_fields", &mut s.pair_fields)?;
    s.guard_words = s.guard_words.iter().map(|w| w.to_lowercase()).collect();
    let mut pairs = Vec::new();
    list("guard_fields", &mut pairs)?;
    if t.get("guard_fields").is_some() {
        s.guard_fields.clear();
        for pair in pairs {
            let (k, val) = pair.split_once('=').ok_or_else(|| {
                format!("trail.toml: sunset.guard_fields '{pair}' is not field=value")
            })?;
            s.guard_fields
                .push((k.trim().to_string(), val.trim().to_string()));
        }
    }
    for ty in &s.types {
        if !matches!(ty.as_str(), "item" | "open") {
            return Err(format!(
                "trail.toml: sunset.types '{ty}': only item and open records can be archived (rules and decisions are cited by code; loops and reviews are closed)"
            ));
        }
    }
    Ok(s)
}

#[derive(Clone, Debug)]
pub struct MeasureTask {
    pub name: String,
    pub text: String,
    pub areas: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Config {
    pub requires: String,
    pub store_rel: String,
    pub name: Option<String>,
    pub frozen: bool,
    pub cutover: bool,
    /// `commit_index = true`: `index/` is committed and `check` refuses a stale file (C08).
    /// The default (false): `index/` is a local cache with its own `.gitignore`. Every header
    /// carried the store hash, so two worktrees that each added a record conflicted on every
    /// index file when they landed.
    pub commit_index: bool,
    pub budgets: Budgets,
    pub reserve_rule: u32,
    pub reserve_open: u32,
    pub areas: BTreeMap<String, Area>,
    pub code_include: Vec<String>,
    /// `[code] include = []`, written out: this repo has no code to scan, so `check` does not
    /// warn that it found none (C23). An absent key says nothing and still warns.
    pub code_scan_off: bool,
    pub code_exclude: Vec<String>,
    pub alias_patterns: Vec<AliasPattern>,
    pub never_whole: Vec<String>,
    /// `[adapters.<table>] memory_md`, by table. An adapter's `install.toml` names its table.
    pub adapter_memory: BTreeMap<String, String>,
    /// `skip`: in a legacy body, a `context_only` alias form (`#85`) that resolves to no
    /// record is not reported. Old prose uses `#N` for deploys, reviews and builds alike,
    /// and migrated text cannot be edited. `error` (the default) reports it as C05.
    pub legacy_context_refs: String,
    pub measure_tasks: Vec<MeasureTask>,
    pub ids: IdScheme,
    /// Charter id of the review step included in a `--review` bundle. Follows `superseded_by`.
    pub review_step: Option<String>,
    /// `[sunset]`: relevance and archiving. Defaults when the table is absent.
    pub sunset: Sunset,
    /// `command`: the name the project runs this binary by (`trailmark` when absent), used in
    /// every command the tool prints or writes.
    pub command: String,
}

impl Config {
    pub fn store_dir(&self, root: &Path) -> PathBuf {
        root.join(&self.store_rel)
    }
}

/// The machine-local overlay: tables in `.trail/local.toml` replace the same keys of
/// `trail.toml`. It holds what differs per machine (a home directory, a harness's memory
/// folder) so the committed file names no person's paths. `.trail/` is gitignored.
pub const LOCAL_OVERLAY: &str = ".trail/local.toml";

pub fn load_config(root: &Path) -> Result<Config, String> {
    let path = root.join("trail.toml");
    let text = std::fs::read_to_string(&path)
        .map_err(|_| format!("no trail.toml in {}", root.display()))?;
    let mut v: toml::Value = toml::from_str(&text).map_err(|e| format!("trail.toml: {e}"))?;
    check_keys(&v, "trail.toml")?;
    let local = root.join(LOCAL_OVERLAY);
    if let Ok(more) = std::fs::read_to_string(&local) {
        let over: toml::Value =
            toml::from_str(&more).map_err(|e| format!("{LOCAL_OVERLAY}: {e}"))?;
        check_keys(&over, LOCAL_OVERLAY)?;
        merge(&mut v, over);
    }
    from_value(&v)
}

fn merge(base: &mut toml::Value, over: toml::Value) {
    match (base, over) {
        (toml::Value::Table(b), toml::Value::Table(o)) => {
            for (k, v) in o {
                match b.get_mut(&k) {
                    Some(slot @ toml::Value::Table(_)) if v.is_table() => merge(slot, v),
                    _ => {
                        b.insert(k, v);
                    }
                }
            }
        }
        (b, o) => *b = o,
    }
}

const TOP_KEYS: &[&str] = &[
    "name",
    "requires",
    "store",
    "cutover",
    "frozen",
    "commit_index",
    "never_whole",
    "budgets",
    "reserve",
    "areas",
    "code",
    "alias_pattern",
    "measure",
    "review_step",
    "command",
    "adapters",
    "check",
    "ids",
    "sunset",
];
const BUDGET_KEYS: &[&str] = &[
    "core",
    "context_default",
    "context_max",
    "terms",
    "rules_area_index",
    "hot_rules",
    "open_index",
    "decisions_index",
    "loops_index",
    "deploys_index",
    "items_index",
    "record_warn",
    "core_hot_rules",
    "fold_rules_area",
    "start_index",
];

/// A key this binary does not know is an error, with the nearest known key. A setting that
/// is silently ignored is how a deploy almost shipped an open origin.
pub fn check_keys(v: &toml::Value, file: &str) -> Result<(), String> {
    let mut bad = Vec::new();
    let mut want = |where_: &str, table: Option<&toml::Value>, allowed: &[&str]| {
        if let Some(t) = table.and_then(|t| t.as_table()) {
            for key in t.keys() {
                if !allowed.contains(&key.as_str()) {
                    let hint = crate::util::suggest(key, allowed.iter().copied())
                        .map(|s| format!(" (did you mean '{s}'?)"))
                        .unwrap_or_default();
                    bad.push(format!("{file}: unknown key '{where_}{key}'{hint}"));
                }
            }
        }
    };
    want("", Some(v), TOP_KEYS);
    want("budgets.", v.get("budgets"), BUDGET_KEYS);
    want("reserve.", v.get("reserve"), &["rule", "open"]);
    want("code.", v.get("code"), &["include", "exclude"]);
    want("measure.", v.get("measure"), &["task"]);
    want("check.", v.get("check"), &["legacy_context_refs"]);
    want("sunset.", v.get("sunset"), SUNSET_KEYS);
    want(
        "ids.",
        v.get("ids"),
        &[
            "rule",
            "charter",
            "charter_also",
            "decision",
            "discussion",
            "item",
            "loop",
            "review",
            "open",
            "deploy",
            "fact",
            "incident",
            "rule_style",
        ],
    );
    if let Some(areas) = v.get("areas").and_then(|a| a.as_table()) {
        for (name, spec) in areas {
            want(
                &format!("areas.{name}."),
                Some(spec),
                &["keywords", "paths"],
            );
        }
    }
    if let Some(adapters) = v.get("adapters").and_then(|a| a.as_table()) {
        for (name, spec) in adapters {
            want(&format!("adapters.{name}."), Some(spec), &["memory_md"]);
        }
    }
    for (i, item) in v
        .get("alias_pattern")
        .and_then(|x| x.as_array())
        .into_iter()
        .flatten()
        .enumerate()
    {
        want(
            &format!("alias_pattern[{i}]."),
            Some(item),
            &["match", "id", "range", "context_only"],
        );
    }
    for (i, item) in v
        .get("measure")
        .and_then(|m| m.get("task"))
        .and_then(|x| x.as_array())
        .into_iter()
        .flatten()
        .enumerate()
    {
        want(
            &format!("measure.task[{i}]."),
            Some(item),
            &["name", "text", "areas"],
        );
    }
    if bad.is_empty() {
        Ok(())
    } else {
        Err(bad.join("\n"))
    }
}

/// `~/` at the start of a configured path is the home directory.
pub fn expand_home(path: &str) -> PathBuf {
    if let Some(rest) = path.strip_prefix("~/") {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join(rest);
        }
    }
    PathBuf::from(path)
}

fn from_value(v: &toml::Value) -> Result<Config, String> {
    let requires = v
        .get("requires")
        .and_then(|x| x.as_str())
        .unwrap_or(">=0.1.0")
        .to_string();
    let store_rel = v
        .get("store")
        .and_then(|x| x.as_str())
        .ok_or("trail.toml: missing store")?
        .to_string();
    let name = v
        .get("name")
        .and_then(|x| x.as_str())
        .map(|s| s.to_string());
    let frozen = v.get("frozen").and_then(|x| x.as_bool()).unwrap_or(false);
    let cutover = v.get("cutover").and_then(|x| x.as_bool()).unwrap_or(false);
    let commit_index = v
        .get("commit_index")
        .and_then(|x| x.as_bool())
        .unwrap_or(false);

    let mut budgets = Budgets::default();
    if let Some(b) = v.get("budgets") {
        budgets.core = int_or(b, "core", budgets.core);
        budgets.context_default = int_or(b, "context_default", budgets.context_default);
        budgets.context_max = int_or(b, "context_max", budgets.context_max);
        budgets.terms = int_or(b, "terms", budgets.terms);
        budgets.rules_area_index = int_or(b, "rules_area_index", budgets.rules_area_index);
        budgets.hot_rules = int_or(b, "hot_rules", budgets.hot_rules);
        budgets.open_index = int_or(b, "open_index", budgets.open_index);
        budgets.decisions_index = int_or(b, "decisions_index", budgets.decisions_index);
        budgets.loops_index = int_or(b, "loops_index", budgets.loops_index);
        budgets.deploys_index = int_or(b, "deploys_index", budgets.deploys_index);
        budgets.items_index = int_or(b, "items_index", budgets.items_index);
        budgets.start_index = int_or(b, "start_index", budgets.start_index);
        budgets.core_hot_rules = int_or(b, "core_hot_rules", budgets.core_hot_rules);
        budgets.fold_rules_area = b
            .get("fold_rules_area")
            .and_then(|x| x.as_bool())
            .unwrap_or(false);
        if let Some(w) = b.get("record_warn").and_then(|x| x.as_table()) {
            for (k, val) in w {
                if let Some(n) = val.as_integer() {
                    budgets.record_warn.insert(k.clone(), n as usize);
                }
            }
        }
    }
    let reserve_rule = v
        .get("reserve")
        .and_then(|r| r.get("rule"))
        .and_then(|x| x.as_integer())
        .unwrap_or(10) as u32;
    let reserve_open = v
        .get("reserve")
        .and_then(|r| r.get("open"))
        .and_then(|x| x.as_integer())
        .unwrap_or(10) as u32;

    let mut areas = BTreeMap::new();
    if let Some(table) = v.get("areas").and_then(|x| x.as_table()) {
        for (name, spec) in table {
            let keywords = string_list(spec.get("keywords"));
            let paths = string_list(spec.get("paths"));
            let no_code = spec
                .get("paths")
                .and_then(|p| p.as_array())
                .is_some_and(|p| p.is_empty());
            areas.insert(
                name.clone(),
                Area {
                    keywords,
                    paths,
                    no_code,
                },
            );
        }
    }

    let code_include = string_list(v.get("code").and_then(|c| c.get("include")));
    let code_scan_off = v
        .get("code")
        .and_then(|c| c.get("include"))
        .and_then(|i| i.as_array())
        .is_some_and(|a| a.is_empty());
    let code_exclude = string_list(v.get("code").and_then(|c| c.get("exclude")));
    let never_whole = string_list(v.get("never_whole"));

    let mut alias_patterns = Vec::new();
    if let Some(arr) = v.get("alias_pattern").and_then(|x| x.as_array()) {
        for item in arr {
            let pat = item
                .get("match")
                .and_then(|x| x.as_str())
                .ok_or("alias_pattern missing match")?;
            let re = Regex::new(pat).map_err(|e| format!("alias pattern '{pat}': {e}"))?;
            alias_patterns.push(AliasPattern {
                re,
                id_template: item
                    .get("id")
                    .and_then(|x| x.as_str())
                    .map(|s| s.to_string()),
                range_template: item
                    .get("range")
                    .and_then(|x| x.as_str())
                    .map(|s| s.to_string()),
                context_only: item
                    .get("context_only")
                    .and_then(|x| x.as_bool())
                    .unwrap_or(false),
            });
        }
    }

    // Any adapter table may carry memory_md. The core does not name a harness.
    let mut adapter_memory = BTreeMap::new();
    if let Some(table) = v.get("adapters").and_then(|a| a.as_table()) {
        for (name, entry) in table {
            if let Some(path) = entry.get("memory_md").and_then(|x| x.as_str()) {
                adapter_memory.insert(name.clone(), path.to_string());
            }
        }
    }

    let legacy_context_refs = v
        .get("check")
        .and_then(|c| c.get("legacy_context_refs"))
        .and_then(|x| x.as_str())
        .unwrap_or("error")
        .to_string();
    if !matches!(legacy_context_refs.as_str(), "error" | "skip") {
        return Err(format!(
            "trail.toml: check.legacy_context_refs is '{legacy_context_refs}'; use error or skip"
        ));
    }

    let review_step = v
        .get("review_step")
        .and_then(|x| x.as_str())
        .map(|s| s.to_string());

    let mut measure_tasks = Vec::new();
    if let Some(arr) = v
        .get("measure")
        .and_then(|m| m.get("task"))
        .and_then(|x| x.as_array())
    {
        for item in arr {
            measure_tasks.push(MeasureTask {
                name: item
                    .get("name")
                    .and_then(|x| x.as_str())
                    .unwrap_or("task")
                    .to_string(),
                text: item
                    .get("text")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string(),
                areas: string_list(item.get("areas")),
            });
        }
    }

    let ids = ids_from(v.get("ids"))?;
    crate::id::set_scheme(ids.clone());
    let sunset = sunset_from(v.get("sunset"))?;
    let command = command_from(v)?;
    crate::util::set_name(&command);

    Ok(Config {
        requires,
        store_rel,
        name,
        frozen,
        cutover,
        commit_index,
        budgets,
        reserve_rule,
        reserve_open,
        areas,
        code_include,
        code_scan_off,
        code_exclude,
        alias_patterns,
        never_whole,
        adapter_memory,
        legacy_context_refs,
        measure_tasks,
        ids,
        review_step,
        sunset,
        command,
    })
}

/// `command = "<name>"`: one word a shell runs. Absent, the binary's own name.
pub fn command_from(v: &toml::Value) -> Result<String, String> {
    match v.get("command") {
        None => Ok(crate::util::DEFAULT_NAME.to_string()),
        Some(x) => match x.as_str() {
            Some(s)
                if !s.is_empty()
                    && s
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') =>
            {
                Ok(s.to_string())
            }
            _ => Err("trail.toml: command must be one word of letters, digits, - or _ (the name the binary is run by)".into()),
        },
    }
}

/// The `command` a help text is printed with: read from the `trail.toml` the command would
/// use, without loading it. Help answers without a store, so any failure is the default.
pub fn peek_command(start: &Path) -> String {
    let name = find_root(start)
        .ok()
        .and_then(|root| std::fs::read_to_string(root.join("trail.toml")).ok())
        .and_then(|text| toml::from_str::<toml::Value>(&text).ok())
        .and_then(|v| command_from(&v).ok());
    name.unwrap_or_else(|| crate::util::DEFAULT_NAME.to_string())
}

fn ids_from(v: Option<&toml::Value>) -> Result<IdScheme, String> {
    let mut ids = IdScheme::default();
    let Some(v) = v else {
        return Ok(ids);
    };
    let take = |key: &str| {
        v.get(key)
            .and_then(|x| x.as_str())
            .map(|s| s.to_ascii_uppercase())
    };
    if let Some(x) = take("rule") {
        ids.rule = x;
    }
    if let Some(x) = take("charter") {
        ids.charter = x;
    }
    if let Some(x) = take("decision") {
        ids.decision = x;
    }
    if let Some(x) = take("discussion") {
        ids.discussion = x;
    }
    if let Some(x) = take("item") {
        ids.item = x;
    }
    if let Some(x) = take("loop") {
        ids.loop_prefix = x;
    }
    if let Some(x) = take("review") {
        ids.review = x;
    }
    if let Some(x) = take("open") {
        ids.open = x;
    }
    if let Some(x) = take("deploy") {
        ids.deploy = x;
    }
    if let Some(x) = take("fact") {
        ids.fact = x;
    }
    if let Some(x) = take("incident") {
        ids.incident = x;
    }
    if let Some(x) = v.get("rule_style").and_then(|s| s.as_str()) {
        if x != "number" && x != "section" {
            return Err(format!(
                "trail.toml: ids.rule_style is '{x}'; use number or section"
            ));
        }
        ids.rule_style = x.to_string();
    }
    if let Some(arr) = v.get("charter_also").and_then(|x| x.as_array()) {
        ids.charter_also = arr
            .iter()
            .filter_map(|x| x.as_str().map(|s| s.to_ascii_uppercase()))
            .collect();
    }
    for p in ids.prefixes() {
        if p.is_empty() || !p.chars().all(|c| c.is_ascii_alphabetic()) {
            return Err(format!("trail.toml: id prefix '{p}' must be letters"));
        }
    }
    Ok(ids)
}

fn int_or(v: &toml::Value, key: &str, default: usize) -> usize {
    v.get(key)
        .and_then(|x| x.as_integer())
        .map(|n| n as usize)
        .unwrap_or(default)
}

fn string_list(v: Option<&toml::Value>) -> Vec<String> {
    match v.and_then(|x| x.as_array()) {
        Some(arr) => arr
            .iter()
            .filter_map(|x| x.as_str().map(|s| s.to_string()))
            .collect(),
        None => Vec::new(),
    }
}

pub fn version_ok(requires: &str, current: &str) -> Result<(), String> {
    let req = requires.trim();
    let (op, raw) = if let Some(rest) = req.strip_prefix(">=") {
        (">=", rest.trim())
    } else {
        ("=", req)
    };
    let want = parse_ver(raw).ok_or_else(|| format!("bad requires '{requires}'"))?;
    let have = parse_ver(current).ok_or_else(|| format!("bad version '{current}'"))?;
    let ok = if op == ">=" {
        have >= want
    } else {
        have == want
    };
    if ok {
        Ok(())
    } else {
        Err(format!(
            "this trailmark is {current}; trail.toml requires {requires}"
        ))
    }
}

fn parse_ver(s: &str) -> Option<(u64, u64, u64)> {
    let mut p = s.split('.');
    Some((
        p.next()?.parse().ok()?,
        p.next()?.parse().ok()?,
        p.next()?.parse().ok()?,
    ))
}

pub fn find_root(start: &Path) -> Result<PathBuf, String> {
    let mut cur = if start.is_file() {
        start.parent().unwrap_or(start).to_path_buf()
    } else {
        start.to_path_buf()
    };
    loop {
        if cur.join("trail.toml").is_file() {
            return Ok(cur);
        }
        if !cur.pop() {
            break;
        }
    }
    Err("no trail.toml found walking up from the working directory; pass --root".into())
}
