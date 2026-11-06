# Oven

A small example store for [trailmark](../../README.md): a bakery that takes orders, bakes, and delivers. The records are invented for this example.

```
cd examples/bakery
trailmark context "the gluten-free tray shared a rack"
trailmark show RULE-12
trailmark why kitchen/rack.ts:5
trailmark check
```

The example shows how a rule is meant to reach an agent: at the line it protects. Open `kitchen/rack.ts` and the id is there. `trailmark why` turns it back into the rule. `RULE-12` is also enforced by `tests/rack.test.ts`, which fails whether or not anyone remembers it, and the test cites the id too.

The rules about people and habits, such as the fire blanket on Mondays, protect no line. They sit in the `process` area, which has `paths = []` in `trail.toml`, so `check` does not ask for a citation. Every other rule is cited in code. Remove a citation and `check` names the rule (C24).
