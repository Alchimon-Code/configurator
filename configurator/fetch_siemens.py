# -*- coding: utf-8 -*-
"""Загрузчик каталога Siemens (siemens-pro.ru, параллельный импорт в РФ с ценами)."""
import gzip
import html
import json
import os
import re
import time
import urllib.request
from concurrent.futures import ThreadPoolExecutor, as_completed

OUT_DIR = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'siemens')
OUT_FILE = os.path.join(OUT_DIR, 'siemens_catalog.json.gz')
HDR = {
    'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/125.0 Safari/537.36',
    'Accept-Language': 'ru-RU,ru;q=0.9',
}

MUST_HAVE_S1200 = [
    '6ES7211-1AE40-0XB0', '6ES7212-1AE40-0XB0', '6ES7212-1BE40-0XB0', '6ES7212-1HE40-0XB0',
    '6ES7214-1AG40-0XB0', '6ES7214-1BG40-0XB0', '6ES7214-1HG40-0XB0',
    '6ES7215-1AG40-0XB0', '6ES7215-1BG40-0XB0', '6ES7215-1HG40-0XB0',
    '6ES7217-1AG40-0XB0',
    '6ES7221-1BF32-0XB0', '6ES7221-1BH32-0XB0', '6ES7221-1BH50-0XB0',
    '6ES7222-1BF32-0XB0', '6ES7222-1BH32-0XB0', '6ES7222-1HF32-0XB0', '6ES7222-1HH32-0XB0',
    '6ES7223-1BH32-0XB0', '6ES7223-1BL32-0XB0', '6ES7223-1PL32-0XB0', '6ES7223-1PH32-0XB0',
    '6ES7231-4HD32-0XB0', '6ES7231-4HF32-0XB0', '6ES7231-5PD32-0XB0', '6ES7231-5QD32-0XB0',
    '6ES7232-4HB32-0XB0', '6ES7232-4HD32-0XB0', '6ES7234-4HE32-0XB0',
    '6ES7241-1CH32-0XB0', '6ES7241-1AH32-0XB0',
]
MUST_HAVE_OTHER = [
    'https://www.siemens-pro.ru/s7-1500/6ES7511-1AK02-0AB0.html',
    'https://www.siemens-pro.ru/s7-1500/6ES7513-1AL02-0AB0.html',
    'https://www.siemens-pro.ru/s7-1500/6ES7515-2AM02-0AB0.html',
    'https://www.siemens-pro.ru/s7-1500/6ES7521-1BH00-0AB0.html',
    'https://www.siemens-pro.ru/s7-1500/6ES7521-1BL00-0AB0.html',
    'https://www.siemens-pro.ru/s7-1500/6ES7522-1BH01-0AB0.html',
    'https://www.siemens-pro.ru/s7-1500/6ES7522-1BL01-0AB0.html',
    'https://www.siemens-pro.ru/s7-1500/6ES7522-5HF00-0AB0.html',
    'https://www.siemens-pro.ru/s7-1500/6ES7531-7KF00-0AB0.html',
    'https://www.siemens-pro.ru/s7-1500/6ES7532-5HD00-0AB0.html',
    'https://www.siemens-pro.ru/logo8/6ED1052-1MD08-0BA1.html',
    'https://www.siemens-pro.ru/logo8/6ED1052-1CC08-0BA1.html',
    'https://www.siemens-pro.ru/logo8/6ED1052-1FB08-0BA1.html',
    'https://www.siemens-pro.ru/logo8/6ED1055-1MB00-0BA2.html',
    'https://www.siemens-pro.ru/logo8/6ED1055-1NB10-0BA2.html',
    'https://www.siemens-pro.ru/logo8/6ED1055-1MA00-0BA2.html',
    'https://www.siemens-pro.ru/logo8/6ED1055-1MM00-0BA2.html',
    'https://www.siemens-pro.ru/sitop/6EP1331-2BA20.html',
    'https://www.siemens-pro.ru/sitop/6EP1332-2BA20.html',
    'https://www.siemens-pro.ru/sitop/6EP1333-2BA20.html',
    'https://www.siemens-pro.ru/sitop/6EP1334-2BA20.html',
    'https://www.siemens-pro.ru/sitop/6EP1336-2BA10.html',
]

KEEP_UPPER = {
    'SIMATIC', 'CPU', 'DI', 'DO', 'DQ', 'AI', 'AO', 'AQ', 'PROFINET', 'PROFIBUS', 'IRT',
    'RS-485', 'RS485', 'RS-232', 'SITOP', 'SINAMICS', 'SIRIUS', 'LOGO!', 'HMI', 'KTP', 'TP',
    'AC', 'DC', 'IP20', 'IP65', 'IP67', 'LED', 'USB', 'RJ45', 'RTD', 'TC', 'PN', 'DP',
    'IO', 'I/O', 'ET', 'SP', 'SM', 'CM', 'PM', 'EM', 'DM', 'AM', 'PS', 'PSU', 'DIN', 'LCD',
    'RAM', 'МБ', 'КБ', 'ГЦ', 'В', 'А', 'КВТ', 'ВТ', 'ЭМС', 'ШИМ', '200SP', 'PM240-2', 'V20', 'G120',
}


def get(url, timeout=10):
    req = urllib.request.Request(url, headers=HDR)
    with urllib.request.urlopen(req, timeout=timeout) as r:
        data = r.read()
        if r.info().get('Content-Encoding') == 'gzip':
            data = gzip.decompress(data)
        return data.decode('utf-8', 'replace')


def clean_txt(s):
    s = html.unescape(re.sub(r'<[^>]+>', ' ', s or ''))
    return re.sub(r'\s+', ' ', s).strip()


def smart_case(s):
    """Normalize ALL-CAPS Siemens descriptions while preserving technical acronyms."""
    if not s:
        return s
    letters = [c for c in s if c.isalpha()]
    if not letters or sum(1 for c in letters if c.isupper()) / len(letters) < 0.7:
        return s
    out = []
    for tok in s.split(' '):
        bare = tok.strip('.,;:()/')
        if bare.upper() in KEEP_UPPER or re.match(r'^(?:\d+X|\d+AC|3AC|1AC|S7-\d+|R\d+|K\d+|PM\d+|CU\d+|V\d+|DC/DC|AC/DC|6ES|6EP|6ED|6SL|6AV|3RT|3RV)', bare.upper()):
            out.append(tok.upper())
        else:
            out.append(tok.lower())
    res = ' '.join(out)
    return res[:1].upper() + res[1:] if res else res


def parse_io_attr(name, attr):
    m = re.search(r'(\d+)\s*DI\b', name, re.I)
    if m:
        attr['di'] = int(m.group(1))
    m = re.search(r'(\d+)\s*(?:DO|DQ)\b', name, re.I)
    if m:
        attr['do'] = int(m.group(1))
    m = re.search(r'(\d+)\s*AI\b', name, re.I)
    if m:
        attr['ai'] = int(m.group(1))
    m = re.search(r'(\d+)\s*(?:AO|AQ)\b', name, re.I)
    if m:
        attr['ao'] = int(m.group(1))


def parse_page(url):
    sku = url.rstrip('/').split('/')[-1].replace('.html', '').upper()
    folder = url.split('/')[3].lower()
    for attempt in range(2):
        try:
            page = get(url, timeout=9)
            break
        except urllib.error.HTTPError as e:
            if e.code == 404:
                return None
            if attempt == 1:
                return None
            time.sleep(0.3)
        except Exception:
            if attempt == 1:
                return None
            time.sleep(0.3)
    time.sleep(0.06)

    md = re.search(r'<meta[^>]+name=["\']description["\'][^>]+content=["\']([^"\']*)', page, re.I)
    if not md:
        md = re.search(r'<meta[^>]+content=["\']([^"\']*)["\'][^>]+name=["\']description["\']', page, re.I)
    ti = re.search(r'<title[^>]*>(.*?)</title>', page, re.S | re.I)
    title = clean_txt(ti.group(1)) if ti else ''
    desc = smart_case(clean_txt(md.group(1)) if md else '')
    if len(desc) > 155:
        desc = desc[:152].rsplit(' ', 1)[0]

    # Price from title: "по цене 51219 руб."
    pm = re.search(r'по\s+цене\s+([\d\s]+)\s*руб', title, re.I)
    price = None
    if pm:
        pv = int(re.sub(r'\s+', '', pm.group(1)))
        if 100 <= pv <= 50_000_000:
            price = pv

    # Category, series, group
    if folder == 's7-1200':
        cat, series = 'si_plc', 'SIMATIC S7-1200'
        grp = 'CPU S7-1200' if re.match(r'^6ES721', sku) else ('Модуль SM/SB DI/DO' if re.match(r'^6ES722', sku) else ('Модуль AI/AO' if re.match(r'^6ES723', sku) else 'Коммуникация CM'))
    elif folder == 's7-1500':
        cat, series = 'si_plc', 'SIMATIC S7-1500'
        grp = 'CPU S7-1500' if re.match(r'^6ES751', sku) else ('Модуль DI' if re.match(r'^6ES7521', sku) else ('Модуль DQ' if re.match(r'^6ES7522', sku) else ('Модуль AI' if re.match(r'^6ES7531', sku) else 'Модуль AQ')))
    elif folder == 'et200sp':
        cat, series = 'si_plc', 'SIMATIC ET 200SP'
        grp = 'Интерфейсный модуль IM' if sku.startswith('6ES7155') else 'Модуль I/O ET 200SP'
    elif folder == 'logo8':
        cat, series = 'si_plc', 'LOGO! 8'
        grp = 'Логический модуль LOGO!' if sku.startswith('6ED1052') else 'Модуль расширения LOGO!'
    elif folder == 'hmi':
        cat, series = 'si_plc', 'SIMATIC HMI'
        grp = 'Панель KTP Basic' if sku.startswith('6AV2123') else 'Панель TP Comfort'
    elif folder == 'sitop':
        cat, series, grp = 'si_drv', 'SITOP', 'БП 24 В на DIN-рейку'
    elif folder == 'sinamics_v20':
        cat, series, grp = 'si_drv', 'SINAMICS V20', 'Преобразователь частоты'
    elif folder == 'sinamics_g120':
        cat, series, grp = 'si_drv', 'SINAMICS G120', 'Силовой модуль / ПЧ'
    elif folder == '3rt20':
        cat, series, grp = 'si_drv', 'SIRIUS 3RT20', 'Контактор'
    else:
        cat, series, grp = 'si_drv', 'SIRIUS 3RV20', 'Автомат защиты двигателя'

    name = desc if desc and len(desc) >= 12 else f'{series} {sku}'
    if folder in ('sinamics_v20', 'sinamics_g120') and not re.search(r'преобразователь частоты', name, re.I):
        name = f'Преобразователь частоты {series} {name}'
    if folder == 'sitop' and '24' not in name:
        name = f'SITOP блок питания 24 В — {name}'

    attr = {'series': series, 'group': grp}
    if cat == 'si_plc':
        parse_io_attr(name, attr)
        if re.search(r'24\s*в|dc/dc', name, re.I):
            attr['pwr'] = '=24 В'
        elif re.search(r'230\s*в|120/230|ac/dc', name, re.I):
            attr['pwr'] = '~230 В'
    if folder in ('sinamics_v20', 'sinamics_g120'):
        km = re.search(r'(\d+(?:[.,]\d+)?)\s*кВт', name, re.I)
        if km:
            kw = float(km.group(1).replace(',', '.'))
            if 0.05 <= kw <= 1000:
                attr['kw'] = kw
        if re.search(r'3AC|380|400|480|3-?ф', name, re.I):
            attr['phs'] = '3Ф 380В'
        elif re.search(r'1AC|200|220|230|240|1-?ф', name, re.I):
            attr['phs'] = '1Ф 220В'
    if folder == 'sitop':
        am = re.search(r'/\s*(\d+(?:[.,]\d+)?)\s*[AА]\b', name)
        if am:
            attr['cur'] = float(am.group(1).replace(',', '.'))
        attr['pwr'] = '=24 В'
        if 'din' not in name.lower():
            name += ' (DIN-рейка)'

    return {
        'c': cat,
        's': sku,
        'n': name[:175],
        'u': url,
        'p': price,
        'a': attr,
    }


def main():
    os.makedirs(OUT_DIR, exist_ok=True)
    xml = get('https://www.siemens-pro.ru/sitemap.xml', timeout=15)
    locs = re.findall(r'<loc>([^<]+)</loc>', xml)

    def pick(folder, prefixes, limit):
        out = [u for u in locs if f'/{folder}/' in u.lower() and any(p.lower() in u.lower() for p in prefixes)]
        return out[:limit]

    urls = []
    urls += [f'https://www.siemens-pro.ru/s7-1200/{s}.html' for s in MUST_HAVE_S1200]
    urls += MUST_HAVE_OTHER
    urls += pick('s7-1200', ['6ES721', '6ES722', '6ES723', '6ES7241'], 120)
    urls += pick('s7-1500', ['6ES7511', '6ES7513', '6ES7515', '6ES7521', '6ES7522', '6ES7531', '6ES7532'], 100)
    urls += pick('et200sp', ['6ES7155', '6ES7131', '6ES7132', '6ES7134', '6ES7135'], 75)
    urls += pick('logo8', ['6ED1052', '6ED1055'], 55)
    urls += pick('hmi', ['6AV2123', '6AV2124'], 55)
    urls += pick('sitop', ['6EP1331', '6EP1332', '6EP1333', '6EP1334', '6EP1336'], 40)
    urls += pick('sinamics_v20', ['6SL3210-5B'], 60)
    urls += pick('sinamics_g120', ['6SL3210-1P'], 60)
    urls += pick('3rt20', ['3RT202', '3RT203'], 35)
    urls += pick('3rv20', ['3RV202', '3RV203'], 35)

    # Deduplicate while preserving order
    seen = set()
    uniq = []
    for u in urls:
        k = u.lower()
        if k not in seen:
            seen.add(k)
            uniq.append(u)
    print(f'[siemens] selected {len(uniq)} URLs', flush=True)

    items = []
    with ThreadPoolExecutor(max_workers=5) as ex:
        futs = {ex.submit(parse_page, u): u for u in uniq}
        done = 0
        for f in as_completed(futs):
            done += 1
            rec = f.result()
            if rec:
                items.append(rec)
            if done % 100 == 0:
                print(f'  fetched {done}/{len(uniq)} -> {len(items)} ok', flush=True)

    dedup = {}
    for rec in items:
        dedup.setdefault(rec['s'], rec)
    final = sorted(dedup.values(), key=lambda r: (r['c'], r['s']))
    priced = sum(1 for r in final if r['p'] is not None)
    with gzip.open(OUT_FILE, 'wt', encoding='utf-8') as f:
        json.dump({'source': 'https://www.siemens-pro.ru', 'count': len(final), 'priced': priced, 'items': final}, f, ensure_ascii=False)
    print(f'[siemens] saved {len(final)} items ({priced} priced) -> {OUT_FILE}', flush=True)


if __name__ == '__main__':
    main()
