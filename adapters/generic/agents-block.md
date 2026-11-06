# How to work

A rule reaches you at the line it protects. Search cannot be relied on to find one, so follow the citations in the code.

Before you change a line that cites an id, run `trailmark why <file>:<line>`, or `trailmark why <file>` for all of a file's.

Before you add a rule, run `trailmark find <words> --type rule`. If one says it, cite that id and run `trailmark tag <id> --add <your word>`. Do not write it twice.

Record a lesson with `trailmark add rule --for <LOOP-ID> --title "..." --areas <area> --part incident=<file> --part rule=<file>`. Cite the printed id in a comment at the line the rule protects. If a test can enforce the rule, write that test and cite the id there. Run `trailmark check` before you finish.

`trailmark context "<task>"` prints the pinned rules and the records that share your task's words. Use it to start. It will not find a specific rule from a vague sentence. If it says the store is missing, stop. Run `trailmark init` in a new project.

Never read a whole document, a generated index, or a directory of records. Use `trailmark show <id>`.

This is a request, not a guard. Only a harness hook enforces it (`trailmark adapter install claude-code`).

Two accepted conventions can disagree. Follow either, and record the choice with `trailmark link <record> <id> --rel follows`.
