import { formatSize, saving, smallName } from './format.ts';
import type { Texts } from './i18n.ts';
import type { Item } from './useQueue.ts';

function download(blob: Blob, name: string) {
  const url = URL.createObjectURL(blob);
  const link = document.createElement('a');
  link.href = url;
  link.download = name;
  link.click();
  // Some browsers start to read the address only after the click has ended.
  setTimeout(() => URL.revokeObjectURL(url), 60_000);
}

export function FileRow({ item, texts }: { item: Item; texts: Texts }) {
  const { state } = item;
  const size = (bytes: number) => formatSize(bytes, texts.locale);
  return (
    <li className="file">
      <span className="file-name">{item.name}</span>
      {state.step === 'done' && !state.unchanged ? (
        <>
          <span className="sizes">
            <span className="old">
              <span className="unseen">{texts.was} </span>
              {size(item.file.size)}
            </span>{' '}
            <span className="new">
              <span className="unseen">{texts.now} </span>
              {size(state.result.size)}
            </span>
          </span>
          <span className="saved">−{saving(item.file.size, state.result.size)}%</span>
          <button
            type="button"
            className="main"
            aria-label={`${texts.download} ${smallName(item.name)}`}
            onClick={() => download(state.result, smallName(item.name))}
          >
            {texts.download}
          </button>
        </>
      ) : (
        <span className={state.step === 'failed' ? 'note problem' : 'note'}>
          {state.step === 'waiting' && texts.waiting}
          {state.step === 'working' && <span className="working">{texts.working}</span>}
          {state.step === 'done' && (state.signed ? texts.signed : texts.unchanged)}
          {state.step === 'failed' && texts.problems[state.problem]}
        </span>
      )}
    </li>
  );
}
