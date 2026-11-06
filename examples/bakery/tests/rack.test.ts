import assert from "node:assert";
import { canShareRack } from "../kitchen/rack";

// RULE-12 is enforced here: this fails whether or not anyone remembers the rule.
assert.equal(canShareRack({ glutenFree: true }, { glutenFree: false }), false);
assert.equal(canShareRack({ glutenFree: false }, { glutenFree: false }), true);
