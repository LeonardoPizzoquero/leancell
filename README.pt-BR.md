# leancell

[![ci](https://github.com/LeonardoPizzoquero/leancell/actions/workflows/ci.yml/badge.svg)](https://github.com/LeonardoPizzoquero/leancell/actions/workflows/ci.yml)
[![PyPI](https://img.shields.io/pypi/v/leancell)](https://pypi.org/project/leancell/)
[![Licença: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Deixa planilhas do Excel menores sem mudar o que há nelas. [English](README.md)

```console
$ leancell mali-3w-2023.xlsx
mali-3w-2023-small.xlsx: 2437269 -> 382155 bytes (-84.3%), 6.3 s
```

O Excel grava no arquivo o nome de cada célula: `A1`, `B1`, `C1` e assim por diante. O padrão diz que ele é opcional, porque
uma célula sem nome fica à direita da anterior. Em um arquivo cheio de números, esses nomes podem ser mais da metade dos
bytes comprimidos. O leancell tira os que dá para deduzir, e o Excel abre o resultado normalmente.

**No navegador:** [leancell.leonardopizzoquero.dev](https://leancell.leonardopizzoquero.dev). Os arquivos não são enviados.

## Resultados

49 planilhas reais de oito portais de dados abertos, que o programa nunca tinha visto, medidas uma única vez com uma versão
congelada:

| | Comprimir de novo (ZIP, nível 9) | leancell |
|---|---:|---:|
| Economia mediana | 17% | **43%** |
| Menor e maior economia | | 1% e 89% |
| Arquivos que cresceram | 0 | 0 |

Planilhas cheias de números e textos curtos economizam mais. Uma planilha que é quase só imagens economiza pouco.

Depois, o Excel abriu os 49 resultados. Todos os valores e fórmulas eram iguais, assim como uma amostra dos formatos e o número de
gráficos, tabelas, comentários, links e regras. O openpyxl e o calamine leram os mesmos valores em todos.

## Instalação

```console
pip install leancell          # ou: uvx leancell relatorio.xlsx
```

As [versões](https://github.com/LeonardoPizzoquero/leancell/releases) têm o programa sozinho, sem Python. Com o Rust 1.88 ou mais
novo: `cargo install --git https://github.com/LeonardoPizzoquero/leancell`.

## Uso

```console
leancell relatorio.xlsx                  # grava relatorio-small.xlsx
leancell relatorio.xlsx -o saida.xlsx    # outro nome
leancell *.xlsx --fast                   # bem mais rápido, um pouco maior
leancell relatorio.xlsx --json           # um objeto JSON por arquivo, para scripts e agentes
```

Em Python, com arquivos ou com bytes:

```python
import leancell

report = leancell.shrink("relatorio.xlsx", "menor.xlsx")
print(f"{report.saving:.0%} menor")

small, report = leancell.shrink_bytes(data)  # antes de enviar um arquivo por uma aplicação web
```

Em Rust: `leancell::shrink(&bytes, &leancell::Options::default())`.

## O que abre o resultado

| Programa | |
|---|---|
| Excel, LibreOffice | sim |
| openpyxl e pandas, calamine, SheetJS, read-excel-file | sim |
| **ExcelJS** | **não**: ele precisa do nome de cada célula |

Testado no Excel 16 para Windows. Google Planilhas, Numbers e Power BI não foram testados. Se outro programa lê seus arquivos,
experimente com um deles antes.

## O que ele garante

- **O mesmo conteúdo.** O resultado é lido de volta e comparado com o original, célula por célula e parte por parte, antes de
  ser gravado. Uma aba com algo inesperado fica como está.
- **Nunca maior**, e o original não é alterado.
- Arquivos com assinatura digital não são mudados, porque qualquer mudança a quebraria. As macros ficam como estão.

## Limites

- Quando o Excel salva o arquivo de novo, ele grava os nomes outra vez, e o tamanho volta. O leancell serve para arquivos que
  você envia, publica ou guarda.
- Arquivos com senha e o formato antigo `.xls` são recusados.
- As imagens não ficam menores.

## Como funciona

Nas abas, ele tira os nomes de linhas e células que seguem a anterior, as dicas `spans` e `dyDescent` e os dígitos além do que um
número precisa (`0.28999999999999998` vira `0.29`, o mesmo número para o Excel). Células depois de um espaço vazio mantêm o nome,
e as que têm fórmula também, porque o openpyxl precisa dele; `--all-names` tira esses também. Ele remove a lista da ordem de
cálculo, que o Excel refaz. Depois comprime cada parte com o Zopfli, uma busca mais lenta para o mesmo formato ZIP.

## Licença

MIT
