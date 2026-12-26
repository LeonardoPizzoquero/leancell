/** Why a file could not be made smaller. */
export type Problem = 'locked' | 'unsupported' | 'damaged' | 'mismatch' | 'memory' | 'load';

export interface Request {
  bytes: ArrayBuffer;
  fast: boolean;
}

export type Reply =
  { ok: true; bytes: Uint8Array<ArrayBuffer>; signed: boolean; unchanged: boolean } | { ok: false; problem: Problem };

export type Shrink = (file: Blob, fast: boolean, signal: AbortSignal) => Promise<Reply>;

/** Files with a password and the old .xls format start with these bytes. */
const COMPOUND_FILE = [0xd0, 0xcf, 0x11, 0xe0];

/** Shrink files in a worker, so that the page keeps answering. One file at a time. */
export function createShrinker(start: () => Worker = startWorker): Shrink {
  let worker: Worker | undefined;
  const stop = () => {
    worker?.terminate();
    worker = undefined;
  };

  return async (file, fast, signal) => {
    let bytes: ArrayBuffer;
    try {
      bytes = await file.arrayBuffer();
    } catch {
      return { ok: false, problem: 'memory' };
    }
    signal.throwIfAborted();
    const head = new Uint8Array(bytes, 0, Math.min(4, bytes.byteLength));
    if (COMPOUND_FILE.every((byte, i) => head[i] === byte)) return { ok: false, problem: 'locked' };

    return new Promise((resolve, reject) => {
      worker ??= start();
      const abort = () => {
        stop();
        reject(signal.reason);
      };
      const finish = (reply: Reply) => {
        signal.removeEventListener('abort', abort);
        // After these two the module cannot be used again.
        if (!reply.ok && (reply.problem === 'memory' || reply.problem === 'load')) stop();
        resolve(reply);
      };
      signal.addEventListener('abort', abort, { once: true });
      worker.onmessage = (event: MessageEvent<Reply>) => finish(event.data);
      worker.onerror = () => finish({ ok: false, problem: 'load' });
      worker.postMessage({ bytes, fast } satisfies Request, [bytes]);
    });
  };
}

function startWorker() {
  return new Worker(new URL('./worker.ts', import.meta.url), { type: 'module' });
}
