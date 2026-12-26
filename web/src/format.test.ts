import { describe, expect, it } from 'vitest';

import { formatSize, saving, smallName } from './format.ts';

describe('smallName', () => {
  it.each([
    ['report.xlsx', 'report-small.xlsx'],
    ['v1.2 final.xlsm', 'v1.2 final-small.xlsm'],
    ['report', 'report-small'],
  ])('%s becomes %s', (name, expected) => expect(smallName(name)).toBe(expected));
});

describe('formatSize', () => {
  it('uses the units and the decimal sign of the reader', () => {
    expect(formatSize(244_472, 'en')).toBe('244 KB');
    expect(formatSize(2_437_269, 'pt-BR')).toBe('2,44 MB');
    expect(formatSize(12_340_000, 'en')).toBe('12.3 MB');
  });
});

describe('saving', () => {
  it('rounds down', () => {
    expect(saving(1000, 435)).toBe(56);
    expect(saving(1000, 1000)).toBe(0);
    expect(saving(0, 0)).toBe(0);
  });
});
