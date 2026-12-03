export function tickCountdown(remainingSeconds: number): number {
  return Math.max(0, remainingSeconds - 1)
}
