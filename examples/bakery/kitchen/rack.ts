export interface Tray {
  glutenFree: boolean;
}

// RULE-12: a gluten-free tray never shares a rack. tests/rack.test.ts enforces it.
export function canShareRack(a: Tray, b: Tray): boolean {
  return !a.glutenFree && !b.glutenFree;
}
