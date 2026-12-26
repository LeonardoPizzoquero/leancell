import { describe, expect, it, vi } from 'vitest';

import { createShrinker, type Reply } from './shrinker.ts';

class FakeWorker {
  onmessage?: (event: { data: Reply }) => void;
  onerror?: () => void;
  postMessage = vi.fn();
  terminate = vi.fn();
}

const file = new Blob([new Uint8Array([80, 75, 3, 4])]);
const done: Reply = { ok: true, bytes: new Uint8Array([1]), signed: false, unchanged: false };

function setUp() {
  const workers: FakeWorker[] = [];
  const shrink = createShrinker(() => {
    workers.push(new FakeWorker());
    return workers.at(-1) as unknown as Worker;
  });
  return { shrink, workers };
}

const signal = () => new AbortController().signal;

describe('createShrinker', () => {
  it('sends the bytes and gives the reply back, with one worker for all files', async () => {
    const { shrink, workers } = setUp();
    for (const fast of [true, false]) {
      const reply = shrink(file, fast, signal());
      await vi.waitFor(() => expect(workers[0]?.postMessage).toHaveBeenCalledTimes(fast ? 1 : 2));
      expect(workers[0].postMessage.mock.lastCall?.[0]).toMatchObject({ fast });
      workers[0].onmessage?.({ data: done });
      expect(await reply).toBe(done);
    }
    expect(workers).toHaveLength(1);
  });

  it('refuses a file with a password before any work', async () => {
    const { shrink, workers } = setUp();
    const locked = new Blob([new Uint8Array([0xd0, 0xcf, 0x11, 0xe0, 0])]);
    expect(await shrink(locked, true, signal())).toEqual({ ok: false, problem: 'locked' });
    expect(workers).toHaveLength(0);
  });

  it('starts a new worker after the memory ran out', async () => {
    const { shrink, workers } = setUp();
    const first = shrink(file, true, signal());
    await vi.waitFor(() => expect(workers).toHaveLength(1));
    await vi.waitFor(() => expect(workers[0].postMessage).toHaveBeenCalled());
    workers[0].onmessage?.({ data: { ok: false, problem: 'memory' } });
    expect(await first).toEqual({ ok: false, problem: 'memory' });
    expect(workers[0].terminate).toHaveBeenCalled();
    void shrink(file, true, signal());
    await vi.waitFor(() => expect(workers).toHaveLength(2));
  });

  it('stops the worker when the work is not needed any more', async () => {
    const { shrink, workers } = setUp();
    const control = new AbortController();
    const reply = shrink(file, false, control.signal);
    await vi.waitFor(() => expect(workers[0]?.postMessage).toHaveBeenCalled());
    control.abort();
    await expect(reply).rejects.toThrow();
    expect(workers[0].terminate).toHaveBeenCalled();
  });
});
