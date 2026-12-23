"""Provento (provento-electro.ru): шкафы, корпуса и аксессуары.

Источник: sources/brands/provento_el/cards.jsonl (выгрузка crawl_provento.py).
Одна позиция = одно сочетание высоты, ширины и глубины карточки.
Цены на сайте указаны для семейства («от»), по размерам цены нет:
такие позиции помечаются «Цена по запросу», а цена семейства пишется в примечание.
"""
import json
import os
import re

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'provento_el', 'cards.jsonl')
URL_BASE = 'https://www.provento-electro.ru'

CATS_EXTRA = [
    ('p_cab', 'Шкафы и корпуса Провенто'),
    ('p_acc', 'Аксессуары и прочее Провенто'),
]

PARAMS_EXTRA = {
    'p_cab': ['h', 'w', 'd', 'ip', 'ik', 'color'],
    'p_acc': ['group'],
}


def _nums(vals):
    """Размеры на сайте в сантиметрах; в конфигураторе храним миллиметры (целые)."""
    out = []
    for v in vals:
        v = v.replace(',', '.')
        if re.fullmatch(r'\d+(\.\d+)?', v):
            out.append(str(round(float(v) * 10)))
    return out


def _cat(card):
    slug = card['slug']
    if 'shkaf' in slug or slug.startswith('korpus') or 'korpus' in slug:
        return 'p_cab'
    return 'p_acc'


def items(add):
    """add(b, c, s, n, a, **kw) — функция из build.py."""
    if not os.path.exists(_PATH):
        return 0
    n = 0
    seen = set()
    for line in open(_PATH, encoding='utf-8'):
        card = json.loads(line)
        cat = _cat(card)
        opts = card.get('options') or {}
        name = card['name'] or card['slug']
        if cat == 'p_cab':
            hs = _nums(opts.get('Высота, см', []))
            ws = _nums(opts.get('Ширина, см', []))
            ds = _nums(opts.get('Глубина, см', []))
            ip = (opts.get('IP') or [None])[0]
            ik = (opts.get('IK') or [None])[0]
            colors = [c for c in opts.get('Цвет', []) if c.upper().startswith('RAL')]
            note = f'Цена семейства на сайте: {card["price"]:,} ₽ (для базового исполнения); по этому размеру цену уточняйте.'.replace(',', ' ') if card.get('price') else 'Цену уточняйте у производителя.'
            combos = [(h, w, d) for h in (hs or ['']) for w in (ws or ['']) for d in (ds or [''])]
            for h, w, d in combos:
                s = f'{card["slug"]}-{h or 0}x{w or 0}x{d or 0}'[:120]
                if s in seen:
                    continue
                seen.add(s)
                a = {'h': h or None, 'w': w or None, 'd': d or None, 'ip': f'IP{ip}' if ip else None,
                     'ik': f'IK{ik}' if ik else None, 'color': ', '.join(colors) or None}
                a = {k: v for k, v in a.items() if v is not None}
                suffix = f' {h}×{w}×{d} мм' if (h and w and d) else ''
                add('p', 'p_cab', s, f'{name}{suffix}', a, u=card['url'], p=None, st='Цена по запросу',
                    f=[['info', note]])
                n += 1
        else:
            s = card['slug'][:120]
            if s in seen:
                continue
            seen.add(s)
            a = {'group': 'Аксессуар / прочее'}
            add('p', 'p_acc', s, name, a, u=card['url'], p=card.get('price'),
                st='Цена по запросу' if card.get('price') is None else None)
            n += 1
    return n
