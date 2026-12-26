// @vitest-environment node
import { readFileSync } from 'node:fs';
import { beforeAll, describe, expect, it } from 'vitest';

import { initSync, shrink } from './wasm/leancell_web.js';

const example = readFileSync('public/example.xlsx');

describe('the module', () => {
  beforeAll(() => void initSync({ module: readFileSync('src/wasm/leancell_web_bg.wasm') }));

  it('makes the example less than half as large, and has nothing left to do the second time', () => {
    const first = shrink(example, true);
    const bytes = first.takeBytes();
    expect(first.unchanged).toBe(false);
    expect(bytes.length).toBeLessThan(example.length / 2);
    expect([...bytes.slice(0, 2)]).toEqual([0x50, 0x4b]);
    expect(shrink(bytes, true).unchanged).toBe(true);
  });

  it('says what is wrong with a file in one word', () => {
    expect(() => shrink(example.subarray(0, 5000), true)).toThrow('damaged');
    expect(() => shrink(new TextEncoder().encode('a,b\n1,2\n'), true)).toThrow('damaged');
  });
});
