// The till closes on the counted drawer (RULE-7).
export function refundNamesLoaf(): boolean {
  return true; // RULE-14
}

// RULE-18: a card receipt is kept with the day's sheet.
export const cardReceiptsFiledWith = "day sheet";

// RULE-25: tips are pooled by the shift, not by the till user.
export function tipShare(pool: number, staffOnShift: number): number {
  return pool / staffOnShift;
}

// RULE-27: a preorder is not baked until the deposit is in.
export function mayBakePreorder(depositPaid: boolean): boolean {
  return depositPaid;
}
