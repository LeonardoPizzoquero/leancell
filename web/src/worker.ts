import init, { shrink } from './wasm/leancell_web.js';
import type { Reply, Request } from './shrinker.ts';

const ready = init();

function answer(reply: Reply, transfer: Transferable[] = []) {
  self.postMessage(reply, { transfer });
}

self.addEventListener('message', async (event: MessageEvent<Request>) => {
  try {
    await ready;
  } catch {
    answer({ ok: false, problem: 'load' });
    return;
  }
  try {
    const result = shrink(new Uint8Array(event.data.bytes), event.data.fast);
    const { signed, unchanged } = result;
    const bytes = result.takeBytes() as Uint8Array<ArrayBuffer>;
    result.free();
    answer({ ok: true, bytes, signed, unchanged }, [bytes.buffer]);
  } catch (error) {
    // The library throws a word. Anything else is the machine itself stopping, for want of memory.
    answer({ ok: false, problem: typeof error === 'string' ? (error as 'damaged') : 'memory' });
  }
});
