#!/usr/bin/env python3
"""What `trailmark add` warns about, run through the real binary on invented rules.

Stdlib only; run with `python3 -I`.

  python3 -I eval/lookalike_eval.py <trailmark-binary> [--filler N] [--long N] [--split dev|held|all]

The store is examples/bakery plus the `extra` rules of data/lookalike.json, plus N generated
rules that reuse the same nouns, which is harder than a store of N real subjects. Each case
is added, read, and undone. A case that repeats a rule counts as found when the warning names
that rule. A `new` case repeats nothing and shares the store's words, so any warning on it is a
false alarm. `para` cases say the same thing in other words: word overlap is not expected to
find them, and the count is reported so nobody assumes it does.

`--long N` adds N generated sentences of explanation to every rule, and a repeat gets different
ones, the way a second author would write it. The cases are one sentence each, and rules in use
are not, so read both.

The cut-off in src/relate.rs was chosen on `dev`. This says nothing about a real project.
"""
import json
import os
import random
import re
import shutil
import statistics
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
BAKERY = os.path.join(HERE, "..", "examples", "bakery")
NOUNS = """loaf tray rack oven till drawer receipt refund deposit van route box label flour bin
starter prover order cart menu board sign driver courier customer invoice batch recipe lot probe
sensor timer shift rota slot postcode address basket card payment price discount webhook log
export report screen printer scale mixer dough crust bag cake bun roll tin shelf cupboard fridge
freezer glove apron broom mop sink tap kettle stool ledger stamp""".split()
ADJ = """cold warm stale fresh spare broken new old daily weekly chilled late early empty full
small large cracked labelled sealed""".split()
VERB = """checked cleaned counted logged moved replaced signed stored washed weighed emptied
printed scanned locked opened closed sorted stacked""".split()
PREP = "before after during beside under behind above".split()
TAIL = [
    "on Mondays",
    "at close",
    "by the early shift",
    "every morning",
    "at the end of the round",
    "once a week",
    "when the shop opens",
    "by a second person",
    "before the rush",
    "after the last order",
]
AREAS = ["kitchen", "counter", "delivery", "billing"]
RULE_LINE = re.compile(r"^> \*\*Rule\.\*\* .*$", re.M)


def explanation(rng, sentences):
    out = []
    for _ in range(sentences):
        one, two = rng.sample(NOUNS, 2)
        keeps = rng.choice(["gets", "needs", "stays", "keeps"])
        out.append(
            f"The {rng.choice(ADJ)} {one} {keeps} {rng.choice(VERB)} "
            f"{rng.choice(PREP)} the {two} {rng.choice(TAIL)}."
        )
    return " ".join(out)


def lengthen(root, sentences):
    rng = random.Random(11)
    rules = os.path.join(root, "docs", "records", "rules")
    for name in sorted(os.listdir(rules)):
        path = os.path.join(rules, name)
        with open(path) as f:
            text = f.read()
        match = RULE_LINE.search(text)
        if match:
            text = f"{text[:match.end()]} {explanation(rng, sentences)}{text[match.end():]}"
            with open(path, "w") as f:
                f.write(text)


class Store:
    def __init__(self, binary, root):
        self.binary = binary
        self.root = root
        self.tmp = os.path.join(root, ".eval")
        os.makedirs(self.tmp)
        self.incident = os.path.join(self.tmp, "incident.md")
        self.rule = os.path.join(self.tmp, "rule.md")
        self.loop = os.path.join(root, "docs", "records", "loops", "M1.md")

    def run(self, *args):
        return subprocess.run([self.binary, *args], cwd=self.root, capture_output=True, text=True)

    def must(self, *args):
        out = self.run(*args)
        if out.returncode != 0:
            sys.exit(f"{args}: {out.stdout}{out.stderr}")
        return out

    def add_rule(self, case):
        with open(self.incident, "w") as f:
            f.write(case["incident"] + "\n")
        with open(self.rule, "w") as f:
            f.write(case["rule"] + "\n")
        return self.must(
            "add", "rule", "--for", "M1", "--title", case["title"], "--areas", case["area"],
            "--part", f"incident={self.incident}", "--part", f"rule={self.rule}",
        )  # fmt: skip

    def try_rule(self, case):
        """Add a case and take it back, so the next case meets the same store."""
        with open(self.loop) as f:
            saved = f.read()
        began = time.perf_counter()
        out = self.add_rule(case)
        spent = time.perf_counter() - began
        new_id = out.stdout.split()[0]
        os.remove(os.path.join(self.root, "docs", "records", "rules", new_id.split("-")[1] + ".md"))
        with open(self.loop, "w") as f:
            f.write(saved)
        named = re.findall(r"^  (\S+)  ", out.stderr, re.M)
        return named, spent


def fill(root, count):
    rng = random.Random(7)
    rules = os.path.join(root, "docs", "records", "rules")
    start = 1 + max(int(n.split(".")[0]) for n in os.listdir(rules))
    for number in range(start, start + count):
        one, two = rng.sample(NOUNS, 2)
        title = f"The {rng.choice(ADJ)} {one} is {rng.choice(VERB)} {rng.choice(PREP)} the {two}"
        rule = f"Every {rng.choice(ADJ)} {one} is {rng.choice(VERB)} {rng.choice(TAIL)}."
        incident = f"A {rng.choice(ADJ)} {two} was missed."
        with open(os.path.join(rules, f"{number}.md"), "w") as f:
            f.write(
                f"---\nid: RULE-{number}\ntype: rule\ntitle: {title}\nshort: {title}\n"
                f"date: 2026-03-02\nstatus: active\nareas: [{rng.choice(AREAS)}]\n"
                f"source: LOOP-M1\n---\n**Incident (2026-03-02).** {incident}\n\n"
                f"> **Rule.** {rule}\n"
            )


def main():
    args = sys.argv[1:]
    if not args:
        sys.exit(
            "usage: lookalike_eval.py <trailmark-binary> [--filler N] [--long N] [--split dev|held|all]"
        )
    binary = os.path.abspath(args[0])
    filler = int(args[args.index("--filler") + 1]) if "--filler" in args else 0
    long_by = int(args[args.index("--long") + 1]) if "--long" in args else 0
    split = args[args.index("--split") + 1] if "--split" in args else "all"
    with open(os.path.join(HERE, "data", "lookalike.json")) as f:
        data = json.load(f)
    with tempfile.TemporaryDirectory() as tmp:
        root = os.path.join(tmp, "store")
        shutil.copytree(BAKERY, root)
        store = Store(binary, root)
        with open(os.path.join(store.tmp, "brief.md"), "w") as f:
            f.write("Measure the warning.\n")
        store.must(
            "add", "loop", "M1", "--title", "Measure", "--item", "none", "--platform", "docs",
            "--part", f"brief={store.tmp}/brief.md",
        )  # fmt: skip
        store.must("reserve", "rule", str(filler + 200), "--for", "LOOP-M1")
        ids = {e["key"]: store.add_rule(e).stdout.split()[0] for e in data["extra"]}
        fill(root, filler)
        if long_by:
            lengthen(root, long_by)
        padding = random.Random(13)
        rows, spent, wrong = {}, [], 0
        for case in data["cases"]:
            if split != "all" and case["split"] != split:
                continue
            if long_by:
                case = dict(case, rule=f"{case['rule']} {explanation(padding, long_by)}")
            named, seconds = store.try_rule(case)
            spent.append(seconds)
            row = rows.setdefault(case["kind"], [0, 0])
            row[1] += 1
            if case["kind"] == "new":
                row[0] += bool(named)
            else:
                target = ids.get(case["target"], case["target"])
                row[0] += target in named
                wrong += sum(1 for n in named if n != target)
    rules = len(data["extra"]) + 28 + filler
    print(f"invented data; {rules} rules; {long_by} extra sentences; split {split}")
    for kind in ("copy", "reword", "para"):
        print(f"  {kind:7s} found {rows[kind][0]} of {rows[kind][1]}")
    print(f"  new     false alarms {rows['new'][0]} of {rows['new'][1]}")
    print(f"  other rules named beside the right one: {wrong}")
    print(f"  add: median {statistics.median(spent) * 1000:.0f} ms, max {max(spent) * 1000:.0f} ms")


if __name__ == "__main__":
    main()
