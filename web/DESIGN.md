# Design notes

**Subject.** Excel files that are too heavy to send. **Audience.** People in an office, most of them without a terminal, on a
computer. **Primary job.** Take a workbook, give back a smaller one, and show how much went away.

The vernacular comes from the printed spreadsheet: green-bar continuous paper with sprocket holes, the violet ink of a printer
ribbon, a red pen for what is crossed out, and the names of the cells (`A1`, `B1`), which are also what the program removes.

## Tokens

| Name   | Hex       | Role                                   |
| ------ | --------- | -------------------------------------- |
| Paper  | `#FFFFFF` | the page                               |
| Band   | `#E1F0E5` | every other row, as on green-bar paper |
| Rule   | `#9DC4A8` | lines of the sheet, borders            |
| Desk   | `#C9D6CD` | behind the paper                       |
| Ribbon | `#2B2663` | text, the primary action               |
| Pen    | `#B8261B` | what leaves the file, and errors       |

**Type.** Archivo, one family with a width axis. The width carries the idea: the old size is set wide, the new one narrow.
Code is the only monospaced text.

## Layout

```
o | leancell                                   PT EN  GitHub | o
o | Smaller Excel files,             |   | A | B | C | ... J | o
o | same content                     | 1 | A1| B1| C1|       | o
o | [ Choose workbooks ]  example    | 2 | A2| B2|           | o
o | [ ] look for the smallest size   | ..                    | o
o |----------------------------------------------------------| o
o | report.xlsx    2.4 MB -> 0.4 MB    -84%      [ Download ] | o
```

Left aligned. The sheet follows the text on phones, where the sprocket holes go away.

## Principles

- The sheet of 100 cells is the memorable thing, and it is a chart: each cell is 1% of the files. When a workbook is done, the
  cells that left lose their name and their ink. It is also the drop target.
- The page says what happens to the file and where its limits are, and nothing else.
- One motion moment: the cells empty in order, once. None with reduced motion.
