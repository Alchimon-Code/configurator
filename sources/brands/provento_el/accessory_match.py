"""Сопоставление принадлежностей прайса Провенто (разделы 8–10) с таблицей артикулов каталога 2025 (стр. 304–306).

Название в прайсе без количества в упаковке («100шт.») сравнивается с названием строки таблицы.
Однозначно (точное совпадение или близость ≥ 0,9 при втором кандидате < 0,85) — тип по каталогу подключается.
Иначе — «ручная проверка по каталогу». Ключ — артикул из прайса (art), он настоящий.
Вход: accessory_table.json (accessory_table.py), price_items.json. Выход: accessory_match.json.
"""
import difflib, json, os, re

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, 'accessory_match.json')
PRICE = os.path.join(HERE, 'price_items.json')
TABLE = os.path.join(HERE, 'accessory_table.json')
SECTIONS = ('8', '9', '10')


def norm(s):
    s = s.lower().replace('ё', 'е')
    s = re.sub(r'\d+\s*шт\.?', '', s)
    s = re.sub(r'[^0-9a-zа-я]+', ' ', s)
    return re.sub(r'\s+', ' ', s).strip()


def main():
    table = [r for r in json.load(open(TABLE, encoding='utf-8')) if r['name']]
    tn = [(norm(r['name']), r) for r in table]
    price = json.load(open(PRICE, encoding='utf-8'))
    out = {}
    for x in price:
        if (x.get('sec') or '').split('.')[0] not in SECTIONS:
            continue
        k = norm(x['name'])
        exact = [r for n, r in tn if n == k]
        if len(exact) == 1:
            r = exact[0]
            out[x['art']] = {'status': 'ok', 'code': r['code'], 'page': r['page'], 'how': 'точное название'}
            continue
        if len(exact) > 1:
            out[x['art']] = {'status': 'manual', 'note': 'одинаковое название в нескольких строках таблицы'}
            continue
        sc = sorted(((difflib.SequenceMatcher(None, k, n).ratio(), r) for n, r in tn), key=lambda z: -z[0])
        if sc and sc[0][0] >= 0.9 and (len(sc) < 2 or sc[1][0] < 0.85):
            r = sc[0][1]
            out[x['art']] = {'status': 'ok', 'code': r['code'], 'page': r['page'], 'how': f'близкое название {sc[0][0]:.2f}'}
        else:
            out[x['art']] = {'status': 'manual', 'note': 'нет однозначного названия в таблице каталога'}
    json.dump(out, open(OUT, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    ok = sum(1 for v in out.values() if v['status'] == 'ok')
    print('принадлежностей', len(out), 'однозначно', ok, 'ручная проверка', len(out) - ok)


if __name__ == '__main__':
    main()
