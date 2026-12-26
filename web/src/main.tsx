import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

import '@fontsource-variable/archivo/wdth.css';

import App from './App.tsx';
import './index.css';
import { createShrinker } from './shrinker.ts';
import { countVisits } from './visits.ts';

const root = document.getElementById('root');
if (!root) throw new Error('missing #root element');

countVisits();
createRoot(root).render(
  <StrictMode>
    <App shrink={createShrinker()} />
  </StrictMode>,
);
