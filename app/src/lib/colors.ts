/** Each track gets its own hue, sweeping round the wheel like light across a disc's surface. */
const HUES = [262, 196, 152, 96, 52, 18, 330, 292, 226, 172, 124, 72];

export function trackHue(i: number): number {
  return HUES[i % HUES.length];
}

export function trackColor(i: number, alpha = 1): string {
  return `oklch(0.78 0.12 ${trackHue(i)} / ${alpha})`;
}
