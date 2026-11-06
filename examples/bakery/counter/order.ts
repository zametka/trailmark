// RULE-4: a standing order changes only with the customer's word.
export function changeStanding(customerConfirmed: boolean): boolean {
  return customerConfirmed;
}

// RULE-8: a custom cake needs a sketch the customer signed.
export function acceptCustomCake(signedSketch: boolean): boolean {
  return signedSketch;
}
