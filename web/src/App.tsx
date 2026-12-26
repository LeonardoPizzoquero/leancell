import { useEffect, useRef, useState } from 'react';

import { FileRow } from './FileRow.tsx';
import { saving } from './format.ts';
import { type Lang, preferredLang, rememberLang, TEXTS } from './i18n.ts';
import { Sheet } from './Sheet.tsx';
import type { Shrink } from './shrinker.ts';
import { type Item, useQueue } from './useQueue.ts';

const REPOSITORY = 'https://github.com/LeonardoPizzoquero/leancell';
const AUTHOR = 'https://www.leonardopizzoquero.dev';

/** Whole percentage that left all finished files together. */
function totalSaving(items: Item[]): number {
  let before = 0;
  let after = 0;
  for (const { file, state } of items) {
    if (state.step !== 'done') continue;
    before += file.size;
    after += state.result.size;
  }
  return saving(before, after);
}

export default function App({ shrink }: { shrink: Shrink }) {
  const [lang, setLang] = useState<Lang>(preferredLang);
  const [dragging, setDragging] = useState(false);
  const input = useRef<HTMLInputElement>(null);
  const { items, fast, add, setFast } = useQueue(shrink);
  const texts = TEXTS[lang];
  const gone = totalSaving(items);

  useEffect(() => {
    document.documentElement.lang = texts.locale;
    document.title = texts.title;
  }, [texts]);

  useEffect(() => {
    const carriesFiles = (event: DragEvent) => event.dataTransfer?.types.includes('Files') ?? false;
    const over = (event: DragEvent) => {
      if (!carriesFiles(event)) return;
      event.preventDefault();
      setDragging(true);
    };
    const leave = (event: DragEvent) => {
      if (!event.relatedTarget) setDragging(false);
    };
    const drop = (event: DragEvent) => {
      if (!carriesFiles(event)) return;
      event.preventDefault();
      setDragging(false);
      add(event.dataTransfer?.files ?? []);
    };
    window.addEventListener('dragover', over);
    window.addEventListener('dragleave', leave);
    window.addEventListener('drop', drop);
    return () => {
      window.removeEventListener('dragover', over);
      window.removeEventListener('dragleave', leave);
      window.removeEventListener('drop', drop);
    };
  }, [add]);

  const chooseLang = (next: Lang) => {
    rememberLang(next);
    setLang(next);
  };

  const addExample = async () => {
    const answer = await fetch(`/${texts.exampleFile}`);
    if (answer.ok) add([new File([await answer.blob()], texts.exampleFile)]);
  };

  return (
    <div className="paper">
      <header>
        <span className="wordmark">leancell</span>
        <nav>
          <div role="group" aria-label={texts.language}>
            {(['pt', 'en'] as const).map((code) => (
              <button key={code} type="button" aria-pressed={lang === code} onClick={() => chooseLang(code)}>
                {code === 'pt' ? 'Português' : 'English'}
              </button>
            ))}
          </div>
          <a href={REPOSITORY}>GitHub</a>
        </nav>
      </header>

      <main>
        <section className="tool">
          <div className="intro">
            <h1>{texts.heading}</h1>
            <p>{texts.lead}</p>
            <div className="actions">
              <button type="button" className="main" onClick={() => input.current?.click()}>
                {texts.choose}
              </button>
              <button type="button" className="plain" onClick={() => void addExample()}>
                {texts.example}
              </button>
            </div>
            <input
              ref={input}
              type="file"
              accept=".xlsx,.xlsm"
              multiple
              hidden
              data-testid="files"
              onChange={(event) => {
                add(event.target.files ?? []);
                event.target.value = '';
              }}
            />
            <label className="mode">
              <input type="checkbox" checked={!fast} onChange={(event) => setFast(!event.target.checked)} />
              <span>
                {texts.smallest}
                <small>{texts.smallestHint}</small>
              </span>
            </label>
          </div>
          <figure className={dragging ? 'dragging' : undefined}>
            <Sheet gone={gone} label={gone > 0 ? texts.scaleDone(gone) : texts.scale} />
            {dragging && <p className="drop">{texts.drop}</p>}
            <figcaption aria-hidden="true">{gone > 0 ? texts.scaleDone(gone) : texts.scale}</figcaption>
          </figure>
        </section>

        <section aria-live="polite" aria-label={texts.files}>
          {items.length > 0 && (
            <ul className="files">
              {items.map((item) => (
                <FileRow key={item.id} item={item} texts={texts} />
              ))}
            </ul>
          )}
        </section>

        <section className="about">
          <h2>{texts.removes}</h2>
          <p>{texts.removesText}</p>
          <div className="code">
            <figure>
              <figcaption>{texts.before}</figcaption>
              <pre>
                {'<row'}
                <del> r="2"</del>
                {'>\n'}
                {['A2', 'B2', 'C2'].map((name, i) => (
                  <span key={name}>
                    {'  <c'}
                    <del> r="{name}"</del>
                    {`><v>${[52, 1604, 328][i]}</v></c>\n`}
                  </span>
                ))}
                {'</row>'}
              </pre>
            </figure>
            <figure>
              <figcaption>{texts.after}</figcaption>
              <pre>{'<row>\n  <c><v>52</v></c>\n  <c><v>1604</v></c>\n  <c><v>328</v></c>\n</row>'}</pre>
            </figure>
          </div>
        </section>

        <section className="about">
          <h2>{texts.savings}</h2>
          <p className="figure">39%</p>
          <p>{texts.savingsText}</p>
        </section>

        <section className="about">
          <h2>{texts.opens}</h2>
          <dl>
            {texts.readers.map(([program, result]) => (
              <div key={program}>
                <dt>{program}</dt>
                <dd>{result}</dd>
              </div>
            ))}
          </dl>
        </section>

        <section className="about">
          <h2>{texts.limits}</h2>
          <ul>
            {texts.limitList.map((limit) => (
              <li key={limit}>{limit}</li>
            ))}
          </ul>
        </section>

        <section className="about">
          <h2>{texts.many}</h2>
          <p>{texts.manyText}</p>
          <pre>{'pip install leancell\nleancell *.xlsx'}</pre>
        </section>
      </main>

      <footer>
        <a href={AUTHOR}>Leonardo Pizzoquero</a>
        <a href={`${AUTHOR}/${lang === 'pt' ? 'pt-br' : 'en'}/privacy`}>{texts.privacy}</a>
      </footer>
    </div>
  );
}
