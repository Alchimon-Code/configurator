# -*- coding: utf-8 -*-
"""Загрузка официального прайс-листа Wiren Board (wirenboard.com/ru/catalog/pricelist/)
-> wb_catalog.json.gz + wb_plc_db.json.

Использует только стандартную библиотеку Python.
"""
import gzip
import html as htmllib
import json
import os
import re
import urllib.request

OUT_DIR = os.path.dirname(os.path.abspath(__file__))
URL_PRICELIST = 'https://wirenboard.com/ru/catalog/pricelist/'
UA = {
    'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/131.0',
    'Accept-Language': 'ru-RU,ru;q=0.9',
}


def clean_txt(s):
    return re.sub(r'\s+', ' ', htmllib.unescape(re.sub(r'<[^>]+>', ' ', s))).strip()


def parse_rub(s):
    t = clean_txt(s)
    if not t or t.startswith(('+', '-')) or '₽' not in t:
        return None
    digits = re.sub(r'[^\d.,]', '', t).replace(',', '.')
    try:
        v = float(digits)
    except ValueError:
        return None
    if v <= 0:
        return None
    return int(v) if v.is_integer() else round(v, 2)


def classify(sku, name):
    su = sku.upper()
    nl = name.lower()
    if su.startswith(('WB8', 'WB7', 'WB6', 'WBE2-', 'WBE3-')) or 'wiren board 8' in nl or 'wiren board 7' in nl or 'контроллер' in nl:
        return 'w_plc'
    if su.startswith(('WB-MR', 'WB-MDM', 'WB-MCM', 'WB-MAI', 'WB-MAO', 'WB-MIO', 'WBIO-', 'WB-LED', 'WB-MWAC', 'WB-MRM')) or \
       any(k in nl for k in ('реле ', 'ввода', 'вывода', 'диммер', 'сухого контакта')):
        return 'w_io'
    return 'w_meas'


def main():
    print('[step 1] Загружаем прайс-лист Wiren Board...')
    req = urllib.request.Request(URL_PRICELIST, headers=UA)
    page = urllib.request.urlopen(req, timeout=20).read().decode('utf-8', 'ignore')
    print(f'  HTML: {len(page):,} байт')

    rows = []
    seen = set()
    cur_group = 'Wiren Board'
    cur_url = URL_PRICELIST

    for tr in re.findall(r'<tr[^>]*>(.*?)</tr>', page, re.S):
        tds = re.findall(r'<t[hd][^>]*>(.*?)</t[hd]>', tr, re.S)
        if not tds:
            continue
        if len(tds) == 1:
            t = clean_txt(tds[0])
            if t and t.lower() not in ('опции', 'стандартные конфигурации', 'название'):
                cur_group = t
                m_href = re.search(r'href=["\']([^"\']+)["\']', tds[0])
                if m_href:
                    u = m_href.group(1)
                    cur_url = u if u.startswith('http') else 'https://wirenboard.com' + u
            continue
        if len(tds) < 3:
            continue
        raw_name = clean_txt(tds[0])
        sku = clean_txt(tds[1])
        price_raw = clean_txt(tds[2])
        if raw_name == 'Название' or sku == 'Артикул':
            continue
        # Пропускаем строки-дельты опций («+ 2 000 ₽», «-»)
        if price_raw.startswith(('+', '-')) or sku in ('-', ''):
            continue
        # Игнорируем описательные строки без артикула
        if not re.match(r'^[A-Za-z0-9][A-Za-z0-9\-\./_]+$', sku):
            continue
        price = parse_rub(tds[2])
        if sku in seen:
            continue
        seen.add(sku)
        m_href = re.search(r'href=["\']([^"\']+)["\']', tds[0])
        if m_href:
            u = m_href.group(1)
            item_url = u if u.startswith('http') else 'https://wirenboard.com' + u
        else:
            item_url = cur_url
        if raw_name.lower() in ('базовая конфигурация', 'стандартная конфигурация') or len(raw_name) < 20:
            full_name = f'{cur_group} ({raw_name}) {sku}, Wiren Board'
        elif re.match(r'^(Модуль|Контроллер|Блок питания|Преобразователь|Разветвитель|Терминатор|Трансформатор|Панель|Датчик|Измеритель|Многоканальный|Трехфазный|Антенна|Корпус|Крепление|Промышленная|Частотный|Сетевая|Диммер|Комплект|Шлюз|Усилитель|\d+-канальный|Кабель|Адаптер|Блок\s|Реле|Держатель|Переходник|Наклейк)', raw_name, re.I):
            full_name = f'{raw_name}, Wiren Board'
        elif cur_group and cur_group.lower() not in raw_name.lower():
            full_name = f'{cur_group}: {raw_name}, Wiren Board'
        else:
            full_name = f'{raw_name}, Wiren Board'
        cat = classify(sku, full_name)
        rows.append([sku, full_name, price, cur_group, cat, item_url])

    os.makedirs(OUT_DIR, exist_ok=True)
    out_cat = os.path.join(OUT_DIR, 'wb_catalog.json.gz')
    with gzip.open(out_cat, 'wt', encoding='utf-8', compresslevel=9) as f:
        json.dump({'date': '25.12.2026', 'rows': rows}, f, ensure_ascii=False, separators=(',', ':'))

    by_sku = {r[0]: r for r in rows}
    print(f'  Всего позиций Wiren Board: {len(rows)}')
    for r in rows[:35]:
        print(f'    {r[0]:<24} | {str(r[2]):>8} | {r[4]} | {r[1][:65]}')

    # Подбираем проверенные артикулы для калькулятора сигналов
    def find_sku(prefixes):
        for px in prefixes:
            for r in rows:
                if r[0].upper() == px.upper() or r[0].upper().startswith(px.upper()):
                    return dict(s=r[0], n=r[1], p=r[2])
        return None

    wb_db = {
        'cpu': find_sku(['WB8-2G-32G-IND', 'WB8-1G-8G-IND', 'WB8.5-ALL', 'WB8']),
        'di': [
            dict(**find_sku(['WBIO-DI-WD-14']), di=14, do=0, ai=0, ao=0, bus='WBIO', role='14 DI (сух. контакт/24В)') if find_sku(['WBIO-DI-WD-14']) else None,
            dict(**find_sku(['WB-MCM8']), di=8, do=0, ai=0, ao=0, bus='RS-485', role='8 DI (RS-485, счётчики)') if find_sku(['WB-MCM8']) else None,
        ],
        'do_r': [
            dict(**find_sku(['WBIO-DO-R1G-16']), di=0, do=16, ai=0, ao=0, out_t='Реле', bus='WBIO', role='16 DO реле (WBIO)') if find_sku(['WBIO-DO-R1G-16']) else None,
            dict(**find_sku(['WBIO-DO-R10A-8']), di=0, do=8, ai=0, ao=0, out_t='Реле', bus='WBIO', role='8 DO реле 10А (WBIO)') if find_sku(['WBIO-DO-R10A-8']) else None,
        ],
        'do_t': [
            dict(**find_sku(['WBIO-DO-SSR-8']), di=0, do=8, ai=0, ao=0, out_t='Транзистор', bus='WBIO', role='8 DO SSR (WBIO)') if find_sku(['WBIO-DO-SSR-8']) else None,
        ],
        'ai': find_sku(['WB-MAI6', 'WB-MAI2']),
        'ao': find_sku(['WB-MAO4']),
        'mio': find_sku(['WB-MIO']),
        'psu': find_sku(['LI60-20B24PR2', 'LI30-20B24PR2', 'HDR-60-24']),
        'psu_big': find_sku(['LI100-20B24PR2', 'LI150-20B24PR2', 'LI60-20B24PR2']),
    }
    wb_db['di'] = [x for x in wb_db['di'] if x]
    wb_db['do_r'] = [x for x in wb_db['do_r'] if x]
    wb_db['do_t'] = [x for x in wb_db['do_t'] if x]

    out_db = os.path.join(OUT_DIR, 'wb_plc_db.json')
    with open(out_db, 'w', encoding='utf-8') as f:
        json.dump(wb_db, f, ensure_ascii=False, indent=2)
    print(f'[done] wb_catalog.json.gz ({os.path.getsize(out_cat)/1e3:.1f} КБ) и wb_plc_db.json')
    print('  WB DB keys:', {k: (v['s'] if isinstance(v, dict) else [x['s'] for x in v]) for k, v in wb_db.items() if v})


if __name__ == '__main__':
    main()
