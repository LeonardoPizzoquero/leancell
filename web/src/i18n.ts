import type { Problem } from './shrinker.ts';

export type Lang = 'en' | 'pt';

export interface Texts {
  locale: string;
  title: string;
  heading: string;
  lead: string;
  choose: string;
  example: string;
  exampleFile: string;
  drop: string;
  smallest: string;
  smallestHint: string;
  scale: string;
  scaleDone: (gone: number) => string;
  files: string;
  waiting: string;
  working: string;
  download: string;
  unchanged: string;
  signed: string;
  problems: Record<Problem, string>;
  was: string;
  now: string;
  removes: string;
  removesText: string;
  before: string;
  after: string;
  savings: string;
  savingsText: string;
  opens: string;
  readers: [string, string][];
  limits: string;
  limitList: string[];
  many: string;
  manyText: string;
  privacy: string;
  language: string;
}

export const TEXTS: Record<Lang, Texts> = {
  en: {
    locale: 'en',
    title: 'leancell: make Excel files smaller',
    heading: 'Smaller Excel files, same content',
    lead: 'Works with .xlsx and .xlsm. The files stay on your computer: this page does the work, without a server.',
    choose: 'Choose workbooks',
    example: 'Use an example',
    exampleFile: 'example.xlsx',
    drop: 'Drop the files here',
    smallest: 'Look for the smallest size',
    smallestHint: 'Saves about 3 points more. Can take minutes.',
    scale: 'Each cell is 1% of the file.',
    scaleDone: (gone) => `Each cell is 1% of the file. ${gone} are gone.`,
    files: 'Your files',
    waiting: 'Waiting',
    working: 'Working',
    download: 'Download',
    unchanged: 'Already as small as it gets',
    signed: 'Signed file, left as it is',
    problems: {
      locked: 'Has a password, or is in the old .xls format. Save it as .xlsx without a password.',
      unsupported: 'Not an Excel workbook.',
      damaged: 'The file is damaged and does not open.',
      mismatch: 'The result was not identical, so it was thrown away. Keep the original.',
      memory: 'Too large for the browser. Use the command below.',
      load: 'The page did not load completely. Reload it and try again.',
    },
    was: 'before',
    now: 'after',
    removes: 'What leaves the file',
    removesText:
      'Excel stores the name of every cell. The standard makes names optional where the position gives them away. leancell removes those, packs the rest again, and compares the result with the original, cell by cell.',
    before: 'As Excel saves it',
    after: 'After leancell',
    savings: 'Savings',
    savingsText:
      'Median of 49 public workbooks from eight open-data portals. Packing the same files again as ZIP saves 17%. Files full of numbers save the most; files that are mostly pictures save little.',
    opens: 'Where the result opens',
    readers: [
      ['Excel, LibreOffice', 'opens'],
      ['pandas, openpyxl, calamine, SheetJS', 'opens'],
      ['ExcelJS', 'does not open'],
      ['Google Sheets, Numbers, Power BI', 'not tested'],
    ],
    limits: 'Limits',
    limitList: [
      'When Excel saves the file again, the size returns. Use it for files that you send, publish or keep.',
      'Files with a digital signature are not changed.',
      'Pictures are not made smaller.',
    ],
    many: 'Many files, or very large ones',
    manyText: 'The same program runs as a command, and as a library for Python and Rust.',
    privacy: 'Privacy',
    language: 'Language',
  },
  pt: {
    locale: 'pt-BR',
    title: 'leancell: diminuir planilhas do Excel',
    heading: 'Planilhas do Excel menores, com o mesmo conteúdo',
    lead: 'Funciona com .xlsx e .xlsm. Os arquivos ficam no seu computador: esta página faz o trabalho, sem servidor.',
    choose: 'Escolher planilhas',
    example: 'Usar um exemplo',
    exampleFile: 'exemplo.xlsx',
    drop: 'Solte os arquivos aqui',
    smallest: 'Procurar o menor tamanho',
    smallestHint: 'Economiza cerca de 3 pontos a mais. Pode levar minutos.',
    scale: 'Cada célula é 1% do arquivo.',
    scaleDone: (gone) => `Cada célula é 1% do arquivo. ${gone} saíram.`,
    files: 'Seus arquivos',
    waiting: 'Na fila',
    working: 'Diminuindo',
    download: 'Baixar',
    unchanged: 'Já está no menor tamanho',
    signed: 'Arquivo assinado, mantido como está',
    problems: {
      locked: 'Tem senha ou está no formato antigo .xls. Salve como .xlsx, sem senha.',
      unsupported: 'Não é uma planilha do Excel.',
      damaged: 'O arquivo está danificado e não abre.',
      mismatch: 'O resultado não ficou idêntico e foi descartado. Fique com o original.',
      memory: 'Grande demais para o navegador. Use o comando abaixo.',
      load: 'A página não carregou por completo. Recarregue e tente de novo.',
    },
    was: 'antes',
    now: 'depois',
    removes: 'O que sai do arquivo',
    removesText:
      'O Excel grava o nome de cada célula. O padrão do formato torna o nome opcional quando a posição já o revela. O leancell tira esses nomes, comprime o resto de novo e compara o resultado com o original, célula por célula.',
    before: 'Como o Excel salva',
    after: 'Depois do leancell',
    savings: 'Economia',
    savingsText:
      'Mediana de 49 planilhas públicas de oito portais de dados abertos. Comprimir os mesmos arquivos de novo como ZIP economiza 17%. Arquivos cheios de números economizam mais; os que são quase só imagens, pouco.',
    opens: 'Onde o resultado abre',
    readers: [
      ['Excel, LibreOffice', 'abre'],
      ['pandas, openpyxl, calamine, SheetJS', 'abre'],
      ['ExcelJS', 'não abre'],
      ['Google Planilhas, Numbers, Power BI', 'não testado'],
    ],
    limits: 'Limites',
    limitList: [
      'Quando o Excel salva o arquivo de novo, o tamanho volta. Use em arquivos que você envia, publica ou guarda.',
      'Arquivos com assinatura digital não são alterados.',
      'As imagens não ficam menores.',
    ],
    many: 'Muitos arquivos, ou arquivos muito grandes',
    manyText: 'O mesmo programa funciona como comando e como biblioteca para Python e Rust.',
    privacy: 'Privacidade',
    language: 'Idioma',
  },
};

const KEY = 'leancell-lang';

export function preferredLang(): Lang {
  const saved = localStorage.getItem(KEY);
  if (saved === 'en' || saved === 'pt') return saved;
  return navigator.language.toLowerCase().startsWith('pt') ? 'pt' : 'en';
}

export function rememberLang(lang: Lang): void {
  localStorage.setItem(KEY, lang);
}
