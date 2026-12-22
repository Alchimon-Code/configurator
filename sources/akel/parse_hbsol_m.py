"""HBSOL-M (AC), MCB-L-HBSOL-M, каталог BA47_HBSOL-M_07.2026 → hbsol_m_items.json.
Код заказа = префикс серии (512 — B, 513 — C, 514 — D) + полюса (1–4) + номинал 2 цифры (01…63).
Таблицы «Информация для заказа» — PDF стр. 7 (печатн. 12–13). Проверено по изображению.
Icu зависит от номинала (стр. 10 печатн.): 1–25 А — 25 кА; 32–40 А — 20 кА; 50–63 А — 15 кА.
Аксессуары — PDF стр. 6 (печатн. 11), таблица «Информация для заказа аксессуаров» (проверено по изображению)."""
import json, pathlib
HERE = pathlib.Path(__file__).parent
OUT = HERE / 'hbsol_m_items.json'
IN = [1, 2, 3, 4, 6, 10, 16, 20, 25, 32, 40, 50, 63]
PREFIX = {'B': '512', 'C': '513', 'D': '514'}
def icu(c):
    return 25 if c <= 25 else (20 if c <= 40 else 15)
items = []
for curve in 'BCD':
    for poles in (1, 2, 3, 4):
        for c in IN:
            sku = f'{PREFIX[curve]}{poles}{c:02d}'
            items.append(dict(s=sku, poles=poles, curve=curve, cur=c, icu=icu(c), src='BA47_HBSOL-M_07.2026', pg=7))
ACC = [
    ('430608', 'ДК-BA47-HBSOL-M-AX', '1 переключающий контакт, 6А при 230 VAC / 3A при 400 VAC, 2A при 48 VDC / 0,5А при 220 VDC'),
    ('430609', 'ДК-BA47-HBSOL-M-AL', '1 переключающий контакт, 6А при 230 VAC / 3A при 400 VAC, 2A при 48 VDC / 1A при 125 VDC, 0,5А при 250 VDC'),
    ('430606', 'ДК-BA47-HBSOL-M-AXL', '2 переключающих контакта, 6А при 230 VAC / 3A при 400 VAC, 2A при 48 VDC / 1A при 125 VDC, 0,5А при 250 VDC'),
    ('430603', 'HP SHT MCB-HBSOL-M 100-415VAC', 'шунтовой расцепитель 110–415 VAC'),
    ('430607', 'ДК-BA47-HBSOL-M-AX+SHT AC100~415V/DC110~130V', 'доп. контакт + независимый расцепитель'),
    ('430611', 'ДК AX+HP SHT MCB-HBSOL-M 12-24V AC/DC', 'доп. контакт + независимый расцепитель 12–24 V AC/DC'),
    ('430602', 'HP SHT MCB-HBSOL-M 12-24V AC/DC', 'независимый расцепитель 12–24 V AC/DC'),
    ('430600', 'РПВ EH MCB-HBSOL-M', 'поворотная выносная рукоятка'),
    ('430610', 'MCB-БЗ', 'блокировка замком'),
    ('515500', 'MCB-ШГ101 HBSOL', 'шинка гребенчатая 1P (L1), вывод штыревой'),
    ('515501', 'MCB-ШГ201 HBSOL', 'шинка гребенчатая 2P (L1+L2), вывод штыревой'),
    ('515502', 'MCB-ШГ301 HBSOL', 'шинка гребенчатая 3P (L1+L2+L3), вывод штыревой'),
    ('515503', 'MCB-ШГ401 HBSOL', 'шинка гребенчатая 4P (L1+L2+L3+N), вывод штыревой'),
]
acc = [dict(s=s, n=f'{m}: {d}', src='BA47_HBSOL-M_07.2026', pg=6) for s, m, d in ACC]
json.dump({'items': items, 'acc': acc}, open(OUT, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
print('items', len(items), 'acc', len(acc), items[0], items[-1])
