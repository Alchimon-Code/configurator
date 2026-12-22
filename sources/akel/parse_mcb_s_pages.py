"""BA47-MCB-S.pdf, стр. 6 (печатн. 10–11) и стр. 7 (печатн. 12–13): таблицы «Информация для заказа».
Значения сверены по изображениям страниц (колонки и строки таблиц).
- MCB-M120H: In 80/100/125 А × 1P–4P × кривые C/D → 24 артикула (400469–400498)
- MCD (выключатели нагрузки, стр. 6): In 16…125 А × 1P–4P → 36 артикулов (411016–414125)
- ARP-RCBO (АВДТ, стр. 7): In 6–32 А, 1P+N, кривые B/C/D × 30/100/300 мА → 54 артикула (400800–400853)
- VDN-RCCB (УЗО, стр. 7): In 16–63 А, 2P/4P × 30/100/300 мА → 30 артикулов (400600–400629)
Вывод: mcbs_pages_items.json"""
import json, pathlib
HERE = pathlib.Path(__file__).parent
OUT = HERE / 'mcbs_pages_items.json'
items = []

# MCB-M120H, стр. 6: строки In, колонки 1P C,1P D, 2P C,2P D, 3P C,3P D, 4P C,4P D
M120 = {80: [400469, 400484, 400472, 400487, 400475, 400490, 400481, 400496],
        100: [400470, 400485, 400473, 400488, 400476, 400491, 400482, 400497],
        125: [400471, 400486, 400474, 400489, 400477, 400492, 400483, 400498]}
for cur, codes in M120.items():
    for k, sku in enumerate(codes):
        poles = k // 2 + 1
        curve = 'C' if k % 2 == 0 else 'D'
        items.append(dict(c='mcbs_m120h', s=str(sku), poles=poles, curve=curve, cur=cur, pg=6))

# MCD, стр. 6: 1P=411xxx, 2P=412xxx, 3P=413xxx, 4P=414xxx, суффикс = In
for cur in (16, 20, 25, 40, 50, 63, 80, 100, 125):
    for poles in (1, 2, 3, 4):
        items.append(dict(c='mcbs_mcd', s=str(410000 + 1000 * poles + cur), poles=poles, cur=cur, pg=6))

# ARP-RCBO, стр. 7: строки In; колонки 30 мА B,C,D | 100 мА B,C,D | 300 мА B,C,D
ARP = {6: [400800, 400818, 400836, 400801, 400819, 400837, 400802, 400820, 400838],
       10: [400803, 400821, 400839, 400804, 400822, 400840, 400805, 400823, 400841],
       16: [400806, 400824, 400842, 400807, 400825, 400843, 400808, 400826, 400844],
       20: [400809, 400827, 400845, 400810, 400828, 400846, 400811, 400829, 400847],
       25: [400812, 400830, 400848, 400813, 400831, 400849, 400814, 400832, 400850],
       32: [400815, 400833, 400851, 400816, 400834, 400852, 400817, 400835, 400853]}
for cur, codes in ARP.items():
    for k, sku in enumerate(codes):
        leak = (30, 100, 300)[k // 3]
        curve = 'BCD'[k % 3]
        items.append(dict(c='mcbs_arp', s=str(sku), cur=cur, leak=leak, curve=curve, pg=7))

# VDN-RCCB, стр. 7: строки In; колонки 30 мА 2P,4P | 100 мА 2P,4P | 300 мА 2P,4P
VDN = {16: [400600, 400615, 400601, 400616, 400602, 400617],
       25: [400603, 400618, 400604, 400619, 400605, 400620],
       32: [400606, 400621, 400607, 400622, 400608, 400623],
       40: [400609, 400624, 400610, 400625, 400611, 400626],
       63: [400612, 400627, 400613, 400628, 400614, 400629]}
for cur, codes in VDN.items():
    for k, sku in enumerate(codes):
        leak = (30, 100, 300)[k // 2]
        poles = 2 if k % 2 == 0 else 4
        items.append(dict(c='mcbs_vdn', s=str(sku), poles=poles, cur=cur, leak=leak, pg=7))

json.dump({'items': items}, open(OUT, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
print('items', len(items), {c: sum(1 for i in items if i['c'] == c) for c in sorted({i['c'] for i in items})})
