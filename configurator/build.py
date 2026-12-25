import os
"""Сборка самодостаточного конфигуратора: данные трёх брендов + template.html → konfigurator.html."""
import base64
import collections
import gzip
import hashlib
import json
import re
import secrets
import subprocess
import sys

APP_VERSION = '3.6.0'
APP_DATE = '25.12.2026'
GH_REPO = 'Alchimon-Code/configurator'
GH_BRANCH = 'main'
CHANGELOG = [
    {
        'v': '3.6.0', 'd': '25.12.2026', 't': 'Mean Well, Siemens (SIMATIC/SINAMICS), Schneider, Delta и поставщики РФ (42 бренда)',
        'items': [
            'Добавлены 4 новых бренда (итого 42): Mean Well (432 поз.: БП на DIN-рейку HDR/MDR/EDR/NDR/SDR/DRC/DR-UPS, LRS/RSP и LED HLG/ELG/XLG/LPV — mean-well.ru), Siemens (603 поз., 353 с ориентир. ценами РФ: SIMATIC S7-1200/1500, ET 200SP, LOGO! 8, HMI KTP/TP, SINAMICS V20/G120, SITOP, SIRIUS — siemens-pro.ru), Schneider Electric (316 поз., 316 с ориентир. ценами РФ: Acti 9, Easy9 — schneider-pro.ru) и Delta Electronics (387 поз.: ПЛК DVP/AS/AH, HMI DOP-100, 142 ПЧ VFD/MS300/ME300/C2000 и БП DIN — deltronics.ru).',
            'Подбор Siemens в «Сигналы ПЛК» (#view=signals, 8-я платформа): переключатель линейки S7-1200 / S7-1500 / LOGO! 8, автоматический подбор CPU + модулей SM DI/DO/AI/AO + БП SITOP/Mean Well =24 В с реальными артикулами MLFB и сравнением с ОВЕН, Regul и АБАК К2/К3. Добавлен фильтр «Импорт (Siemens)».',
            'Интеграция Siemens SINAMICS и Delta VFD в «Привод и ПЧ» (#view=drive), БП Mean Well в «ЭУИ и LED-питание» (#view=eui, 3-я карточка LED БП) и в «Пром. Ethernet и ТМ» (#view=net, выбор БП Mean Well / ОВЕН-EKF).',
            'Блок «Где купить в РФ» в карточках импортных брендов (Siemens, Schneider, Mean Well, Delta, Moxa, Kyland, Chint, Shenler, F&F): статус поставки (официальные дистрибьюторы / параллельный импорт), проверенные поставщики РФ и 1-клик поиск артикула на eFind.ru, ЭТМ iPRO, Чип и Дип и Промэлектроника. Добавлена вкладка «Поставщики РФ» в окне информации.',
        ],
    },
    {
        'v': '3.5.0', 'd': '25.12.2026', 't': 'ПС/ОС/СКУД (Рубеж, PERCo), пром. сети (Moxa, Kyland) и Энергосервис (38 брендов)',
        'items': [
            'Добавлены 5 новых официальных брендов (итого 38): Рубеж / RUBEZH (АСПС R3, ОС, СОУЭ Sonar, ИБП ИВЭПР, СКУД Strazh), PERCo (турникеты, электронные проходные, контроллеры СКУД, считыватели, замки), ИЦ «Энергосервис» (ЭНИП-2, ЭНМВ-1, ЭНМИ, ЭНКС-3, ЭНТМ), Moxa (коммутаторы EDS/PT/SFP, NPort, MGate, ioLogik — moxa.ru.com) и Kyland (SICOM, Opal, KIEN, KPS, IGSFP).',
            'Новый 11-й конфигуратор «АПС, ОС и СКУД» (#view=sec, Alt+B): подбор систем пожарной/охранной сигнализации и контроля доступа на базе НВП «Болид», Рубеж R3/Strazh и PERCo (С2000-КДЛ/R3-Рубеж-2ОП, датчики, ИПР, контроллеры дверей, считыватели, турникеты, расчёт ёмкости АКБ по СП 484, кабель FRLS Паритет).',
            'Новый 12-й конфигуратор «Пром. Ethernet и Телемеханика» (#view=net, Alt+N): два режима — подбор коммутаторов/шлюзов Moxa и Kyland (RJ45, SFP, PoE, управляемость, NPort/MGate/KPS, БП 24В) и подбор телемеханики Энергосервис (ЭНИП-2, ЭНМВ-1, ЭНМИ, ЭНКС/ЭНКМ по МЭК 104 / 61850 / Modbus + коммутатор Moxa/Kyland).',
            'Сайдбар перестроен в симметричную сетку 2×6 (12 конфигураторов), добавлены новые группы разделов «АПС, ОС и СКУД» и «Пром. сети и телемеханика».',
        ],
    },
    {
        'v': '3.4.0', 'd': '25.12.2026', 't': '3 новых бренда (Werkel, Arlight, РЭЛСИБ → 33), «ЭУИ и LED-питание» и UI',
        'items': [
            'Добавлены 3 новых официальных бренда (итого 33): Werkel (розетки, выключатели, умный дом, рамки 1–5 постов, модульная автоматика), Arlight (источники питания 12/24/48В, контроллеры DALI/DMX/0-10В, ЭУИ и LED-ленты — 2 150 поз. со 100% реальных цен с НДС!) и НПК «РЭЛСИБ» (216 датчиков, терморегуляторов и регистраторов EClerk, 199 с ценами).',
            'Новый 10-й инженерный конфигуратор «ЭУИ и LED-питание» (#view=eui, Alt+L): симметричная сетка 2×5 в сайдбаре, два режима — подбор розеток/выключателей/рамок (Werkel, Arlight, IEK, EKF, Systeme Electric) и расчёт БП 12/24В для LED-лент (мощность с запасом, ток, сечение кабеля ΔU≤5%, реальные БП Arlight/ОВЕН/IEK/EKF + диммер + лента).',
            'Улучшения интерфейса: кликабельные бренды в каталоге «О данных» (переход к позициям бренда в 1 клик), кнопка «Строка КП» в карточке товара, кнопка «Ссылка» для копирования глубокого URL (#hash) и автопрокрутка активного раздела в сайдбаре.',
            'Автообновление цен Werkel и Arlight добавлено в update_prices.py и GitHub Actions.',
        ],
    },
    {
        'v': '3.3.0', 'd': '25.12.2026', 't': 'Многопользовательские профили, гостевой режим и экономия ОЗУ',
        'items': [
            'Локальные профили и «Гостевой режим (чистая сессия)» (Alt+W, кнопка 👤 в сайдбаре и Ctrl+K): при открытии одного файла с сетевой шары или общего ПК/RDP инженеры не мешают друг другу. В гостевом режиме данные живут только до закрытия вкладки (sessionStorage).',
            'Синхронизация вкладок в реальном времени (storage event): правки спецификации, избранного и проектов автоматически отображаются в других открытых вкладках того же профиля.',
            'Полный перенос профиля в JSON (v2, совместим со старым v1): сохраняет спецификацию, проекты, избранное, недавние, коэффициент и режим отображения.',
            'Оптимизация ОЗУ и старта для многопользовательской работы: полные характеристики КЭАЗ/EKF (18,7 МБ) и индекс поиска по 304k позиций больше не греются в фоне при открытии каждой вкладки — всё грузится строго по требованию; indexOfItem переведён с 304k Map на свойство _i.',
            'Ускорен Pre-boot SHA-256 Gate: параллельная проверка data_sha и code_sha через Promise.all и нативный Uint8Array.fromBase64 при поддержке браузером.',
        ],
    },
    {
        'v': '3.2.0', 'd': '25.12.2026', 't': 'Жёсткая блокировка подмены, упаковка кода и защита NTFS',
        'items': [
            'Весь JS-код в собранном konfigurator.html упакован в gzip+base64 (#app-gz), а комментарии CSS удалены — в текстовом редакторе нет открытого исходного кода (файл стал компактнее).',
            'Pre-boot SHA-256 Gate (#app-boot): проверка data_sha, code_sha и seal_mac выполняется ДО запуска приложения. При любой несанкционированной правке запуск блокируется экраном #tamperGate со ссылкой на оригинал с GitHub и аварийным входом только по паролю автора.',
            'Реальные права NTFS Windows в protect_build.py: команды --lock-ntfs (владелец/админы: полный доступ, все остальные: только чтение RX) и --unlock-ntfs через icacls по универсальным SID.',
            'Добавлен GitHub Actions workflow .github/workflows/pages.yml для автопубликации на GitHub Pages (читать могут все, менять код — только владелец репозитория).',
        ],
    },
    {
        'v': '3.1.0', 'd': '25.12.2026', 't': 'Пароль автора (locked), «Учёт и защита (ЩУР/АВР)» и 30 брендов',
        'items': [
            'Конфигуратор запечатан с активным паролем автора (PBKDF2-HMAC-SHA256, 120 000 итераций, locked=true): пользоваться могут все без пароля, а изменение настроек обновлений и загрузка сторонних прайсов требуют пароля автора.',
            'Добавлен 9-й инженерный конфигуратор «Учёт и защита (ЩУР / АВР)» (#view=meter, Alt+9): автоподбор комплекта на базе Энергомера и Меркурий + вводной автомат + 3× трансформатора тока (при I ≥ 100 А) + реле напряжения/фаз Меандр или Новатек-Электро + переключатель фаз/АВР + корпус.',
            'Добавлены 2 новых российских бренда (итого 30): НВП «Болид» (1 026 поз., 1 021 с реальными ценами с НДС: контроллеры С2000/М3000, ИБП РИП-12/24, АПС, СКУД, ШПС) и НПП «ЭЛЕМЕР» (126 линеек КИПиА с прямыми ссылками elemer.ru).',
            'Автообновление цен НВП «Болид» добавлено в update_prices.py.',
        ],
    },
    {
        'v': '3.0.0', 'd': '25.12.2026', 't': 'Защита целостности SHA-256, Режим автора и 28 брендов',
        'items': [
            'Криптографическая защита целостности HTML (SHA-256 через Web Crypto API, работает на file://): любая несанкционированная правка кода или базы сразу подсвечивается предупреждающим баннером.',
            'Режим автора по паролю (PBKDF2-HMAC-SHA256, 120 000 итераций): пользователи работают свободно без пароля, а изменение настроек/обновлений/прайсов и пересборка защищены паролем автора.',
            'Добавлена утилита configurator/protect_build.py (--set-password, --clear-password, --lock для Read-Only + .sha256, --verify для проверки против version.json).',
            'Добавлены 3 новых российских бренда (итого 28): Новатек-Электро (реле напряжения РН, УБЗ, ОМ, ПЭФ, РЭВ, ЩАП), Энергомера (счётчики электроэнергии CE) и Меркурий / Инкотекс (счётчики Меркурий 150/200/230).',
            'Автообновление цен Новатек-Электро добавлено в update_prices.py; в version.json публикуются официальные хэши file_sha256, data_sha и code_sha.',
        ],
    },
    {
        'v': '2.9.0', 'd': '25.12.2026', 't': 'Горячие клавиши (RU/EN) и 3 новых бренда (25 брендов)',
        'items': [
            'Добавлены 3 новых официальных бренда (итого 25, +17 768 поз., +17 363 цены с НДС): Меандр (782 поз. с ценами с НДС: УЗМ, РКН, РКФ, АВР, УЗДП, реле), Промрукав (16 581 поз. с ценами с НДС: гофротрубы, лотки, кабель-каналы, коробки, ОКЛ) и Евроавтоматика F&F (405 поз. с прямыми ссылками fif.by).',
            'Интеграция гофротруб и кабельных вводов Промрукав в конфигуратор «Подбор кабеля» (#view=cable).',
            'Автоматическое обновление цен Меандр и Промрукав добавлено в update_prices.py и GitHub Actions.',
            'Полная система горячих клавиш, независимая от раскладки RU/EN (ev.code): Ctrl+K, /, ? / F1 (шпаргалка), Alt+1…8 (8 конфигураторов), Alt+0 (каталог), Alt+F (избранное), Alt+C (сравнение), Alt+T (тема), Alt+V (Список/Таблица), Alt+S (спецификация), Alt+E (копировать в Excel), Alt+X (скачать .xlsx), Alt+P (цены), Alt+U (обновления).',
            'Наглядная таблица горячих клавиш на вкладке «Справка» (? или F1) и подсказки шорткатов в кнопках шапки и сайдбара.',
        ],
    },
    {
        'v': '2.8.0', 'd': '25.12.2026', 't': 'Современный UI/UX, Ctrl+K, таблица, избранное и оптимизация',
        'items': [
            'Палитра быстрого перехода Ctrl+K / ⌘K (Command Palette): мгновенный поиск по 8 инструментам, 99 разделам, 22 брендам, избранному, недавним и всему каталогу с клавиатурной навигацией.',
            'Переключатель режима «Список / Таблица» в результатах каталога и поиска (сохраняется в localStorage) + прямые ссылки ↗ на сайт производителя прямо в строках.',
            'Избранное (★) и Недавно просмотренные (#view=favs): закладки до 100 позиций в localStorage, звезда в списке, таблице и карточке, быстрый вход из сайдбара и Ctrl+K.',
            'Эргономика Спецификации: кнопки −/+ рядом с количеством, встроенный поиск (#specQ при ≥5 поз.) без потери фокуса, прямые ссылки ↗ и микро-анимация бейджа при добавлении.',
            'Оптимизация производительности: однопроходный O(N) buildPossibleSet() вместо вложенного .some() в фильтрах, кэшированная однопроходная getBrandStats() для диалога «О данных/Цены» и content-visibility: auto.',
            'Современный визуальный стиль (светлая/тёмная темы): полупрозрачная шапка с blur, обновлённая палитра и скругления, тонкие скроллбары, SVG-иконки темы (Солнце/Луна), все 8 вкладок мастеров в 1 строку на 1440px, кнопка «↑ Наверх» и исправленный <title> (22 бренда).',
        ],
    },
    {
        'v': '2.7.0', 'd': '25.12.2026', 't': 'Кабели РФ, шины Cu/Al, калькуляторы и онлайн-цены',
        'items': [
            'Добавлены 3 новых бренда (итого 22): КВТ (наконечники ТМЛ/ТА/НШВИ, гильзы ГМЛ/ГА), Паритет (1 051 контрольный/КИП/RS-485/пожарный кабель) и Кабель ГОСТ РФ (16 марок ГОСТ 31996/31565/26411/31947/31946).',
            '6-й конфигуратор «Подбор кабеля» (#view=cable): расчёт по ПУЭ-7 (нагрев + ΔU% + поправки T°/группы), подбор марки РФ, наконечников КВТ/IEK, гофры/лотка и сальников с добавлением в спецификацию.',
            '7-й конфигуратор «Медная и алюминиевая шина» (#view=busbar): ПУЭ-7 табл. 1.3.31 (М1Т/АД31Т, AC/DC, ребро/плашмя, 1–3 полосы, окраска, Iк), сравнение Cu vs Al, масса/потери, подбор реальных шин IEK и изоляторов КЭАЗ/IEK.',
            '8-й конфигуратор «Инженерные калькуляторы» (#view=calcs): мощность↔ток↔cos φ, ΔU и потери, УКРМ (кВАр), тепловыделение/вентиляция шкафа НКУ, ориентировочный Iкз и Icu, заполнение трубы/лотка.',
            'Онлайн-обновление цен: prices_meta.json + prices_live.json.gz, GitHub Actions еженедельное обновление официальных прайсов и вкладка «Обновление цен» (плюс загрузка своего CSV/JSON).',
            'Улучшена навигация: компактная сетка 2×4 из 8 конфигураторов в сайдбаре, полоса вкладок с цветовыми точками и индикатор статуса сети/цен в шапке.',
        ],
    },
    {
        'v': '2.6.0', 'd': '25.12.2026', 't': 'Полный аудит, версионность и обновление с GitHub',
        'items': [
            '100% покрытие официальными ссылками по всем 19 брендам (в т.ч. ОВЕН → owen.ru/search и Провенто → provento-electro.ru/search).',
            'Вычищены аксессуары (контакты, приводы, расцепители, крышки, клеммы) из основных разделов mccb/mcb/acb/vn → swacc.',
            'Исправлены дубли артикулов АКЭЛ (208606, 208504), парсинг кириллического «Р» и модулей ЩР у IEK, leak/poles/DVA у EKF, кривых B/C/D и токов у Chint.',
            'Исправлена логика подбора в «Щит ЩР» (УЗИП 1P×3/2P, без RC-цепочек и сменных картриджей, без Legrand в комплектах IEK, бытовые ВА-101/103 у Dekraft, k.unpriced) и «Привод» (k_din/sd_break/i_auto, без кривой B и Legrand).',
            'Добавлена встроенная версионность (История версий) и автопроверка/обновление напрямую по ссылке GitHub с прогрессом загрузки.',
            'Обновлён дизайн: верхний цветовой акцент брендов в карточках комплектов, ссылки ↗ прямо из BOM, компактные вкладки мастеров.',
        ],
    },
    {
        'v': '2.5.0', 'd': '25.12.2026', 't': 'Полный каталог IEK, 100% ссылки EKF, щит ЩР и скидка в Спец.',
        'items': [
            'Полный официальный прайс IEK: 63 329 позиций (54 307 с РРЦ с НДС, ссылки iek.ru и qr.iek.group).',
            '100% ссылки EKF на ekfgroup.com (sitemap + specs + официальный поиск).',
            '5-й конфигуратор «Щит распределения (ЩР / ВРУ)» по 6 брендам с корпусами и переходом в подбор шкафа.',
            'Скидка/наценка % (сохраняется в localStorage, влияет на итоги и Excel/CSV), ∑ шт. и кнопка «Подобрать шкаф по Спец.».',
        ],
    },
    {
        'v': '2.4.0', 'd': '25.12.2026', 't': 'Глубокая сверка с официальными сайтами',
        'items': [
            'Пересобраны Regul (127 поз., reglab.ru), АБАК (59 поз., incomsystem.ru) и Segnetics (39 поз., segnetics.com/ru/).',
            'Все ссылки Shenler переведены на bonpet.tech; строгие профили фиксаторов/перемычек по числу контактов.',
            'Уточнены подборы ONI (без PLR-S / ~230 В при ЦПУ =24 В) и АБАК K3 ПАЗ (K3.AI.10.08.00 строго для ТС).',
        ],
    },
    {
        'v': '2.3.0', 'd': '25.12.2026', 't': 'Исправление ввода чисел в конфигураторах',
        'items': [
            'Частичное обновление результатов (#wizResults) без пересоздания полей ввода — курсор не прыгает при вводе.',
            'Поддержка ArrowUp/Down (+Shift), Enter и безопасное сохранение пустого поля при наборе.',
        ],
    },
    {
        'v': '2.2.0', 'd': '25.12.2026', 't': 'Привод, шкафы НКУ и новые бренды',
        'items': [
            'Добавлены ONI (2 277), VEDA MC (812), Wiren Board (126), Segnetics (39).',
            'Конфигураторы «Привод и пуск двигателя» и «Подбор шкафа НКУ / ЩА», 7 платформ в «Сигналах ПЛК».',
        ],
    },
    {
        'v': '2.1.0', 'd': '25.12.2026', 't': 'Полный каталог ОВЕН + MEYERTEC и сигналы ПЛК',
        'items': [
            'Добавлено 82 017 позиций ОВЕН и MEYERTEC с ценами с НДС и профилями совместимости Мх210/Мх110/ПРМ.',
            'Добавлены конфигураторы «Сигналы ПЛК» и «Подбор ПЛК ОВЕН».',
        ],
    },
    {
        'v': '2.0.0', 'd': '25.12.2026', 't': 'Оптимизация, gzip-архив и тёмная тема',
        'items': [
            'Сжатие встроенных данных через DecompressionStream(gzip) и ленивая распаковка характеристик КЭАЗ/EKF.',
            'Новый дизайн на CSS-токенах с тёмной темой, экспорт в настоящий числовой .xlsx с формулой SUM, Undo (Ctrl+Z).',
        ],
    },
]


def _git_short_rev():
    try:
        out = subprocess.check_output(
            ['git', 'rev-parse', '--short', 'HEAD'],
            cwd=os.path.dirname(os.path.abspath(__file__)),
            stderr=subprocess.DEVNULL,
            text=True,
        ).strip()
        return out or 'local'
    except Exception:
        return 'local'

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import data_akel as AK          # noqa: E402
import data_akel_acc as AA      # noqa: E402
import data_ekf as E            # noqa: E402
import data_keaz as K           # noqa: E402
import data_keaz_full as KF     # noqa: E402
import data_ekf_master as EM    # noqa: E402
import data_provento as PV      # noqa: E402
import data_iek as IK            # noqa: E402
import data_systeme as SD        # noqa: E402
import data_dkc as DK            # noqa: E402
import data_shenler as SH        # noqa: E402
import data_chint as CH          # noqa: E402
import data_ipex as IX           # noqa: E402
import data_selectric as SL      # noqa: E402
import data_owen as OW           # noqa: E402
import data_regul as RG          # noqa: E402
import data_abak as AB           # noqa: E402
import data_oni as ON            # noqa: E402
import data_wirenboard as WB     # noqa: E402
import data_veda as VD           # noqa: E402
import data_segnetics as SG      # noqa: E402
import data_kvt as KV            # noqa: E402
import data_paritet as PR        # noqa: E402
import data_cable_ru as CB       # noqa: E402
import data_meandr as MZ         # noqa: E402
import data_promrukav as PU      # noqa: E402
import data_fif as FF            # noqa: E402
import data_novatek as NV        # noqa: E402
import data_energomera as EM2    # noqa: E402
import data_mercury as MR        # noqa: E402
import data_bolid as BL          # noqa: E402
import data_elemer as EL         # noqa: E402
import data_werkel as WK         # noqa: E402
import data_arlight as AR        # noqa: E402
import data_relsib as RS         # noqa: E402
import data_rubezh as RB         # noqa: E402
import data_perco as PC          # noqa: E402
import data_energoservis as ES   # noqa: E402
import data_moxa as MX           # noqa: E402
import data_kyland as KY         # noqa: E402
import data_meanwell as MW       # noqa: E402
import data_siemens as SI        # noqa: E402
import data_schneider as SE      # noqa: E402
import data_delta as DL          # noqa: E402

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'konfigurator.html')
TPL = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'template.html')

CATS = [
    ('mccb', 'Автоматы в литом корпусе'),
    ('acb', 'Воздушные автоматы'),
    ('mcb', 'Модульные автоматы'),
    ('avdt', 'АВДТ (дифавтоматы)'),
    ('uzo', 'УЗО и блоки дифзащиты'),
    ('vn', 'Выключатели нагрузки и рубильники'),
    ('km', 'Контакторы'),
    ('relay', 'Реле (тепловые, промежуточные, контроля)'),
    ('acc', 'Аксессуары и комплектующие'),
]
CATS[-1:-1] = (KF.CATS_EXTRA + EM.CATS_EXTRA + PV.CATS_EXTRA + IK.CATS_EXTRA +
               SD.CATS_EXTRA + DK.CATS_EXTRA + SH.CATS_EXTRA + CH.CATS_EXTRA +
               IX.CATS_EXTRA + SL.CATS_EXTRA + OW.CATS_EXTRA + RG.CATS_EXTRA +
               AB.CATS_EXTRA + ON.CATS_EXTRA + WB.CATS_EXTRA + VD.CATS_EXTRA +
               SG.CATS_EXTRA)  # разделы полных каталогов, ПЛК и привода идут перед аксессуарами

ITEMS = []
ACC = {}
PROF = {}


def num(x):
    return int(x) if isinstance(x, float) and x.is_integer() else x


POLES_FIX = {'1': '1P', '2': '2P', '3': '3P', '4': '4P', 1: '1P', 2: '2P', 3: '3P', 4: '4P'}  # «1» и «1P» — одно и то же


def clean(d):
    out = {}
    for k, v in d.items():
        if v in (None, '', [], {}):
            continue
        if k == 'poles' and v in POLES_FIX:
            v = POLES_FIX[v]
        out[k] = num(v)
    return out


def add_item(b, c, s, n, a, **kw):
    ITEMS.append(clean(dict(b=b, c=c, s=s, n=n.strip(), a=clean(a), **kw)))


def add_acc(key, **kw):
    if key not in ACC:
        ACC[key] = clean(kw)


def convert_profile(prefix, pr):
    keys = lambda lst: [f'{prefix}:{x}' for x in lst]
    out = {'s': [[t, keys(l)] for t, l in pr['sec'] if l]}
    out['l'] = []
    for lm in pr.get('limits', []):
        if not lm['skus']:
            continue
        out['l'].append(clean(dict(k=keys(lm['skus']), max=lm['max'], t=lm['label'],
                                   h=1 if lm.get('hard') else 0,
                                   when=keys(lm['when']) if lm.get('when') else None,
                                   bonus=keys(lm['bonus']) if lm.get('bonus') else None)))
    out['r'] = []
    for r in pr.get('rules') or []:
        if not r['a'] or not r['b']:
            continue
        out['r'].append(clean(dict(t=r['t'], a=keys(r['a']), b=keys(r['b']), m=r['msg'],
                                   iff=keys(r['if_any']) if r.get('if_any') else None)))
    out['n'] = pr.get('notes', [])
    out['o'] = {f'{prefix}:{k}': v for k, v in (pr.get('on') or {}).items()}
    out['d'] = {f'{prefix}:{k}': v for k, v in (pr.get('defq') or {}).items()}
    return clean(out)


def icu_from_name(n):
    m = re.search(r'(\d+(?:,\d+)?) ?(?:кА|kA)', n)
    return f'{m.group(1)} кА' if m else None


MOUNT = {'С': 'стационарный', 'С3': 'стационарный, заднее присоединение', 'В': 'выкатной'}
MODULAR = 'Выключатель автоматический модульный'
RCBO = 'Выключатель автоматический дифференциального тока (АВДТ)'
RCCB = 'Выключатель дифференциального тока (УЗО)'
MAGNETIC = 'только электромагнитный расцепитель'


def with_brand(n, brand):
    n = n.strip()
    return n if brand in n.upper() else f'{n} {brand}'


def akel_full(i):
    """Полное наименование: тип изделия + обозначение из каталога + основные параметры + АКЭЛ."""
    a, c, d = i['a'], i['c'], i['n']
    cur = str(a.get('cur', '')).replace('.', ',')
    if c == 'va55':
        # в каталоге у части обозначений латинская «C» и лишний пробел («…-С -PRO»)
        d = re.sub(r'\s+-', '-', d).replace('-C-PRO', '-С-PRO').replace('-CЗ-PRO', '-СЗ-PRO')
        d = d.replace('ЭДМ5E', 'ЭДМ5Е').replace('ЭДМ6E', 'ЭДМ6Е')   # латинская E в таблицах 690 В
        sw = a['trip'] == 'ВН'
        head = 'Выключатель нагрузки' if sw else 'Выключатель автоматический'
        out = [f'{head} в литом корпусе {d}', a['poles'], f'{cur} А']
        if not sw:
            out += [a['icu'], f'расцепитель {a["trip"]}' + (' с МАК' if a['mak'] == 'МАК' else '')]
        return ', '.join(out + [MOUNT[a['mount']]]) + ', АКЭЛ'
    if c == 'mcb':
        code, ka = a['series'].split(' ', 1)
        dc = ' постоянного тока' if code.endswith('DC') else ''
        return f'{MODULAR}{dc} ВА47 MCB-{code} {a["poles"]} {cur} А ({a["curve"]}) {ka} АКЭЛ'
    if c == 'aksol':
        series = a['series']
        model, kind = {'N (AC) 10 кА': ('MCB-N-AKSOL', ''), 'H (AC) 10 кА': ('MCB-H-AKSOL', ''),
                       'L (AC) 15 кА': ('MCB-L-AKSOL', ''), 'H (DC)': ('MCB-H-AKSOL-DC', ' постоянного тока'),
                       'UC': ('MCB-H-AKSOL-UC', ' переменного и постоянного тока')}[series]
        ka = ' '.join(a['ka'].split()[:2])
        return f'{MODULAR}{kind} ВА47 {model} {a["poles"]} {cur} А ({a["curve"]}) {ka} АКЭЛ'
    if c == 'm125l':
        dc = ' постоянного тока' if a['kind'] == 'DC' else ''
        return f'{MODULAR}{dc} M125L ({a["kind"]}) {a["poles"]} {cur} А ({a["curve"]}) {a["ka"]} АКЭЛ'
    if c == 'm125h':
        return f'{MODULAR} M125H(MA) {a["poles"]} {cur} А ({a["curve"]}) 10 кА, {MAGNETIC}, АКЭЛ'
    if c == 'nma':
        return f'{MODULAR} ВА47 MCB-N-MA {a["poles"]} {cur} А (D) 6 кА, {MAGNETIC}, АКЭЛ'
    if c in ('ard', 'ards', 'ardh', 'arc', 'arc_aksol'):
        p = akel_params(i)
        series = p['series'].replace(' (АКЭЛ)', '')
        curve = f' ({p["curve"]})' if p.get('curve') else ''
        return f'{RCBO} {series} {p["poles"]} {cur} А{curve} {p["leak"]} мА тип {p["type"]} {p["icu"]} АКЭЛ'
    if c in ('vdh', 'vdh_aksol'):
        p = akel_params(i)
        series = 'VDH AKSOL' if c == 'vdh_aksol' else 'VDH'
        return f'{RCCB} {series} {p["poles"]} {cur} А {p["leak"]} мА тип {p["type"]} АКЭЛ'
    if c == 'msd':
        return f'Выключатель нагрузки модульный MSD {a["poles"]} {cur} А АКЭЛ'
    if c == 'udt':
        release = 'механический' if a['kind'].startswith('УДТМ') else 'электронный'
        return f'Блок дифференциального тока {d}, {release}, 63 А, АКЭЛ'
    if c == 'mc':
        coil = 'катушка ' + a['coil'] if a['coil'] != 'уточнить' else 'катушку уточнить'
        return f'Контактор {d}, 3P, {cur} А, 2НО+2НЗ, {coil}, АКЭЛ'
    if c == 'mt':
        model = d.split(' реле')[0]
        return f'Реле тепловое {model}, уставка {a["range"]}, для контакторов {a["comp"]}, АКЭЛ'
    raise KeyError(c)


# ============================================================ EKF
EKF_CAT = {'e_mccb': 'mccb', 'e_acb': 'acb', 'e_mcb': 'mcb', 'e_mcb100': 'mcb', 'e_avdt': 'avdt',
           'e_vn': 'vn', 'e_kme': 'km', 'e_acc': 'acc'}


def ekf():
    skus = list(dict.fromkeys(E.USERS + E.ALT + ['acb-45-uvr-3200-6300-230ac']))
    for s in skus:
        cat, a = E.classify(s)
        name, price, status, url = E.info(s)
        c = EKF_CAT[cat]
        p = {}
        if cat == 'e_mccb':
            p = {'series': a['series'] + ' (EKF)', 'frame': str(a['frame']), 'poles': a['poles'],
                 'cur': a['cur'], 'icu': a['icu'], 'trip': 'термомагнитный' + (f' {a["im"]}' if a.get('im') else '')}
        elif cat == 'e_acb':
            p = {'series': 'ВА-45 (EKF)', 'cur': a['cur'], 'poles': '3P', 'icu': icu_from_name(name)}
        elif cat in ('e_mcb', 'e_mcb100'):
            p = {'series': a['series'] + ' (EKF)', 'poles': a['poles'], 'curve': a['curve'], 'cur': a['cur'],
                 'icu': icu_from_name(name)}
        elif cat == 'e_avdt':
            p = {'series': 'АВДТ-63N (EKF)', 'poles': a['poles'], 'curve': a['curve'], 'cur': a['cur'],
                 'leak': a['leak'], 'type': a['type'], 'icu': icu_from_name(name)}
        elif cat == 'e_vn':
            p = {'series': a['series'] + ' (EKF)', 'poles': a['poles'], 'cur': a['cur']}
        elif cat == 'e_kme':
            p = {'series': a['series'] + ' (EKF)', 'poles': '3P', 'cur': a['cur'], 'coil': a['coil']}
        else:
            p = {'group': 'ВА-45 (EKF)'}
        rep = [[r, t] for r, t in E.REPL.get(s, [])]
        flags = list(E.FLAGS.get(s, []))
        key = None
        pr = E.profile(s)
        if pr:
            key = f'e:{s}'
            PROF[key] = convert_profile('e', pr)
            for _, lst in pr['sec']:
                for x in lst:
                    n2, pr2, st2, u2 = E.info(x)
                    add_acc(f'e:{x}', n=with_brand(n2, 'EKF'), p=pr2, st=st2, u=u2, f=E.acc_flags(x))
        alt = s not in E.USERS
        add_item('e', c, s, with_brand(name, 'EKF'), p, d=name.strip(), p=price, st=status, u=url, f=flags, k=key,
                 rep=rep, alt=alt or None)


# ============================================================ КЭАЗ
KEAZ_CAT = {'k_od': 'mccb', 'k_va57': 'mccb', 'k_oa': 'acb', 'k_mcb': 'mcb', 'k_avdt': 'avdt',
            'k_km': 'km', 'k_vr': 'vn', 'k_acc_main': 'acc'}


def keaz():
    for s in K.USERS:
        cat, a = K.classify(s)
        name, price, close, url = K.info(s)
        sp = K.specs(s)
        c = KEAZ_CAT[cat]
        npoles = sp.get('Количество полюсов')
        npoles = f'{npoles}P' if npoles else None
        if cat == 'k_od':
            p = {'series': 'OptiMat D (КЭАЗ)', 'frame': a['frame'], 'trip': a['trip'], 'cur': a.get('cur'),
                 'icu': a.get('icu'), 'poles': npoles}
        elif cat == 'k_va57':
            p = {'series': 'ВА57-35 (КЭАЗ)', 'cur': a['cur'], 'icu': a['icu'], 'poles': npoles}
        elif cat == 'k_oa':
            p = {'series': 'OptiMat A (КЭАЗ)', 'frame': a['size'], 'cur': a['cur'], 'icu': a['icu'],
                 'poles': a['poles']}
        elif cat == 'k_mcb':
            p = {'series': a['series'] + ' (КЭАЗ)', 'poles': a['poles'], 'curve': a['curve'], 'cur': a['cur'],
                 'icu': a['icu']}
        elif cat == 'k_avdt':
            p = {'series': a['series'] + ' (КЭАЗ)', 'poles': a['poles'], 'curve': 'C', 'cur': a['cur'],
                 'leak': a['leak'], 'type': a['type'], 'icu': a['icu']}
        elif cat == 'k_km':
            p = {'series': a['series'] + ' (КЭАЗ)', 'cur': a['cur'], 'poles': a['poles'], 'coil': a['coil']}
        elif cat == 'k_vr':
            p = {'series': 'ВР32 (КЭАЗ)', 'frame': a['series'], 'cur': a['cur'], 'poles': npoles}
        else:
            p = {'group': a['group']}
        flags = list(K.FLAGS.get(s, []))
        key = None
        pr = K.profile(s)
        if pr:
            key = f'k:{s}'
            PROF[key] = convert_profile('k', pr)
            for _, lst in pr['sec']:
                for x in lst:
                    n2, pr2, cl2, u2 = K.info(x)
                    add_acc(f'k:{x}', n=with_brand(n2, 'КЭАЗ'), p=pr2, st='по запросу' if cl2 else None, u=u2,
                            f=K.FLAGS.get(x))
        add_item('k', c, s, with_brand(name, 'КЭАЗ'), p, d=name.strip(), p=price,
                 st='Цена по запросу' if price is None else None, u=url, f=flags, k=key)


# ============================================================ АКЭЛ
AK_CAT = {'va55': 'mccb', 'mcb': 'mcb', 'aksol': 'mcb', 'm125l': 'mcb', 'm125h': 'mcb', 'nma': 'mcb',
          'ard': 'avdt', 'ards': 'avdt', 'ardh': 'avdt', 'arc': 'avdt', 'arc_aksol': 'avdt',
          'vdh': 'uzo', 'vdh_aksol': 'uzo', 'udt': 'uzo', 'msd': 'vn', 'mc': 'km', 'mt': 'relay'}


def akel_params(i):
    a, c = i['a'], i['c']
    if c == 'va55':
        return {'series': 'ВА55-PRO (АКЭЛ)', 'frame': a['frame'], 'poles': a['poles'], 'cur': a['cur'],
                'trip': a['trip'], 'mak': a['mak'], 'mount': a['mount'],
                'icu': a['icu'] if a['icu'] != '—' and a['trip'] != 'ВН' else None}
    if c == 'mcb':
        s, ka = a['series'].split(' ', 1)
        s = {'N-DC': 'MCB-N DC', 'H-DC': 'MCB-H DC'}.get(s, 'MCB-' + s)
        return {'series': s + ' (АКЭЛ)', 'poles': a['poles'], 'curve': a['curve'], 'cur': a['cur'], 'icu': ka}
    if c == 'aksol':
        s = {'N (AC) 10 кА': 'MCB-N-AKSOL', 'H (AC) 10 кА': 'MCB-H-AKSOL', 'L (AC) 15 кА': 'MCB-L-AKSOL',
             'H (DC)': 'MCB-H-AKSOL DC', 'UC': 'MCB-H-AKSOL UC'}[a['series']]
        return {'series': s + ' (АКЭЛ)', 'poles': a['poles'], 'curve': a['curve'], 'cur': a['cur'],
                'icu': a['ka']}
    if c == 'm125l':
        return {'series': f'M125L {a["kind"]} (АКЭЛ)', 'poles': a['poles'], 'curve': a['curve'],
                'cur': a['cur'], 'icu': a['ka']}
    if c == 'm125h':
        return {'series': 'M125H(MA) (АКЭЛ)', 'poles': a['poles'], 'curve': a['curve'], 'cur': a['cur'],
                'icu': '10 кА'}
    if c == 'nma':
        return {'series': 'MCB-N-MA (АКЭЛ)', 'poles': a['poles'], 'curve': 'D', 'cur': a['cur'], 'icu': '6 кА'}
    if c in ('ard', 'ards', 'ardh', 'arc', 'arc_aksol'):
        series = {'ard': 'ARD', 'ards': 'ARD-S', 'ardh': 'ARD-H', 'arc': 'ARC', 'arc_aksol': 'ARC AKSOL'}[c]
        poles = a.get('poles') or '1P+N'
        return {'series': series + ' (АКЭЛ)', 'poles': poles, 'curve': a.get('curve'), 'cur': a['cur'],
                'leak': a['leak'], 'type': a.get('type') or 'AC',
                'icu': icu_from_name(i['n']) or {'ard': '6 кА', 'arc_aksol': '10 кА'}[c]}
    if c == 'vdh':
        return {'series': 'VDH (АКЭЛ)', 'poles': a['poles'], 'cur': a['cur'], 'leak': a['leak'], 'type': 'AC'}
    if c == 'vdh_aksol':
        return {'series': 'VDH AKSOL (АКЭЛ)', 'poles': a['poles'], 'cur': a['cur'], 'leak': a['leak'],
                'type': a['type']}
    if c == 'udt':
        s = 'УДТМ AKSOL' if a['kind'].startswith('УДТМ') else 'УДТ AKSOL'
        return {'series': s + ' (АКЭЛ)', 'poles': a['poles'], 'cur': 63, 'leak': a['leak'], 'type': a['type']}
    if c == 'msd':
        return {'series': 'MSD (АКЭЛ)', 'poles': a['poles'], 'cur': a['cur']}
    if c == 'mc':
        return {'series': 'MC-D (АКЭЛ)', 'poles': '3P', 'cur': a['cur'], 'coil': a['coil']}
    if c == 'mt':
        return {'series': a['frame'] + ' (АКЭЛ)', 'range': a['range']}
    raise KeyError(c)


def akel():
    for c, v in AA.ACC.items():
        add_acc(f'a:{c}', n=v['n'], u=f'{AK.URL[v["src"]]}#page={v["pg"]}', pg=v['pg'], f=v['f'])
    cache_path = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'akel', 'akel_base_cache.json')
    if not AK.pdfs_available():
        cache = json.load(open(cache_path, encoding='utf-8'))
        for k, v in cache.get('extra_acc', {}).items():
            ACC.setdefault(k, v)
        for k, v in cache.get('prof', {}).items():
            PROF[k] = v
        ITEMS.extend(cache.get('items', []))
        print('АКЭЛ (из кэша sources/akel/akel_base_cache.json): позиций', len(cache.get('items', [])))
        return
    start_idx = len(ITEMS)
    base_acc_before = set(ACC.keys())
    items = AK.build_items()
    udt = [i for i in items if i['c'] == 'udt']
    relays = [i for i in items if i['c'] == 'mt']
    for i in udt + relays:
        add_acc(f'a:{i["s"]}', n=akel_full(i), u=f'{AK.URL[i["src"]]}#page={i["pg"]}', pg=i['pg'], f=i['f'])

    done = set()
    akel_prof = {}
    for i in items:
        c = i['c']
        k = i['k']
        key = None
        if k and not k.startswith('none|'):
            key = f'a:{k}'
            if key not in done:
                done.add(key)
                pr = AA.profile_for(k)
                if k.startswith('aks|'):
                    _, series, poles = k.split('|')
                    if series in ('H', 'L'):
                        need = pr['udt_poles']
                        lst = [u['s'] for u in udt if u['a']['poles'] == need]
                        assert lst, k
                        pr['sec'].append((f'Блоки дифзащиты УДТ / УДТМ ({need})', lst))
                        pr['limits'].append(AA.lim(lst, 1, 'один блок УДТ'))
                        pr['notes'].append('УДТ/УДТМ (63 А) по каталогу ставятся на MCB-L/H-AKSOL: '
                                           '1P+N — на 1P, 2P — на 2P, 3P — на 3P, 3P+N — на 4P.')
                if k.startswith('mc|'):
                    cur = int(k.split('|')[1])
                    ids = {code for code, _, (lo, hi) in AK.MT if lo <= cur <= hi}
                    lst = [r['s'] for r in relays if r['s'] in ids]
                    if lst:
                        pr['sec'].append(('Тепловые реле MT-D (по номиналу контактора)', lst))
                        pr['limits'].append(AA.lim(lst, 1, 'одно тепловое реле'))
                        pr['notes'].append('Реле подбирайте по рабочему току двигателя — диапазон уставки в названии.')
                conv = convert_profile('a', pr)
                PROF[key] = conv
                akel_prof[key] = conv
        note = k[5:] if k and k.startswith('none|') else None
        flags = list(i['f'])
        if c == 'va55' and '690' in i['a']['icu']:
            flags.append(('info', 'Аксессуары показаны как для остальных ВА55-PRO этого габарита: отдельных '
                                  'указаний для 690 В в каталоге нет.'))
        add_item('a', AK_CAT[c], i['s'], akel_full(i), akel_params(i), d=i['n'], pr=i.get('pr'), f=flags, k=key, note=note,
                 u=f'{AK.URL[i["src"]]}#page={i["pg"]}', pg=i['pg'], inf=1 if i['inf'] else None)
    extra_acc = {k: v for k, v in ACC.items() if k not in base_acc_before}
    json.dump({'items': ITEMS[start_idx:], 'extra_acc': extra_acc, 'prof': akel_prof},
              open(cache_path, 'w', encoding='utf-8'), ensure_ascii=False, separators=(',', ':'))


def _akel_new_profile_key(x, accs):
    """Формирует проверенный профиль аксессуаров для позиций АКЭЛ из каталогов 2026 г."""
    src_dir = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'akel')
    c = x['c']
    a = x['a']
    have_acc = lambda lst: [s for s in lst if f'a:{s}' in ACC]

    if c == 'mcb_sl':
        key = 'a:new|mcb_sl'
        if key not in PROF:
            sl_codes = ['400550L', '400551L', '400557L', '400556L', '400554L', '400555L', '400552L', '400553L']
            contacts = have_acc(['400550L', '400551L', '400557L', '400556L'])
            combo = have_acc(['400554L', '400555L'])
            rel = have_acc(['400552L', '400553L'])
            sec = [(t, l) for t, l in [
                ('Дополнительные и аварийные контакты', contacts),
                ('Контакт + расцепитель', combo),
                ('Расцепители напряжения', rel),
            ] if l]
            if sec:
                PROF[key] = convert_profile('a', {
                    'sec': sec, 'limits': [], 'rules': [],
                    'notes': ['Аксессуары серии ВА47 MCB-SL (каталог BA47-MCB-S, стр. 5, 17).'],
                })
        return key if key in PROF else None

    if c == 'hbsol_m':
        poles = str(a.get('poles') or '')
        pnum = int(poles[0]) if poles and poles[0].isdigit() else 0
        key = f'a:new|hbsol_m|{pnum}'
        if key not in PROF:
            contacts = have_acc(['430608', '430609', '430606'])
            combo = have_acc(['430607', '430611'])
            rel = have_acc(['430603', '430602', '430601'])
            other = have_acc(['430600', '430610', '430612'])
            bus_map = {1: ['515500'], 2: ['515501'], 3: ['515502'], 4: ['515503']}
            bus = have_acc(bus_map.get(pnum, ['515500', '515501', '515502', '515503']))
            sec = [(t, l) for t, l in [
                ('Вспомогательные контакты', contacts),
                ('Контакт + независимый расцепитель', combo),
                ('Расцепители напряжения', rel),
                ('Рукоятка, блокировка, цоколь', other),
                ('Гребенчатые шины', bus),
            ] if l]
            if sec:
                PROF[key] = convert_profile('a', {
                    'sec': sec, 'limits': [], 'rules': [],
                    'notes': ['Аксессуары серии HBSOL-M (каталог BA47_HBSOL-M_07.2026, стр. 6, 18–19).'],
                })
        return key if key in PROF else None

    if c == 'mc_e':
        cur = int(a.get('cur') or 0)
        grp = 'le38' if cur <= 38 else 'ge40'
        key = f'a:new|mc_e|{grp}'
        if key not in PROF:
            contacts = have_acc(['418950', '418951', '418952'])
            timers = have_acc(['418960', '418961', '418962', '418963', '418964', '418965'])
            surge = have_acc(['418955', '418956'])
            lock = have_acc(['418953', '418966'] if grp == 'le38' else ['418954', '418967'])
            sec = [(t, l) for t, l in [
                ('Дополнительные контакты', contacts),
                ('Пневматические таймеры', timers),
                ('Ограничители перенапряжения', surge),
                ('Блокировка и реверсивные шинки', lock),
            ] if l]
            if sec:
                PROF[key] = convert_profile('a', {
                    'sec': sec, 'limits': [], 'rules': [],
                    'notes': ['Аксессуары серии ВА47 MC-E (каталог ВА47_MC-E_07.2026, стр. 6–7).'],
                })
        return key if key in PROF else None

    if c == 'mc_f':
        cur = int(a.get('cur') or 0)
        fix = bool(a.get('fix'))
        key = f'a:new|mc_f|{cur}|{1 if fix else 0}'
        if key not in PROF:
            h3k_map = {115: '477196', 150: '477197', 185: '477198', 265: '477199',
                       400: '477200', 500: '477201', 630: '477202', 800: '477203'}
            coil_fl = {150: ['477160', '477166'], 185: ['477161', '477167'], 265: ['477162', '477168'],
                       400: ['477163', '477169'], 500: ['477164', '477170'], 630: ['477165', '477171']}
            coil_f = {150: ['477172', '477178', '477184', '477190'], 185: ['477173', '477179', '477185', '477191'],
                      265: ['477174', '477180', '477186', '477192'], 400: ['477175', '477181', '477187', '477193'],
                      500: ['477176', '477182', '477188', '477194'], 630: ['477177', '477183', '477189', '477195']}
            contacts = have_acc(['477204', '477205', '477206', '477207', '477208', '477209', '477210', '477211'])
            timers = have_acc(['477212', '477213', '477214', '478212', '478213', '478214'])
            if cur in (115, 150):
                lock = have_acc(['477215'])
            elif cur in (185, 225):
                lock = have_acc(['477216'])
            elif cur in (265, 330, 400, 500):
                lock = have_acc(['477217'])
            else:
                lock = []
            coils = have_acc((coil_fl if fix else coil_f).get(cur, []))
            kit = have_acc([h3k_map[cur]]) if cur in h3k_map else []
            rel = have_acc(['418863', '418864', '418865', '418866', '418867', '418868']) if cur <= 330 else []
            sec = [(t, l) for t, l in [
                ('Вспомогательные контакты (верхний монтаж)', contacts),
                ('Пневматические таймеры', timers),
                ('Взаимная блокировка', lock),
                ('Тепловые реле MT-330', rel),
                ('Сменные катушки управления', coils),
                ('Комплекты главных контактов', kit),
            ] if l]
            if sec:
                PROF[key] = convert_profile('a', {
                    'sec': sec, 'limits': [], 'rules': [],
                    'notes': ['Аксессуары серии ВА47 MC-F (каталог BA47-MC-F_07.2026, стр. 15–16).'],
                })
        return key if key in PROF else None

    if c == 'va55_800':
        fr = int(a.get('frame') or 0)
        key = f'a:new|va55_800|{fr}'
        if key not in PROF:
            kvv = '211168' if fr <= 250 else '211169'
            sec = [(t, l) for t, l in [
                ('Контакты и расцепитель', have_acc(['211166', '211167', '211165'])),
                ('Крышки выводов', have_acc([kvv])),
            ] if l]
            if sec:
                PROF[key] = convert_profile('a', {
                    'sec': sec, 'limits': [], 'rules': [],
                    'notes': ['Аксессуары серии ВА55-800VAC (каталог BA55-800VAC, стр. 14).'],
                })
        return key if key in PROF else None

    if c == 'va55_30hp':
        cur = int(a.get('cur') or 0)
        poles = int(a.get('poles') or 3)
        grp = 'le50' if cur <= 50 else 'gt50'
        key = f'a:new|va55_30hp|{poles}|{grp}'
        if key not in PROF:
            pr_code = '211131' if poles == 4 else '211116'
            kvn_code = '211132' if poles == 4 else '211128'
            vza_code = '211134' if grp == 'le50' else '211135'
            sec = [(t, l) for t, l in [
                ('Контакты и расцепитель', have_acc(['209139', '209140', '211118', '209141'])),
                ('Присоединение и крышки', have_acc([pr_code, kvn_code, vza_code, '211133'])),
            ] if l]
            if sec:
                PROF[key] = convert_profile('a', {
                    'sec': sec, 'limits': [], 'rules': [],
                    'notes': ['Аксессуары серии ВА55-30 НР 100AF (каталог ВА55_НР-ЭБ_07.2026, стр. 5).'],
                })
        return key if key in PROF else None

    if c == 'va55_nrtr':
        m = re.search(r'-(\d{3,4})', x['n'])
        pref = m.group(1)[:-1] if m else ''
        icu = int(a.get('icu') or 0)
        if pref == '10' and icu == 26:
            grp = '30_100'
        elif pref == '10':
            grp = '50_125'
        elif pref == '20':
            grp = '250'
        elif pref == '40':
            grp = '400'
        elif pref == '80':
            grp = '800'
        elif pref == '120':
            grp = '1000_1200'
        else:
            return None
        key = f'a:new|va55_nrtr|{grp}'
        if key not in PROF:
            gmap = {
                '30_100': (['209001', '209002', '209003T'], ['209004'], ['209007', '209009', '209031'], ['209016', '209017']),
                '50_125': (['209001', '209002', '209003T'], ['209004'], ['209010', '209012', '209032'], ['209018', '209019']),
                '250': (['209001', '209002', '209003T'], ['209004'], ['209013', '209015', '209033'], ['209020', '209021']),
                '400': (['209034', '209035'], ['209036T', '209036', '209037'], ['209039', '209040', '209052'], ['209043']),
                '800': (['209034', '209035'], ['209036T', '209036', '209037'], ['209041', '209042', '209053'], ['209044']),
                '1000_1200': ([], [], ['209063'], []),
            }
            ct, rl, dr, cv = gmap[grp]
            sec = [(t, l) for t, l in [
                ('Контакты сигнализации (КСС/КАС/ККС)', have_acc(ct)),
                ('Расцепители напряжения (НР/РМН)', have_acc(rl)),
                ('Рукоятки и моторный привод', have_acc(dr)),
                ('Крышки выводов (КВН/КВВ)', have_acc(cv)),
            ] if l]
            if sec:
                PROF[key] = convert_profile('a', {
                    'sec': sec, 'limits': [], 'rules': [],
                    'notes': ['Аксессуары серии ВА55 НР/ТР (каталог ВА55_НР-ТР_02.2026, стр. 8–17).'],
                })
        return key if key in PROF else None

    if c == 'aksol_nr':
        fr = int(a.get('frame') or 0)
        if fr not in (125, 250, 400, 630, 800):
            return None
        key = f'a:new|aksol_nr|{fr}'
        if key not in PROF:
            fmap = {
                125: (['207862', '207892', '207895'], ['207871', '207875'], ['207865', '207879'], ['207857', '207854'], ['207980', '207990']),
                250: (['207864', '207893', '207896'], ['207873', '207877'], ['207867', '207881'], ['207858', '207851'], ['207872', '207991']),
                400: (['207897', '207894', '207861'], ['207874', '207876'], ['207868', '207882'], ['207859', '207855'], ['207981', '207992']),
                630: (['207897', '207894', '207861'], ['207874', '207876'], ['207869', '207883'], ['207860', '207856'], ['207982', '207993']),
                800: (['207897', '207894', '207861'], ['207874', '207876'], ['207870', '207884'], ['207890', '207888'], ['207983', '207994']),
            }
            ct, rl, dr, cv, pl = fmap[fr]
            sec = [(t, l) for t, l in [
                ('Контакты сигнализации (КСС/КАС/ККС)', have_acc(ct)),
                ('Расцепители напряжения (НР/РМН)', have_acc(rl)),
                ('Рукоятка и моторный привод', have_acc(dr)),
                ('Крышки выводов (КВН/КВВ)', have_acc(cv)),
                ('Цоколь ЦВИ и расширители ПР', have_acc(pl)),
            ] if l]
            if sec:
                PROF[key] = convert_profile('a', {
                    'sec': sec, 'limits': [], 'rules': [],
                    'notes': [f'Аксессуары ВА57-AKSOL НР {fr}AF (каталог ВА57-AKSOL НР 11.2025, стр. 20).'],
                })
        return key if key in PROF else None

    return None


def akel_new():
    """Позиции АКЭЛ из каталогов 2026 г., которых не было (ВА57, MC-контакторы, РТ-реле, аксессуары)."""
    import data_akel_new as NW
    have = {i['s'] for i in ITEMS}
    items, accs = NW.build_new()
    for x in accs:
        key = f"a:{x['s']}"
        if key in ACC:
            continue
        n = x['n'] if x['n'].endswith('АКЭЛ') else x['n'] + ', АКЭЛ'
        add_acc(key, n=n, u=f"{NW.url_for(x['src'])}#page={x['pg']}", pg=x['pg'], f=[])
    prof_wired = 0
    for x in items:
        if x['s'] in have:
            continue
        have.add(x['s'])
        cat, name, a, flags = NW.to_item(x)
        pkey = _akel_new_profile_key(x, accs)
        if pkey:
            prof_wired += 1
            flags = [('info', 'Позиция и аксессуары добавлены из каталога АКЭЛ 2026 г.')] + [
                f for f in flags if 'пока не подобраны' not in f[1]]
        add_item('a', cat, x['s'], name, a, d=x['n'], f=flags, k=pkey, note=None,
                 u=f"{NW.url_for(x['src'])}#page={x['pg']}", pg=x['pg'], inf=None)
    print('АКЭЛ 2026: привязано профилей аксессуаров к позициям:', prof_wired)
    import data_akel_gap as GP
    print('АКЭЛ ВА57-AKSOL из сверки: добавлено', GP.items(add_item, {i['s'] for i in ITEMS}))


# ============================================================ сборка
def check():
    used = collections.Counter()
    for key, pr in PROF.items():
        for _, lst in pr.get('s', []):
            for x in lst:
                assert x in ACC, (key, x)
                used[x] += 1
        allk = {x for _, lst in pr.get('s', []) for x in lst}
        for lm in pr.get('l', []):
            assert set(lm['k']) <= set(ACC), (key, lm)
        for r in pr.get('r', []):
            for x in r['a'] + r['b'] + r.get('iff', []):
                assert x in ACC, (key, x)
        for x in list(pr.get('o', {})) + list(pr.get('d', {})):
            assert x in allk, (key, x)
    for it in ITEMS:
        if it.get('k'):
            assert it['k'] in PROF, it
        assert it['c'] in dict(CATS), it
        for r, _ in it.get('rep', []):
            assert any(x['b'] == it['b'] and x['s'] == r for x in ITEMS), (it['s'], r)
    dup = [k for k, v in collections.Counter((i['b'], i['s']) for i in ITEMS).items() if v > 1]
    print('повторяющиеся артикулы:', dup)
    unused = sorted(k for k in ACC if k not in used)
    print('аксессуаров без профиля:', len(unused), unused[:20])


def main():
    ekf()
    keaz()
    print('КЭАЗ полный каталог: позиций', KF.items(ITEMS, add_item))
    print('EKF мастер-каталог 2026: позиций', EM.items(add_item))
    print('Provento: позиций', PV.items(add_item))
    print('IEK: позиций', IK.items(add_item))
    print('Systeme/Dekraft: позиций', SD.items(add_item))
    print('DKC: позиций', DK.items(add_item))
    print('Shenler: позиций', SH.items(add_item))
    print('Chint: позиций', CH.items(add_item))
    print('IPEX: позиций', IX.items(add_item), 'готовых шкафов', IX.cabinets(add_item))
    print('Selectric: позиций', SL.items(add_item))
    print('ОВЕН + MEYERTEC: позиций', OW.items(add_item))
    print('ОВЕН: профили совместимости', OW.accessories(add_acc, PROF, convert_profile))
    print('Regul: позиций', RG.items(add_item))
    print('АБАК К2/К3: позиций', AB.items(add_item))
    print('ONI: позиций', ON.items(add_item))
    print('Wiren Board: позиций', WB.items(add_item))
    print('VEDA MC: позиций', VD.items(add_item))
    print('Segnetics: позиций', SG.items(add_item))
    CATS.extend(KV.CATS_EXTRA)
    CATS.extend(PR.CATS_EXTRA)
    CATS.extend(CB.CATS_EXTRA)
    CATS.extend(MZ.CATS_EXTRA)
    CATS.extend(PU.CATS_EXTRA)
    CATS.extend(FF.CATS_EXTRA)
    CATS.extend(NV.CATS_EXTRA)
    CATS.extend(EM2.CATS_EXTRA)
    CATS.extend(MR.CATS_EXTRA)
    CATS.extend(BL.CATS_EXTRA)
    CATS.extend(EL.CATS_EXTRA)
    CATS.extend(WK.CATS_EXTRA)
    CATS.extend(AR.CATS_EXTRA)
    CATS.extend(RS.CATS_EXTRA)
    CATS.extend(RB.CATS_EXTRA)
    CATS.extend(PC.CATS_EXTRA)
    CATS.extend(ES.CATS_EXTRA)
    CATS.extend(MX.CATS_EXTRA)
    CATS.extend(KY.CATS_EXTRA)
    CATS.extend(MW.CATS_EXTRA)
    CATS.extend(SI.CATS_EXTRA)
    CATS.extend(SE.CATS_EXTRA)
    CATS.extend(DL.CATS_EXTRA)
    print('КВТ: позиций', KV.items(add_item))
    print('Паритет: позиций', PR.items(add_item))
    print('Кабель ГОСТ РФ: позиций', CB.items(add_item))
    print('Меандр: позиций', MZ.items(add_item))
    print('Промрукав: позиций', PU.items(add_item))
    print('Евроавтоматика F&F: позиций', FF.items(add_item))
    print('Новатек-Электро: позиций', NV.items(add_item))
    print('Энергомера: позиций', EM2.items(add_item))
    print('Меркурий (Инкотекс): позиций', MR.items(add_item))
    print('НВП Болид: позиций', BL.items(add_item))
    print('НПП ЭЛЕМЕР: позиций', EL.items(add_item))
    print('Werkel: позиций', WK.items(add_item))
    print('Arlight: позиций', AR.items(add_item))
    print('НПК РЭЛСИБ: позиций', RS.items(add_item))
    print('Рубеж (RUBEZH): позиций', RB.items(add_item))
    print('PERCo: позиций', PC.items(add_item))
    print('Энергосервис: позиций', ES.items(add_item))
    print('Moxa: позиций', MX.items(add_item))
    print('Kyland: позиций', KY.items(add_item))
    print('Mean Well: позиций', MW.items(add_item))
    print('Siemens: позиций', SI.items(add_item))
    print('Schneider Electric: позиций', SE.items(add_item))
    print('Delta Electronics: позиций', DL.items(add_item))
    print('Shenler: принадлежности', SH.accessories(add_acc, PROF, convert_profile))
    akel()
    akel_new()
    import route
    CATS.extend(route.CATS_EXTRA)
    print('перенесено позиций по типам изделий:', route.route(ITEMS))
    # Дедупликация точных пар (b, s) — оставляем наиболее полную запись (с ценой/профилем/URL)
    _by_bs = {}
    _dedup = []
    _n_dedup = 0
    for _it in ITEMS:
        _k = (_it['b'], _it['s'])
        if _k not in _by_bs:
            _by_bs[_k] = len(_dedup)
            _dedup.append(_it)
        else:
            _idx = _by_bs[_k]
            _old = _dedup[_idx]
            _sc = lambda x: (2 if x.get('k') else 0) + (1 if x.get('p') is not None else 0) + (1 if x.get('u') else 0) + len(x.get('a') or {}) * 0.01
            if _sc(_it) > _sc(_old):
                _dedup[_idx] = _it
            _n_dedup += 1
    if _n_dedup:
        ITEMS[:] = _dedup
        print(f'дедуплицировано записей (b, s): {_n_dedup}')
    check()
    # нормализация габаритов (100 → 100AF для силовых автоматов, чтобы не было дублирующихся чипов)
    for i in ITEMS:
        if i['c'] in ('mccb', 'acb'):
            fr = (i.get('a') or {}).get('frame')
            if fr is not None and re.fullmatch(r'\d+', str(fr)):
                i['a']['frame'] = f'{fr}AF'
    # степень защиты и цвет RAL для корпусов и шкафов: если в данных не указаны, берём из названия
    ipre = re.compile(r'\bIP ?(\d{2})\b', re.I)
    ralre = re.compile(r'\bRAL ?(\d{4})\b', re.I)
    enc_cats = ('enc', 'sd_cab', 'dk_enc', 'p_cab', 'x_cab', 'x_frame', 'x_panel', 'x_door')
    n_ip = 0
    n_ral = 0
    for i in ITEMS:
        if i['c'] in enc_cats:
            a = i.get('a') or {}
            if not a.get('ip'):
                m = ipre.search(i['n'])
                if m:
                    i.setdefault('a', {})['ip'] = 'IP' + m.group(1)
                    n_ip += 1
            if not a.get('color'):
                m = ralre.search(i['n'])
                if m:
                    i.setdefault('a', {})['color'] = 'RAL' + m.group(1)
                    n_ral += 1
    print('степень защиты дополнена из названий:', n_ip, '| цвет RAL дополнен:', n_ral)
    # Обогащение атрибутов ПЧ / УПП / двигателей (kw, phs) и тепловых реле (rmin, rmax)
    kw_re = re.compile(r'(?<![\d.,])(\d+(?:[.,]\d+)?)\s*(?:кВт|kW)\b', re.I)
    kw_pk_re = re.compile(r'(?:^|[\s\-_])P(\d+)[KК](\d)(?:\D|$)', re.I)
    kw_k_re = re.compile(r'-(\d+)[KК](\d)(?:[-/\s]|$)')
    kw_k75_re = re.compile(r'(?:^|[\s\-_])[KК](\d{2})(?:[-/\s]|$)')
    kw_vfd_re = re.compile(r'VFD\d+-(\d+(?:[.,]\d+)?)[KК]\b', re.I)
    drive_cats = {'o_drive', 'v_vfd', 'v_mcd', 'm_drive', 'm_motor', 'l_motor', 'i_auto', 'psu', 'k_ctrl', 'k_auto', 'sd_ctrl', 'n_other', 'e_other', 'si_drv', 'dl_drv'}
    drive_name_re = re.compile(r'преобразователь частоты|\bпчв\b|\bпч\b|плавного пуска|\bупп\b|электродвигатель|эл\.двиг', re.I)
    trel_name_re = re.compile(r'теплов|перегруз|ртл|рти|рт-|nr2|lr[d|e]|рэт', re.I)
    rng_re = re.compile(r'(\d+(?:[.,]\d+)?)\s*[-–…]\s*(\d+(?:[.,]\d+)?)\s*[АA]\b')
    n_kw = n_phs = n_rng = 0
    for i in ITEMS:
        c = i['c']
        nm = i['n']
        a = i.setdefault('a', {})
        if (c in drive_cats or drive_name_re.search(nm)) and drive_name_re.search(nm):
            if a.get('kw') is None:
                val = None
                m = kw_re.search(nm)
                if m:
                    val = float(m.group(1).replace(',', '.'))
                elif (m := kw_vfd_re.search(nm)):
                    val = float(m.group(1).replace(',', '.'))
                elif (m := kw_pk_re.search(nm)):
                    val = float(f'{m.group(1)}.{m.group(2)}')
                elif (m := kw_k_re.search(nm)):
                    val = float(f'{m.group(1)}.{m.group(2)}')
                elif (m := kw_k75_re.search(nm)):
                    val = float(f'0.{m.group(1)}')
                if val is not None and 0.05 <= val <= 2000:
                    a['kw'] = num(val)
                    n_kw += 1
            if not a.get('phs'):
                nl = nm.lower()
                if re.search(r'690\s*в|660\s*в|\bt6\b|6t', nl):
                    a['phs'] = '3Ф 690В'; n_phs += 1
                elif re.search(r'1\s*ф\b|1x220|1х220|1x230|1х230|~220|220\s*в|230\s*в|2t|2s|\bs2\b', nl):
                    a['phs'] = '1Ф 220В'; n_phs += 1
                elif re.search(r'3\s*ф\b|380\s*в|400\s*в|3x380|3х380|3x400|3х400|4t|\bt4\b', nl):
                    a['phs'] = '3Ф 380В'; n_phs += 1
        if c in ('relay', 'k_rel', 'sd_ctrl', 'k_ctrl') and trel_name_re.search(nm):
            if a.get('rmin') is None:
                src = str(a.get('range') or '') + ' ' + nm
                m = rng_re.search(src)
                if m:
                    r1, r2 = float(m.group(1).replace(',', '.')), float(m.group(2).replace(',', '.'))
                    if 0.05 <= r1 < r2 <= 2000:
                        a['rmin'] = num(r1)
                        a['rmax'] = num(r2)
                        n_rng += 1
    print(f'обогащено: kw={n_kw}, phs={n_phs}, диапазон тепловых реле={n_rng}')
    # исходное обозначение нужно только там, где артикул повторяется (старые сохранённые спецификации)
    dup = collections.Counter((i['b'], i['s']) for i in ITEMS)
    for i in ITEMS:
        if dup[(i['b'], i['s'])] < 2 and not i.get('pr'):
            i.pop('d', None)

    # интернирование префиксов URL и повторяющихся текстов флагов (без потери данных)
    def _prefix(u):
        if not u:
            return ''
        if u.startswith('https://'):
            slash = u.find('/', 8)
            if slash > 0:
                p2 = u.find('/', slash + 1)
                p3 = u.find('/', p2 + 1) if p2 > 0 else -1
                return u[:(p3 + 1 if p3 > 0 else slash + 1)]
        return ''

    pref_cnt = collections.Counter()
    for it in ITEMS:
        p = _prefix(it.get('u'))
        if p:
            pref_cnt[p] += 1
    for av in ACC.values():
        p = _prefix(av.get('u'))
        if p:
            pref_cnt[p] += 1
    urls = [p for p, c in pref_cnt.most_common(88) if c >= 5]
    # сортируем длинные префиксы первыми, чтобы совпадение было максимально точным
    urls.sort(key=len, reverse=True)

    def _pack_url(u):
        if not u:
            return u
        for idx, p in enumerate(urls):
            if u.startswith(p):
                return f'\t{idx}\t{u[len(p):]}'
        return u

    fmsg_idx = {}
    fmsgs = []

    def _pack_flags(fl):
        if not fl:
            return fl
        out = []
        for lvl, msg in fl:
            idx = fmsg_idx.get(msg)
            if idx is None:
                idx = len(fmsgs)
                fmsg_idx[msg] = idx
                fmsgs.append(msg)
            out.append([lvl, idx])
        return out

    packed_items = []
    for it in ITEMS:
        o = dict(it)
        if 'u' in o:
            o['u'] = _pack_url(o['u'])
        if 'f' in o:
            o['f'] = _pack_flags(o['f'])
        packed_items.append(o)
    packed_acc = {}
    for k, v in ACC.items():
        o = dict(v)
        if 'u' in o:
            o['u'] = _pack_url(o['u'])
        if 'f' in o:
            o['f'] = _pack_flags(o['f'])
        packed_acc[k] = o

    # Проверяем, что все артикулы мастеров ПЛК/сигналов существуют в ITEMS
    bs_set = {(i['b'], i['s']) for i in ITEMS}
    plc_data = OW.plc_wizard_data()
    for grp_name in ('controllers', 'io', 'psus', 'extras'):
        for rec in plc_data.get(grp_name, []):
            assert ('o', rec['s']) in bs_set, f'OWEN wizard SKU missing in ITEMS: {grp_name} {rec}'
    for req_r in ('R500 CU 00 051', 'R500 CU 00 061', 'R500 PP 00 011', 'R500 PP 00 051', 'R500 DI 32 013', 'R500 DI 16 021',
                  'R500 DO 32 013', 'R500 DO 16 021', 'R500 AI 16 012', 'R500 AI 08 061', 'R500 AI 08 031',
                  'R500 AO 08 011', 'R500 DA 03 011', 'R500 CH 01 011', 'R500 CH 02 012', 'R500 CH 02 033',
                  'R500 ST 00 001', 'R500 ST 01 013', 'R500 ST 01 023', 'R400 CU 00 071',
                  'R050 CU 00 051', 'R050 PP 00 011', 'R050 DI 16 011', 'R050 DO 16 011', 'R050 DO 08 021',
                  'R050 AI 08 011', 'R050 AI 04 131', 'R050 AO 02 031', 'R050 DA 01 011', 'R050 ST 00 011',
                  'R200 CU 00 011', 'R200 PP 00 011', 'R200 DI 16 011', 'R200 DI 08 011',
                  'R200 DO 16 011', 'R200 DO 08 011', 'R200 DO 08 021', 'R200 AI 08 011',
                  'R200 AI 04 031', 'R200 AO 04 011', 'R200 AO 02 011', 'R200 DA 01 011'):
        assert ('r', req_r) in bs_set, f'Regul wizard SKU missing in ITEMS: {req_r}'
    for req_b in ('K2.CPU.00.00.00', 'K2.TM.03.02.00', 'K2.DI.00.16.00', 'K2.DO.00.16.00', 'ATB.DO.16.20.01',
                  'K2.AI.00.08.01', 'K2.AO.00.08.00', 'K2.FM.00.08.00',
                  'K3.CPU.10.00.00', 'K3.CPU.11.00.00', 'K3.CPU.11.00.00 (ПАЗ)',
                  'K3.TM.11.00.00', 'K3.TM.12.00.00', 'K3.TM.12.00.00 (ПАЗ)',
                  'K3.DI.12.32.00', 'K3.DI.10.16.00', 'K3.DI.10.16.00 (ПАЗ)',
                  'K3.DO.11.32.00', 'K3.DO.10.16.00', 'K3.DO.20.16.00 (ПАЗ)',
                  'K3.AI.14.16.00', 'K3.AI.12.08.00', 'K3.AI.10.08.00', 'K3.AI.10.08.00 (ПАЗ)', 'K3.AI.13.08.00',
                  'K3.AO.11.08.00', 'K3.AO.10.04.00 (ПАЗ)', 'K3.FM.12.08.00'):
        assert ('b', req_b) in bs_set, f'ABAK wizard SKU missing in ITEMS: {req_b}'

    for req_g in ('SMH4', 'FMR-1021-10-4', 'FMR-1010-10-4', 'FMR-3422-10-4', 'FMR-3022-10-4', 'FMR-2222-10-4', 'FMR-3030-10-4'):
        assert ('g', req_g) in bs_set, f'Segnetics wizard SKU missing in ITEMS: {req_g}'
    oni_plc = ON.plc_wizard_data()
    if oni_plc.get('cpu'):
        assert ('m', oni_plc['cpu']['s']) in bs_set, f'ONI CPU missing: {oni_plc["cpu"]}'
    for rec in oni_plc.get('io', []):
        assert ('m', rec['s']) in bs_set, f'ONI IO missing: {rec}'
    wb_plc = WB.plc_wizard_data()
    for k, v in wb_plc.items():
        if isinstance(v, dict):
            assert ('w', v['s']) in bs_set, f'WB wizard SKU missing: {k} {v}'
        elif isinstance(v, list):
            for rec in v:
                assert ('w', rec['s']) in bs_set, f'WB wizard SKU missing: {k} {rec}'

    git_rev = _git_short_rev()
    ver_meta = dict(
        version=APP_VERSION,
        date=APP_DATE,
        commit=git_rev,
        repo=GH_REPO,
        branch=GH_BRANCH,
        changelog=CHANGELOG,
    )
    core = dict(cats=CATS, items=packed_items, acc=packed_acc, prof=PROF, date=APP_DATE, urls=urls, fmsgs=fmsgs,
                plc=plc_data, oni_plc=oni_plc, wb_plc=wb_plc, ver=ver_meta)
    specs = dict(k=KF.specs(), e=EM.specs())
    core_raw = json.dumps(core, ensure_ascii=False, separators=(',', ':')).encode('utf-8')
    specs_raw = json.dumps(specs, ensure_ascii=False, separators=(',', ':')).encode('utf-8')
    core_b64 = base64.b64encode(gzip.compress(core_raw, compresslevel=9)).decode('ascii')
    specs_b64 = base64.b64encode(gzip.compress(specs_raw, compresslevel=9)).decode('ascii')

    html = open(TPL, encoding='utf-8').read()
    assert html.count('/*__DATA_GZ__*/') == 1, 'template.html must contain /*__DATA_GZ__*/'
    assert html.count('/*__SPECS_GZ__*/') == 1, 'template.html must contain /*__SPECS_GZ__*/'
    assert html.count('/*__SEAL_JSON__*/') == 1, 'template.html must contain /*__SEAL_JSON__*/'
    assert html.count('<script id="app-code">') == 1, 'template.html must contain <script id="app-code">'

    # Удаляем комментарии CSS в собранном файле (исходник template.html не трогаем)
    html = re.sub(
        r'(<style>)(.*?)(</style>)',
        lambda m: m.group(1) + re.sub(r'/\*.*?\*/', '', m.group(2), flags=re.S) + m.group(3),
        html,
        count=1,
        flags=re.S,
    )

    # Упаковка JS-кода приложения в gzip+base64 (#app-gz) + Pre-boot SHA-256 Gate (#app-boot)
    m_code = re.search(r'<script id="app-code">(.*?)</script>', html, re.S)
    assert m_code is not None, 'app-code script block not found'
    app_js = m_code.group(1)
    app_b64 = base64.b64encode(gzip.compress(app_js.encode('utf-8'), compresslevel=9)).decode('ascii')

    data_sha = hashlib.sha256(core_b64.encode('utf-8')).hexdigest()
    code_sha = hashlib.sha256(app_b64.encode('utf-8')).hexdigest()

    owner_file = os.path.abspath(os.path.join(os.path.dirname(OUT), '..', '.konfig_owner.json'))
    owner_name = 'Alchimon-Code'
    locked = False
    salt_hex = ''
    pass_hash = ''
    iters = 120000
    env_pwd = os.environ.get('KONFIG_OWNER_PASS') or ''
    if os.path.exists(owner_file):
        oc = json.load(open(owner_file, encoding='utf-8'))
        owner_name = oc.get('owner') or owner_name
        salt_hex = oc.get('salt') or ''
        pass_hash = oc.get('pass_hash') or ''
        iters = int(oc.get('iterations') or 120000)
        locked = bool(salt_hex and pass_hash)
    elif env_pwd:
        salt_hex = secrets.token_hex(16)
        pass_hash = hashlib.pbkdf2_hmac('sha256', env_pwd.encode('utf-8'), bytes.fromhex(salt_hex), iters).hex()
        locked = True

    seal_mac = hashlib.sha256(f'{data_sha}|{code_sha}|{pass_hash}|{owner_name}'.encode('utf-8')).hexdigest()
    seal = dict(
        v=APP_VERSION,
        owner=owner_name,
        data_sha=data_sha,
        code_sha=code_sha,
        seal_mac=seal_mac,
        locked=locked,
        salt=salt_hex,
        pass_hash=pass_hash,
        iterations=iters,
    )
    seal_json = json.dumps(seal, ensure_ascii=False, separators=(',', ':'))

    app_boot_js = r'''
(async function(){
  'use strict';
  const b64=s=>typeof Uint8Array.fromBase64==='function'?Uint8Array.fromBase64(s):(()=>{const n=atob(s),u=new Uint8Array(n.length);for(let i=0;i<n.length;i++)u[i]=n.charCodeAt(i);return u;})();
  const hex=buf=>[...new Uint8Array(buf)].map(b=>b.toString(16).padStart(2,'0')).join('');
  const sha=async s=>(window.crypto&&crypto.subtle)?hex(await crypto.subtle.digest('SHA-256',new TextEncoder().encode(s))):null;
  const pbkdf2=async(p,salt,it)=>{const sb=new Uint8Array(salt.match(/.{1,2}/g).map(h=>parseInt(h,16)));const k=await crypto.subtle.importKey('raw',new TextEncoder().encode(p),'PBKDF2',false,['deriveBits']);return hex(await crypto.subtle.deriveBits({name:'PBKDF2',salt:sb,iterations:it||120000,hash:'SHA-256'},k,256));};
  const launch=async()=>{const raw=(document.getElementById('app-gz')||{}).textContent.trim();const st=new Blob([b64(raw)]).stream().pipeThrough(new DecompressionStream('gzip'));const js=await new Response(st).text();const sc=document.createElement('script');sc.textContent=js;document.body.appendChild(sc);};
  const seal=JSON.parse((document.getElementById('seal-meta')||{}).textContent||'{}');
  const dRaw=(document.getElementById('data-gz')||{}).textContent.trim();
  const cRaw=(document.getElementById('app-gz')||{}).textContent.trim();
  let dSha=null,cSha=null,mSha=null;
  try{const [a,b]=await Promise.all([sha(dRaw),sha(cRaw)]);dSha=a;cSha=b;mSha=await sha(`${dSha}|${cSha}|${seal.pass_hash||''}|${seal.owner||''}`);}catch(e){}
  const dataOk=!dSha||dSha===seal.data_sha;
  const codeOk=!cSha||cSha===seal.code_sha;
  const macOk=!mSha||!seal.seal_mac||mSha===seal.seal_mac;
  const ok=dataOk&&codeOk&&macOk;
  window.__SEAL_CHECK__={checked:!!(dSha&&cSha),ok,dataOk,codeOk,macOk,dataSha:dSha||'',codeSha:cSha||'',owner:seal.owner||'Alchimon-Code',locked:!!seal.locked};
  if(ok){await launch();return;}
  const g=document.getElementById('tamperGate'),hdr=document.getElementById('hdr'),wr=document.querySelector('.wrap');
  if(hdr)hdr.hidden=true;if(wr)wr.hidden=true;
  if(g){
    g.hidden=false;
    const det=document.getElementById('gateDet');
    if(det)det.textContent=`data: ${dataOk?'OK':'ИЗМЕНЕНА'} · code: ${codeOk?'OK':'ИЗМЕНЁН'} · seal: ${macOk?'OK':'ПОВРЕЖДЕНА'}`;
    const btn=document.getElementById('gateUnlockBtn'),inp=document.getElementById('gatePassIn'),msg=document.getElementById('gateMsg');
    if(!seal.locked){if(inp)inp.hidden=true;if(btn)btn.hidden=true;}
    const go=async()=>{
      const pw=(inp&&inp.value)||'';
      if(!pw){if(msg)msg.textContent='Введите пароль автора.';return;}
      const h=await pbkdf2(pw,seal.salt,seal.iterations);
      if(h===seal.pass_hash){
        window.__OWNER_BYPASS__=true;
        g.hidden=true;if(hdr)hdr.hidden=false;if(wr)wr.hidden=false;
        await launch();
      }else if(msg){msg.textContent='Неверный пароль автора. Запуск остаётся заблокирован.';}
    };
    if(btn)btn.onclick=go;
    if(inp)inp.onkeydown=e=>{if(e.key==='Enter')go();};
  }
})();
'''.strip()

    packed_tail = (
        f'<script type="text/plain" id="app-gz">{app_b64}</script>\n'
        f'<script id="app-boot">{app_boot_js}</script>'
    )
    html = html[:m_code.start()] + packed_tail + html[m_code.end():]
    html = (html
            .replace('/*__DATA_GZ__*/', core_b64)
            .replace('/*__SPECS_GZ__*/', specs_b64)
            .replace('/*__SEAL_JSON__*/', seal_json))
    html_bytes = html.encode('utf-8')
    file_sha256 = hashlib.sha256(html_bytes).hexdigest()
    try:
        open(OUT, 'wb').write(html_bytes)
    except PermissionError:
        print('ОШИБКА: файл konfigurator.html защищён от записи (Read-Only / NTFS). '
              'Выполните: py -3 configurator/protect_build.py --unlock-ntfs', file=sys.stderr)
        sys.exit(2)

    # Файл метаданных версии для онлайн-проверки обновлений и целостности с GitHub
    ver_path = os.path.join(os.path.dirname(OUT), 'version.json')
    ver_json = dict(
        version=APP_VERSION,
        date=APP_DATE,
        commit=git_rev,
        owner=owner_name,
        locked=locked,
        packed=True,
        file_sha256=file_sha256,
        data_sha=data_sha,
        code_sha=code_sha,
        seal_mac=seal_mac,
        items=len(ITEMS),
        acc=len(ACC),
        prof=len(PROF),
        brands=42,
        size_mb=round(len(html_bytes) / 1e6, 2),
        repo=GH_REPO,
        branch=GH_BRANCH,
        download_url=f'https://raw.githubusercontent.com/{GH_REPO}/{GH_BRANCH}/configurator/konfigurator.html',
        changelog=CHANGELOG[:4],
    )
    open(ver_path, 'w', encoding='utf-8').write(json.dumps(ver_json, ensure_ascii=False, indent=2) + '\n')
    print(f'записан {ver_path} (v{APP_VERSION}, rev={git_rev}, locked={locked}, packed=True, sha256={file_sha256[:16]}…)')
    c = collections.Counter((i['b'], i['c']) for i in ITEMS)
    print('по брендам и категориям (всего пар):', len(c))
    print(f'позиций {len(ITEMS)}, аксессуаров {len(ACC)}, профилей {len(PROF)}')
    print(f'core raw {len(core_raw)/1e6:.2f} MB → gz+b64 {len(core_b64)/1e6:.2f} MB | '
          f'app raw {len(app_js.encode("utf-8"))/1e3:.0f} KB → gz+b64 {len(app_b64)/1e3:.0f} KB | '
          f'specs raw {len(specs_raw)/1e6:.2f} MB → gz+b64 {len(specs_b64)/1e6:.2f} MB | '
          f'итоговый HTML {len(html.encode("utf-8"))/1e6:.2f} MB')


if __name__ == '__main__':
    main()
