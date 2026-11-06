// RULE-15: prices on the board match the till.
export function boardPrice(tillPrice: number): number {
  return tillPrice;
}

export const sameDayCutoff = "14:00"; // RULE-11

// RULE-20: the door sign shows what is actually left.
export function doorSign(left: string[]): string {
  return left.join(", ");
}
