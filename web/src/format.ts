/** `report.xlsx` becomes `report-small.xlsx`, as in the command. */
export function smallName(name: string): string {
  const dot = name.lastIndexOf('.');
  return dot > 0 ? `${name.slice(0, dot)}-small${name.slice(dot)}` : `${name}-small`;
}

export function formatSize(bytes: number, locale: string): string {
  const [value, unit] = bytes < 1e6 ? [bytes / 1e3, 'KB'] : [bytes / 1e6, 'MB'];
  const digits = value < 10 ? 2 : value < 100 ? 1 : 0;
  return `${value.toLocaleString(locale, { maximumFractionDigits: digits })} ${unit}`;
}

/** How much of the size went away, as a whole percentage that never rounds up to a claim that is not true. */
export function saving(before: number, after: number): number {
  return before > 0 ? Math.floor((1 - after / before) * 100) : 0;
}
