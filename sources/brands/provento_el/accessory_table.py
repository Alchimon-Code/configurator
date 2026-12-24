"""Таблица артикулов принадлежностей Провенто (Технический каталог 2025, стр. 304–306).

Строка таблицы: «КОД  Наименование  Стр.». Название и номер страницы могут переноситься на следующую строку.
Разбор: новая запись начинается с латинского кода; строки с кириллицы продолжают название.
Выход: accessory_table.json — список {code, name, page}; записи без названия или страницы помечаются.
"""
import json, os, re

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = '/home/user/sources/brands/provento_el/cat2/catalog.txt'
OUT = os.path.join(HERE, 'accessory_table.json')
START = re.compile(r'^[A-Z][A-Z0-9.()X\s]*?(?=\s[А-ЯЁа-яё«“])|^[A-Z][A-Z0-9.()X\s]+$')


def pages(text):
    parts = re.split(r'\n=== PAGE (\d+) ===\n', text.replace('\r', ''))
    return {int(parts[i]): parts[i + 1] for i in range(1, len(parts), 2)}


def parse():
    d = pages(open(SRC, encoding='utf-8').read())
    recs = []
    for p in (304, 305, 306):
        body = d[p].split('Стр.', 1)[-1]
        cur = None
        for raw in body.split('\n'):
            ln = raw.strip()
            if not ln or ln.startswith('===') or ln.startswith('Технический') or ln.startswith('ИНФОРМАЦИЯ'):
                continue
            if re.match(r'^[A-Z]', ln):
                if cur:
                    recs.append(cur)
                cur = {'raw': ln, 'page_src': p}
            elif cur:
                cur['raw'] += ' ' + ln
        if cur:
            recs.append(cur)
    out = []
    for r in recs:
        raw = re.sub(r'\s+', ' ', r['raw']).strip()
        m = re.search(r'\s(\d{1,3})$', raw)
        page = int(m.group(1)) if m else None
        body = raw[:m.start()] if m else raw
        mc = re.match(r'^([A-Z][A-Z0-9.()X]*(?: [A-Z0-9.()X]+)*?)(?=\s+[А-ЯЁа-яё«“(]|$)', body)
        if mc:
            code = mc.group(1).strip()
            name = body[mc.end():].strip()
        else:
            code, name = body, ''
        out.append({'code': code, 'name': name, 'page': page, 'src_page': r['page_src']})
    return out


def main():
    rows = parse()
    json.dump(rows, open(OUT, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    noname = sum(1 for r in rows if not r['name'])
    nopage = sum(1 for r in rows if r['page'] is None)
    print('записей', len(rows), 'без названия', noname, 'без страницы', nopage)


if __name__ == '__main__':
    main()
