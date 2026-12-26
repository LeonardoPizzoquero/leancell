import type { CSSProperties } from 'react';

const COLUMNS = [...'ABCDEFGHIJ'];
const ROWS = COLUMNS.map((_, i) => i + 1);

/** 100 cells, one for each 1% of the files. The cells that left are at the end, without a name. */
export function Sheet({ gone, label }: { gone: number; label: string }) {
  const kept = 100 - gone;
  return (
    <div className="sheet" role="img" aria-label={label}>
      <span className="corner" />
      {COLUMNS.map((column) => (
        <span key={column} className="head">
          {column}
        </span>
      ))}
      {ROWS.map((row) => (
        <div key={row} className="row">
          <span className="head">{row}</span>
          {COLUMNS.map((column, i) => {
            const index = (row - 1) * 10 + i;
            const style = { '--turn': 99 - index } as CSSProperties;
            return (
              <span key={column} className={index < kept ? 'cell' : 'cell gone'} style={style}>
                <span className="name">
                  {column}
                  {row}
                </span>
              </span>
            );
          })}
        </div>
      ))}
    </div>
  );
}
