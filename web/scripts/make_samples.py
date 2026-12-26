"""Write the example workbooks of the page. The orders in them are invented.

Run from the repository root: python web/scripts/make_samples.py (needs openpyxl)
"""

import random
from datetime import date, timedelta
from pathlib import Path

from openpyxl import Workbook
from openpyxl.styles import Font

FOLDER = Path(__file__).resolve().parents[1] / "public"
TEXTS = {
    "example.xlsx": ("Orders", ["Order", "Date", "Store", "Product", "Quantity", "Price", "Discount", "Total"]),
    "exemplo.xlsx": ("Pedidos", ["Pedido", "Data", "Loja", "Produto", "Quantidade", "Preço", "Desconto", "Total"]),
}


def write(name: str, title: str, header: list[str]) -> None:
    rng = random.Random(7)
    book = Workbook()
    sheet = book.active
    sheet.title = title
    sheet.append(header)
    for cell in sheet[1]:
        cell.font = Font(bold=True)
    sheet.freeze_panes = "A2"
    start = date(2026, 1, 2)
    for i in range(6000):
        price = round(rng.lognormvariate(3.4, 0.7), 2)
        quantity = rng.choice([1, 1, 1, 2, 2, 3, 4, 6, 12])
        discount = rng.choice([0, 0, 0, 0.05, 0.1])
        total = round(price * quantity * (1 - discount), 2)
        day = start + timedelta(days=i // 20)
        sheet.append([10001 + i, day, rng.randint(1, 14), rng.randint(200, 640), quantity, price, discount, total])
    for column in "ABCDEFGH":
        sheet.column_dimensions[column].width = 13
    book.save(FOLDER / name)


for file, (tab, columns) in TEXTS.items():
    write(file, tab, columns)
