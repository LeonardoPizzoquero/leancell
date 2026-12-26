import { useCallback, useEffect, useReducer } from 'react';

import type { Problem, Shrink } from './shrinker.ts';

export type State =
  | { step: 'waiting' }
  | { step: 'working' }
  | { step: 'done'; result: Blob; signed: boolean; unchanged: boolean }
  | { step: 'failed'; problem: Problem };

export interface Item {
  id: number;
  name: string;
  file: Blob;
  state: State;
}

interface Queue {
  items: Item[];
  fast: boolean;
  nextId: number;
}

type Action =
  { type: 'add'; files: File[] } | { type: 'state'; id: number; state: State } | { type: 'mode'; fast: boolean };

function reduce(queue: Queue, action: Action): Queue {
  switch (action.type) {
    case 'add': {
      const added = action.files.map((file, i): Item => {
        return { id: queue.nextId + i, name: file.name, file, state: { step: 'waiting' } };
      });
      return { ...queue, items: [...queue.items, ...added], nextId: queue.nextId + added.length };
    }
    case 'state':
      return {
        ...queue,
        items: queue.items.map((item) => (item.id === action.id ? { ...item, state: action.state } : item)),
      };
    case 'mode':
      return {
        ...queue,
        fast: action.fast,
        items: queue.items.map((item) => ({ ...item, state: { step: 'waiting' } })),
      };
  }
}

/** The files of the page. They are made smaller one after the other, and all again when the mode changes. */
export function useQueue(shrink: Shrink) {
  const [queue, dispatch] = useReducer(reduce, { items: [], fast: true, nextId: 1 });
  const { items, fast } = queue;
  const current = items.find((item) => item.state.step === 'waiting' || item.state.step === 'working');
  const id = current?.id;
  const file = current?.file;

  useEffect(() => {
    if (id === undefined || !file) return;
    const control = new AbortController();
    dispatch({ type: 'state', id, state: { step: 'working' } });
    shrink(file, fast, control.signal).then(
      (reply) => {
        if (control.signal.aborted) return;
        const state: State = reply.ok
          ? {
              step: 'done',
              result: new Blob([reply.bytes], { type: file.type }),
              signed: reply.signed,
              unchanged: reply.unchanged,
            }
          : { step: 'failed', problem: reply.problem };
        dispatch({ type: 'state', id, state });
      },
      () => {
        if (!control.signal.aborted) dispatch({ type: 'state', id, state: { step: 'failed', problem: 'load' } });
      },
    );
    return () => control.abort();
  }, [id, file, fast, shrink]);

  const add = useCallback((files: Iterable<File>) => dispatch({ type: 'add', files: [...files] }), []);
  const setFast = useCallback((value: boolean) => dispatch({ type: 'mode', fast: value }), []);
  return { items, fast, add, setFast };
}
