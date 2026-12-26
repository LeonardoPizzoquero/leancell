import { act, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';

import App from './App.tsx';
import { rememberLang, TEXTS } from './i18n.ts';
import type { Reply, Shrink } from './shrinker.ts';

const workbook = (name: string, size = 1000) => new File([new Uint8Array(size)], name);
const done = (size: number, more = {}): Reply => {
  return { ok: true, bytes: new Uint8Array(size), signed: false, unchanged: false, ...more };
};

/** A shrinker whose replies the test gives by hand, in order. */
function byHand() {
  const calls: { fast: boolean; signal: AbortSignal; reply: (reply: Reply) => Promise<void> }[] = [];
  const shrink: Shrink = (_file, fast, signal) =>
    new Promise((resolve) => {
      calls.push({ fast, signal, reply: (reply) => act(async () => resolve(reply)) });
    });
  return { calls, shrink };
}

describe('App', () => {
  beforeEach(() => rememberLang('en'));

  it('makes files smaller one after the other and offers each result', async () => {
    const { calls, shrink } = byHand();
    render(<App shrink={shrink} />);
    await userEvent.upload(screen.getByTestId('files'), [workbook('a.xlsx'), workbook('b.xlsx')]);
    expect(calls).toHaveLength(1);
    expect(screen.getByText('Waiting')).toBeInTheDocument();

    await calls[0].reply(done(250));
    expect(screen.getByText('−75%')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Download a-small.xlsx' })).toBeInTheDocument();
    expect(screen.getByRole('img', { name: /75 are gone/ })).toBeInTheDocument();

    await calls[1].reply(done(750));
    expect(screen.getByRole('img', { name: /50 are gone/ })).toBeInTheDocument();
  });

  it('downloads the result under a new name', async () => {
    URL.createObjectURL = vi.fn(() => 'blob:result');
    let saved = '';
    vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(function (this: HTMLAnchorElement) {
      saved = this.download;
    });
    render(<App shrink={async () => done(10)} />);
    await userEvent.upload(screen.getByTestId('files'), workbook('report.xlsx'));
    await userEvent.click(await screen.findByRole('button', { name: /^Download/ }));
    expect(saved).toBe('report-small.xlsx');
  });

  it('does the files again when the mode changes, and forgets the work in progress', async () => {
    const { calls, shrink } = byHand();
    render(<App shrink={shrink} />);
    await userEvent.upload(screen.getByTestId('files'), workbook('a.xlsx'));
    await userEvent.click(screen.getByRole('checkbox'));
    expect(calls.map((call) => call.fast)).toEqual([true, false]);
    expect(calls[0].signal.aborted).toBe(true);
    await calls[0].reply(done(900));
    expect(screen.queryByText('−10%')).not.toBeInTheDocument();
    await calls[1].reply(done(100));
    expect(screen.getByText('−90%')).toBeInTheDocument();
  });

  it('explains a file that cannot be done, and goes on with the next', async () => {
    const { calls, shrink } = byHand();
    render(<App shrink={shrink} />);
    await userEvent.upload(screen.getByTestId('files'), [workbook('old.xlsx'), workbook('b.xlsx')]);
    await calls[0].reply({ ok: false, problem: 'locked' });
    expect(screen.getByText(TEXTS.en.problems.locked)).toBeInTheDocument();
    await calls[1].reply(done(1000, { signed: true, unchanged: true }));
    expect(screen.getByText(TEXTS.en.signed)).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: /^Download/ })).not.toBeInTheDocument();
  });

  it('changes and remembers the language', async () => {
    const { shrink } = byHand();
    const { unmount } = render(<App shrink={shrink} />);
    await userEvent.click(screen.getByRole('button', { name: 'Português' }));
    expect(screen.getByRole('heading', { level: 1 })).toHaveTextContent(TEXTS.pt.heading);
    expect(document.documentElement.lang).toBe('pt-BR');
    unmount();
    render(<App shrink={shrink} />);
    expect(screen.getByRole('heading', { level: 1 })).toHaveTextContent(TEXTS.pt.heading);
  });
});
