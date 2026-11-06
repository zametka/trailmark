// RULE-3: the oven log is written before the door opens.
export function openDoor(logged: boolean): boolean {
  return logged;
}

// RULE-10: waste is a weight from the scale at close, never a guess.
export function wasteGrams(scaleGrams: number): number {
  return scaleGrams;
}

// RULE-19: a new bread reaches the shelf after three test bakes.
export const testBakes = 3;

// RULE-21: an online order prints in the kitchen as well as on the slip.
export const onlineOrderPrinters = ["kitchen", "slip"];

// RULE-9: shifts overlap by fifteen minutes at the oven.
export const shiftOverlapMinutes = 15;
