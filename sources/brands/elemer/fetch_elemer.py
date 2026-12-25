# -*- coding: utf-8 -*-
"""Загрузка официального каталога КИПиА НПП «ЭЛЕМЕР» (elemer.ru).

Результат: sources/brands/elemer/elemer_catalog.json.gz
"""
import concurrent.futures
import gzip
import html as hmod
import json
import os
import re
import ssl
import urllib.parse
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, 'elemer_catalog.json.gz')
SITEMAP = 'https://www.elemer.ru/sitemap.xml'

CTX = ssl.create_default_context()
CTX.check_hostname = False
CTX.verify_mode = ssl.CERT_NONE
HDR = {'User-Agent': 'Mozilla/5.0 (compatible; configurator-bot/1.0)'}

CAT_MAP = {
    'armatura_pressure': 'Арматура и клапанные блоки',
    'pressure': 'Датчики давления (АИР)',
    'temperature': 'Термопреобразователи (ТСП/ТХА)',
    'level': 'Уровнемеры',
    'flow': 'Расходомеры',
    'secondary': 'Вторичные приборы (ИРТ/ТМ)',
    'barriers': 'Барьеры искрозащиты',
    'metrology': 'Метрология и калибраторы',
    'power': 'Блоки питания',
    'regulators': 'Регуляторы и измерители',
    'registrators': 'Регистраторы',
    'switches': 'Сигнализаторы и реле',
    'accessories': 'Аксессуары КИПиА',
}


def get(url, timeout=15):
    req = urllib.request.Request(url, headers=HDR)
    with urllib.request.urlopen(req, timeout=timeout, context=CTX) as r:
        return r.read().decode('utf-8', 'ignore')


def strip_tags(s):
    return re.sub(r'\s+', ' ', hmod.unescape(re.sub(r'<[^>]+>', ' ', s))).strip()


def parse_page(url):
    try:
        page = get(url)
    except Exception:
        return None
    m_h1 = re.search(r'<h1[^>]*>(.*?)</h1>', page, re.S)
    if not m_h1:
        return None
    title = strip_tags(m_h1.group(1))
    if not title or len(title) < 4:
        return None
    # Model code like АИР-10, ЭЛЕМЕР-БК-А, ИРТ-5920, ТСП-1096
    m_sku = re.search(r'\b((?:ЭЛЕМЕР|АИР|ИРТ|ТМ|ТСП|ТСМ|ТХА|ТХК|ПКД|ПИМ|БК|БП|БИ|РИС|УР)[-\s]?[А-ЯЁA-Z0-9.\-/]{1,18})\b', title, re.I)
    if m_sku:
        sku = re.sub(r'\s+', '-', m_sku.group(1).strip(' -.,/'))
    else:
        slug = urllib.parse.urlparse(url).path.rstrip('/').rsplit('/', 1)[-1].replace('.php', '')
        sku = slug.upper()[:28]
    parts = urllib.parse.urlparse(url).path.strip('/').split('/')
    cat_slug = parts[1] if len(parts) >= 3 else ''
    group = CAT_MAP.get(cat_slug, 'Приборы КИПиА')
    series = re.split(r'[\s\-_/]+', sku)[0][:16]
    return {
        'c': 'el_kip',
        's': sku,
        'n': title if 'элемер' in title.lower() else f'{title} ЭЛЕМЕР',
        'a': {'series': series, 'group': group},
        'u': url,
    }


def main():
    sm = get(SITEMAP)
    locs = re.findall(r'<loc>(.*?)</loc>', sm)
    urls = sorted(set(u.strip() for u in locs if '/production/' in u and u.rstrip('/').count('/') >= 5))
    print(f'Товарных URL ЭЛЕМЕР: {len(urls)}')
    rows = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=6) as ex:
        for r in ex.map(parse_page, urls):
            if r:
                rows.append(r)
    items = []
    seen = set()
    for r in rows:
        if r['s'] in seen:
            continue
        seen.add(r['s'])
        items.append(r)
    with gzip.open(OUT, 'wt', encoding='utf-8', compresslevel=9) as f:
        json.dump({'source': SITEMAP, 'items': items}, f, ensure_ascii=False, separators=(',', ':'))
    print(f'Сохранено {OUT}: {len(items)} поз.')


if __name__ == '__main__':
    main()
