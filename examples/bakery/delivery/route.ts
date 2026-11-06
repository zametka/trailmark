// RULE-17: the van route is fixed before the first box.
export function mayLoadBox(routeFixed: boolean): boolean {
  return routeFixed;
}

export function windowMinutes(): number {
  return 20; // RULE-5
}

// RULE-6: a cold cake leaves only in a chilled bag.
export function bagFor(cold: boolean): string {
  return cold ? "chilled" : "plain";
}
