// Prices on the board match the till (RULE-15).
export const sameDayCutoff = "14:00"; // RULE-11

// RULE-20: the door sign shows what is actually left.
export function doorSign(left: string[]): string {
  return left.join(", ");
}
