// RULE-1: a loaf is weighed before it is wrapped.
export function mayWrap(grams: number): boolean {
  return grams > 0;
}

// RULE-23: the prover temperature is logged at the start of the mix.
export function mayStartMix(proverLogged: boolean): boolean {
  return proverLogged;
}
