# -*- coding: utf-8 -*-
"""Загрузка официального каталога Новатек-Электро (novatek-electro.ru).

Результат: sources/brands/novatek/novatek_catalog.json.gz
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
OUT = os.path.join(HERE, 'novatek_catalog.json.gz')
SITEMAP = 'https://novatek-electro.ru/sitemap-iblock-2.xml'

CTX = ssl.create_default_context()
CTX.check_hostname = False
CTX.verify_mode = ssl.CERT_NONE
HDR = {'User-Agent': 'Mozilla/5.0 (compatible; configurator-bot/1.0)'}

CAT_MAP = {
    'novinki': 'Новинки',
    'datchiki-temperatury': 'Датчики температуры',
    'kontrollery-nasosnykh-stantsiy-rele-urovnya-rele-davleniya': 'Насосные станции, уровень и давление',
    'mnogofunktsionalnye-rele-vremeni': 'Реле времени (РЭВ)',
    'monitoring-i-avtomatizatsiya': 'Мониторинг и автоматизация',
    'odnofaznye-rele-napryazheniya': 'Однофазные реле напряжения',
    'trekhfaznye-rele-napryazheniya': 'Трёхфазные реле напряжения',
    'ogranichiteli-perenapryazheniya': 'Ограничители перенапряжения',
    'pereklyuchateli-faz': 'Переключатели фаз (ПЭФ)',
    'preobrazovateli-interfeysov': 'Преобразователи интерфейсов',
    'pribor-predvaritelnogo-kontrolya-soprotivleniya-izolyatsii': 'Контроль сопротивления изоляции',
    'pribory-indikatsii-i-kontrolya': 'Приборы индикации и контроля',
    'programmiruemye-taymery-s-fotorele-i-kontrolem-napryazheniya': 'Таймеры и фотореле',
    'registratory-elektricheskikh-protsessov': 'Регистраторы процессов',
    'temperaturnye-kontrollery': 'Температурные контроллеры',
    'tokovye-rele-i-ogranichiteli-moshchnosti': 'Реле тока и ограничители мощности',
    'transformatory-toka': 'Трансформаторы тока',
    'ustroystva-s-wi-fi-upravleniem': 'Устройства с Wi-Fi',
    'ustroystva-zashchity-asinkhronnykh-elektrodvigateley': 'Защита электродвигателей (УБЗ)',
    'sborka-elektroshchitov': 'Щиты АВР (ЩАП)',
}


def get(url, timeout=15):
    req = urllib.request.Request(url, headers=HDR)
    with urllib.request.urlopen(req, timeout=timeout, context=CTX) as r:
        return r.read().decode('utf-8', 'ignore')


def strip_tags(s):
    return re.sub(r'\s+', ' ', hmod.unescape(re.sub(r'<[^>]+>', ' ', s))).strip()


def extract_price(page):
    # Prefer structured price markup first to avoid matching delivery costs
    for pat in [
        r'itemprop="price"[^>]*content="([\d.,\s]+)"',
        r'"price"\s*:\s*"?(\d{3,6}(?:[.,]\d{1,2})?)"?',
        r'class="[^"]*price[^"]*value[^"]*"[^>]*>\s*([\d\s]{3,9}(?:[.,]\d{1,2})?)\s*(?:₽|руб|р\.)',
        r'class="[^"]*product-price[^"]*"[^>]*>\s*([\d\s]{3,9}(?:[.,]\d{1,2})?)',
    ]:
        m = re.search(pat, page, re.I)
        if m:
            raw = re.sub(r'\s+', '', m.group(1)).replace(',', '.')
            try:
                v = float(raw)
                if 300 <= v <= 500000:
                    return round(v, 2) if not v.is_integer() else int(v)
            except ValueError:
                pass
    return None


def parse_product(url):
    try:
        page = get(url)
    except Exception:
        return None
    m_h1 = re.search(r'<h1[^>]*>(.*?)</h1>', page, re.S)
    if not m_h1:
        return None
    title = strip_tags(m_h1.group(1))
    if not title or len(title) < 3:
        return None
    # Extract model SKU like РН-263t, РНПП-311М, УБЗ-302, ОМ-310, ПЭФ-301, ЩАП 16А, EM-129
    m_sku = re.search(r'\b([А-ЯЁA-Z]{2,5}[\-\s]?\d{2,3}[А-ЯЁа-яёA-Za-z0-9\-]*)\b', title)
    if m_sku:
        sku = re.sub(r'\s+', '-', m_sku.group(1).strip(' -.,'))
    else:
        slug = urllib.parse.urlparse(url).path.strip('/').rsplit('/', 1)[-1]
        sku = slug.upper()[:28]

    parts = urllib.parse.urlparse(url).path.strip('/').split('/')
    cat_slug = parts[1] if len(parts) >= 3 else ''
    group = CAT_MAP.get(cat_slug, cat_slug.replace('-', ' ').capitalize() if cat_slug else 'Реле автоматики')
    series = re.split(r'[\s\-_/]+', sku)[0][:16]
    attrs = {'series': series, 'group': group}
    mc = re.search(r'(\d+(?:[.,]\d+)?)\s*[AА](?:[^\wА-Яа-яЁё]|$)', title)
    if mc:
        try:
            cv = float(mc.group(1).replace(',', '.'))
            if 0.5 <= cv <= 1000:
                attrs['cur'] = int(cv) if cv.is_integer() else cv
        except ValueError:
            pass
    mv = re.search(r'((?:AC/DC|AC|DC)?\s*\d{2,3}(?:/\d{2,3})?\s*[ВV])', title, re.I)
    if mv:
        attrs['pwr'] = re.sub(r'\s+', '', mv.group(1).upper()).replace('V', 'В')
    price = extract_price(page)
    rec = {
        'c': 'nv_rel',
        's': sku,
        'n': title if 'новатек' in title.lower() else f'{title} Новатек-Электро',
        'a': attrs,
        'u': url,
    }
    if price is not None:
        rec['p'] = price
    return rec


def main():
    sm = get(SITEMAP)
    locs = re.findall(r'<loc>(.*?)</loc>', sm)
    prod_urls = [u for u in locs if len(urllib.parse.urlparse(u).path.strip('/').split('/')) >= 3 and '/catalog/' in u]
    print(f'Товарных URL Новатек-Электро: {len(prod_urls)}')
    rows = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=6) as ex:
        for r in ex.map(parse_product, prod_urls):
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
    priced = sum(1 for x in items if x.get('p') is not None)
    print(f'Сохранено {OUT}: {len(items)} поз., с ценой: {priced}')


if __name__ == '__main__':
    main()
