// RULE-2: the allergen label names every flour in the bin.
export function allergenLine(flours: string[]): string {
  return flours.join(", ");
}

// RULE-22: a substitute flour goes on the label, not only in the recipe.
export function withSubstitute(flours: string[], substitute?: string): string[] {
  return substitute ? [...flours, substitute] : flours;
}
