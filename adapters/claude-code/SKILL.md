# trailmark

A rule reaches you at the line it protects. Search cannot be relied on to find one, so follow the citations in the code.

Before you change a line that cites an id, run `trailmark why <file>:<line>`, or `trailmark why <file>` for all of a file's. Read a rule with `trailmark show <id>`.

Before you add a rule, run `trailmark find <words> --type rule`. If one says it, cite that id and run `trailmark tag <id> --add <your word>`. Do not write it twice.

`trailmark context "<task>"` prints the pinned rules and the records that share your task's words. Use it to start. It will not find a specific rule from a vague sentence. If it says the store is missing, stop. Run `trailmark init` in a new project.

`trailmark terms` is optional. If it prints a term index, you may rewrite the task in those words and ask `trailmark context --terms '<term>, <term>' "<task>"`. Ranking does not depend on it.

Do not read the store, a generated index, or a legacy source whole. Ask `trailmark show <id>` for one record, `trailmark show <id> --part <name>` for one part, and `trailmark find <words>` to search.

Record a lesson with `trailmark add rule --for <LOOP-ID> --title "..." --areas <area> --part incident=<file> --part rule=<file>`. Cite the printed id in a comment at the line the rule protects. If a test can enforce the rule, write that test and cite the id there. `trailmark add <type> --help` lists what a type requires.

The bundle's "How to run" holds recipes: commands to copy. A command you needed and did not find is a recipe: `trailmark add fact recipe-<slug> --field kind=recipe --field scope=repo --field applies_to=<words a task would use> --body <file>`. A rule you needed that the bundle left out: `trailmark link <LOOP-ID> <rule id> --rel missed`, and `trailmark tag <rule id> --add <the word your task used>`.

Two accepted conventions can disagree. `trailmark show` prints the other one. Follow either, and record the choice with `trailmark link <record> <id> --rel follows`. A later convention that rewrites part of an earlier one uses `--rel narrows`: both stay, and the later one wins where they disagree.

`trailmark check` before you finish. A warning is allowed. An error means the record was not written, or the store does not match its indexes.
