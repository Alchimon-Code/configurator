# -*- coding: utf-8 -*-
"""Загрузка официальной номенклатуры ПЛК Regul (R500, R500S, R400, R050) с https://reglab.ru
+ архивная серия R200 со ссылкой на https://prosoftsystems.ru.
"""
import concurrent.futures
import json
import os
import re
import ssl
import time
import urllib.request
from html import unescape

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'modules.json')
CTX = ssl.create_default_context()
UA = {'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/125.0'}
SITEMAP = 'https://reglab.ru/sitemap-iblock-7.xml'
URL_R200 = 'https://prosoftsystems.ru/catalog/show/programmiruemyj-logicheskij-kontroller-regul-r200'

GROUP_MAP = {
    'moduli_istochnika_pitaniya': ('r_plc', 'Модуль питания'),
    'moduli_tsentralnogo_protsessora': ('r_plc', 'ЦПУ'),
    'blok_rasshireniya_setevykh_portov_tspu': ('r_plc', 'Расширение портов ЦПУ'),
    'moduli_kommunikatsionnogo_protsessora': ('r_io', 'Связь'),
    'moduli_analogovogo_vvoda': ('r_io', 'AI'),
    'moduli_analogovogo_vyvoda': ('r_io', 'AO'),
    'moduli_analogovye_kombinirovannye': ('r_io', 'AI/AO'),
    'moduli_diskretnogo_vvoda': ('r_io', 'DI'),
    'moduli_diskretnogo_vyvoda': ('r_io', 'DO'),
    'moduli_diskretnye_kombinirovannye': ('r_io', 'DI/DO'),
    'moduli_scheta_impulsov': ('r_io', 'FDI / счётчики'),
    'moduli_okonechnye': ('r_plc', 'Оконечный / шина'),
    'moduli_shassi': ('r_plc', 'Шасси и шина'),
    'klemmnye_kolodki': ('r_plc', 'Клеммные колодки'),
    'interfeysnye_moduli_rasshireniya_shiny': ('r_plc', 'Расширение шины'),
}


def fetch(url):
    req = urllib.request.Request(url, headers=UA)
    with urllib.request.urlopen(req, timeout=15, context=CTX) as r:
        return r.read().decode('utf-8', 'replace')


def clean(s):
    return re.sub(r'\s+', ' ', unescape(re.sub(r'<[^>]+>', ' ', s))).strip()


CYR_TO_LAT = str.maketrans('АВЕКМНОРСТУХ', 'ABEKMHOPCTYX')


def has_spec(specs, keywords):
    for k, v in specs.items():
        if any(kw in k for kw in keywords):
            vt = str(v or '').strip().lower()
            if vt not in ('', '-', '–', '—', 'нет', 'none'):
                return True
    return False


def parse_module_page(url):
    time.sleep(0.1)
    html = fetch(url)
    h1m = re.search(r'<h1[^>]*>(.*?)</h1>', html, re.S | re.I)
    sku = clean(h1m.group(1)).translate(CYR_TO_LAT) if h1m else ''
    if not sku or not re.match(r'^R\d{3}S?\s', sku):
        return None
    parts = url.strip('/').split('/')
    grp_slug = parts[-2] if len(parts) >= 2 else ''
    cat, grp = GROUP_MAP.get(grp_slug, ('r_io', 'Модуль'))

    # Извлекаем пары «параметр: значение» ТОЛЬКО из таблицы характеристик (не из SEO meta description!)
    specs = {}
    for tr in re.findall(r'<tr[^>]*>(.*?)</tr>', html, re.S | re.I):
        cells = [clean(c) for c in re.findall(r'<t[dh][^>]*>(.*?)</t[dh]>', tr, re.S | re.I)]
        if len(cells) >= 2 and cells[0] and cells[1]:
            specs[cells[0].lower()] = cells[1]

    text_all = ' '.join(f'{k}: {v}' for k, v in specs.items()).lower()

    ser_m = re.match(r'^(R\d{3}S?)', sku)
    ser_code = ser_m.group(1) if ser_m else 'R500'
    series = f'Regul {ser_code}'

    a = {'series': series, 'group': grp}
    # Описание
    prefix_map = {
        'ЦПУ': 'Модуль центрального процессора',
        'Модуль питания': 'Модуль источника питания',
        'Расширение портов ЦПУ': 'Блок расширения сетевых портов ЦПУ',
        'Связь': 'Коммуникационный модуль',
        'AI': 'Модуль аналогового ввода',
        'AO': 'Модуль аналогового вывода',
        'AI/AO': 'Комбинированный аналоговый модуль',
        'DI': 'Модуль дискретного ввода',
        'DO': 'Модуль дискретного вывода',
        'DI/DO': 'Комбинированный дискретный модуль',
        'FDI / счётчики': 'Модуль счёта импульсов',
        'Оконечный / шина': 'Оконечный модуль шины',
        'Шасси и шина': 'Модуль шасси',
        'Клеммные колодки': 'Клеммная колодка',
        'Расширение шины': 'Интерфейсный модуль расширения шины',
    }
    if ser_code == 'R400':
        prefix = 'Панельный контроллер'
        a['group'] = 'Панельный ПЛК'
        a['scr'] = '7"'
    else:
        prefix = prefix_map.get(grp, 'Модуль')

    # Каналы из артикула (R500 DI 32 013 -> 32)
    ch_m = re.match(r'^R\d{3}S?\s+([A-Z]{2})\s+(\d{2})\s+(\d{3})$', sku)
    kind_code = ch_m.group(1) if ch_m else ''
    ch = int(ch_m.group(2)) if ch_m else 0

    tags = []
    if kind_code == 'DI':
        a.update(io_type='DI', ch=ch, di=ch)
        tags.append(f'{ch} DI')
        if has_spec(specs, ('namur',)):
            a['group'] = 'DI (NAMUR)'
            tags.append('NAMUR')
    elif kind_code == 'DO':
        is_relay = has_spec(specs, ('переключений реле', 'релейн'))
        out_t = 'Реле' if is_relay else 'Транзистор'
        a.update(io_type='DO', ch=ch, do=ch, out_t=out_t)
        tags.append(f'{ch} DO, {out_t.lower()}')
    elif kind_code == 'DS':
        a.update(io_type='DI/DO', ch=ch)
        di_m = re.search(r'(\d+)\s*(?:канал[а-я]*\s*)?(?:дискретн[а-я]*\s*)?ввод|(\d+)\s*di\b', text_all)
        do_m = re.search(r'(\d+)\s*(?:канал[а-я]*\s*)?(?:дискретн[а-я]*\s*)?вывод|(\d+)\s*do\b', text_all)
        if di_m and do_m:
            a['di'] = int(di_m.group(1) or di_m.group(2))
            a['do'] = int(do_m.group(1) or do_m.group(2))
            tags.append(f'{a["di"]} DI / {a["do"]} DO')
        else:
            tags.append(f'{ch} DI/DO')
    elif kind_code == 'AI':
        is_temp = has_spec(specs, ('термопреобразовател', 'термопар', 'термосопротивл'))
        is_hart = has_spec(specs, ('hart',))
        a.update(io_type='AI (ТС/ТП)' if is_temp else 'AI', ch=ch, ai=ch)
        if is_temp:
            a['group'] = 'AI (ТС/ТП)'
        elif is_hart:
            a['group'] = 'AI (HART)'
        tags.append(f'{ch} AI' + (' (ТС/ТП)' if is_temp else (' + HART' if is_hart else '')))
    elif kind_code == 'AO':
        is_hart = has_spec(specs, ('hart',))
        a.update(io_type='AO', ch=ch, ao=ch)
        if is_hart:
            a['group'] = 'AO (HART)'
        tags.append(f'{ch} AO' + (' + HART' if is_hart else ''))
    elif kind_code == 'AS':
        a.update(io_type='AI/AO', ch=ch)
        tags.append(f'{ch} AI/AO')
    elif kind_code == 'DA':
        a.update(io_type='FDI', ch=ch, di=ch)
        tags.append(f'{ch} FDI / счёт')
    elif kind_code == 'CU':
        a['env'] = 'Astra.IDE / Epsilon LD'
        a['bus'] = 'Ethernet / RS-485'
        if 'резерв' in text_all:
            tags.append('резервирование')
        if ser_code == 'R500S':
            tags.append('ПАЗ SIL3')
    elif kind_code == 'PP':
        if '220' in text_all or '230' in text_all:
            a['pwr'] = '~230 В'
            tags.append('~220 В AC/DC')
        else:
            a['pwr'] = '=24 В'
            tags.append('=24 В DC')
    elif kind_code == 'PO':
        a['pwr'] = '=24 В'
        tags.append('=24 В DC')

    if ser_code == 'R500S' and 'ПАЗ SIL3' not in tags:
        tags.append('ПАЗ SIL3')

    # Габариты (ШхВхГ)
    for k, v in specs.items():
        if 'размеры' in k and re.search(r'\d+\s*[xх×]\s*\d+\s*[xх×]\s*\d+', v):
            tags.append(f'{v} мм')
            break

    if ser_code == 'R500S':
        # Не смешиваем с обычной серией R500
        a['series'] = 'Regul R500S'
    desc = f'{prefix} Regul {sku}' + (f' ({", ".join(tags)})' if tags else '')
    return {'s': sku, 'c': cat, 'n': desc, 'u': url, 'a': a}


ARCHIVED_R200 = [
    ('R200 CU 00 011', 'r_plc', 'Модуль центрального процессора Regul R200 CU 00 011 (архивная серия)', {'series': 'Regul R200', 'group': 'ЦПУ', 'env': 'Astra.IDE / Epsilon LD', 'bus': 'Ethernet / RS-485'}),
    ('R200 PP 00 011', 'r_plc', 'Модуль питания Regul R200 PP 00 011 (=24 В DC, архивная серия)', {'series': 'Regul R200', 'group': 'Модуль питания', 'pwr': '=24 В'}),
    ('R200 DI 08 011', 'r_io', 'Модуль дискретного ввода Regul R200 DI 08 011 (8 DI, =24 В)', {'series': 'Regul R200', 'group': 'DI', 'io_type': 'DI', 'ch': 8, 'di': 8}),
    ('R200 DI 16 011', 'r_io', 'Модуль дискретного ввода Regul R200 DI 16 011 (16 DI, =24 В)', {'series': 'Regul R200', 'group': 'DI', 'io_type': 'DI', 'ch': 16, 'di': 16}),
    ('R200 DO 08 011', 'r_io', 'Модуль дискретного вывода Regul R200 DO 08 011 (8 DO, транзистор)', {'series': 'Regul R200', 'group': 'DO', 'io_type': 'DO', 'ch': 8, 'do': 8, 'out_t': 'Транзистор'}),
    ('R200 DO 08 021', 'r_io', 'Модуль дискретного вывода Regul R200 DO 08 021 (8 DO, реле)', {'series': 'Regul R200', 'group': 'DO', 'io_type': 'DO', 'ch': 8, 'do': 8, 'out_t': 'Реле'}),
    ('R200 DO 16 011', 'r_io', 'Модуль дискретного вывода Regul R200 DO 16 011 (16 DO, транзистор)', {'series': 'Regul R200', 'group': 'DO', 'io_type': 'DO', 'ch': 16, 'do': 16, 'out_t': 'Транзистор'}),
    ('R200 AI 08 011', 'r_io', 'Модуль аналогового ввода Regul R200 AI 08 011 (8 AI, 4–20 мА / 0–10 В)', {'series': 'Regul R200', 'group': 'AI', 'io_type': 'AI', 'ch': 8, 'ai': 8}),
    ('R200 AI 04 031', 'r_io', 'Модуль аналогового ввода Regul R200 AI 04 031 (4 AI, ТС / ТП)', {'series': 'Regul R200', 'group': 'AI (ТС/ТП)', 'io_type': 'AI (ТС/ТП)', 'ch': 4, 'ai': 4}),
    ('R200 AO 04 011', 'r_io', 'Модуль аналогового вывода Regul R200 AO 04 011 (4 AO, 4–20 мА / 0–10 В)', {'series': 'Regul R200', 'group': 'AO', 'io_type': 'AO', 'ch': 4, 'ao': 4}),
    ('R200 AO 02 011', 'r_io', 'Модуль аналогового вывода Regul R200 AO 02 011 (2 AO, 4–20 мА / 0–10 В)', {'series': 'Regul R200', 'group': 'AO', 'io_type': 'AO', 'ch': 2, 'ao': 2}),
    ('R200 DA 01 011', 'r_io', 'Модуль быстрого счёта Regul R200 DA 01 011 (1 FDI / частотный канал)', {'series': 'Regul R200', 'group': 'FDI / счётчики', 'io_type': 'FDI', 'ch': 1, 'di': 1}),
]


def main():
    sm = fetch(SITEMAP)
    urls = [u for u in re.findall(r'<loc>(.*?)</loc>', sm) if re.match(r'^r\d{3}', u.rstrip('/').split('/')[-1])]
    print(f'Reglab module URLs: {len(urls)}')
    modules = []
    seen = set()
    with concurrent.futures.ThreadPoolExecutor(max_workers=4) as ex:
        for res in ex.map(parse_module_page, urls):
            if res and res['s'] not in seen:
                seen.add(res['s'])
                modules.append(res)
    modules.sort(key=lambda x: (x['a'].get('series', ''), x['s']))

    for s, c, n, a in ARCHIVED_R200:
        if s not in seen:
            modules.append({
                's': s, 'c': c, 'n': n, 'u': URL_R200,
                'st': 'Снят с производства',
                'f': [['warn', 'Выпуск серии Regul R200 завершён производителем; для новых проектов рекомендуется R500 / R400 / R050.']],
                'a': a,
            })

    with open(OUT, 'w', encoding='utf-8') as f:
        json.dump({'date': '25.12.2026', 'source': 'https://reglab.ru', 'modules': modules}, f, ensure_ascii=False, indent=2)
    by_ser = {}
    for m in modules:
        sr = m['a'].get('series', '?')
        by_ser[sr] = by_ser.get(sr, 0) + 1
    print(f'Saved {len(modules)} Regul modules -> {OUT}')
    print('  By series:', by_ser)


if __name__ == '__main__':
    main()
