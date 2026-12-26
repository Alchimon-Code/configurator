use crate::catalog::Catalog;
use crate::models::{CompanionGroup, CompanionItem, ExportRow, Item};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct HintFix {
    pub item: Item,
    pub qty: u32,
    pub label: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SmartHint {
    pub id: String,
    pub severity: &'static str, // "err" | "warn" | "info"
    pub trigger_skus: Vec<String>,
    pub title: String,
    pub why: String,
    pub fixes: Vec<HintFix>,
}

fn push_opt(out: &mut Vec<CompanionItem>, it: Option<&Item>, rec_qty: u32, role: impl Into<String>) {
    if let Some(x) = it {
        if !out.iter().any(|c| c.item.b == x.b && c.item.s == x.s) {
            out.push(CompanionItem {
                item: x.clone(),
                rec_qty: rec_qty.max(1),
                role: role.into(),
            });
        }
    }
}

fn pick_term_by_cs<'a>(cat: &'a Catalog, cs: f64, prefer_b: &str) -> Option<&'a Item> {
    let cats = ["cw_term", "st_term", "kl_term", "dg_term", "mt_term"];
    cats.iter()
        .flat_map(|c| cat.cat_slice(c).iter().map(|&i| &cat.items[i]))
        .find(|x| {
            x.b == prefer_b
                && x.attr_str("group").as_deref() == Some("Проходная")
                && x.attr_str("color").as_deref() == Some("Серый")
                && x.attr_f64("cs").map(|v| (v - cs).abs() < 0.3).unwrap_or(false)
        })
        .or_else(|| {
            cats.iter()
                .flat_map(|c| cat.cat_slice(c).iter().map(|&i| &cat.items[i]))
                .find(|x| {
                    x.attr_str("group").as_deref() == Some("Проходная")
                        && x.attr_f64("cs").map(|v| (v - cs).abs() < 0.3).unwrap_or(false)
                })
        })
}

fn term_cs_for_current(cur: f64) -> f64 {
    if cur <= 20.0 {
        2.5
    } else if cur <= 32.0 {
        4.0
    } else if cur <= 40.0 {
        6.0
    } else if cur <= 63.0 {
        10.0
    } else if cur <= 80.0 {
        16.0
    } else {
        35.0
    }
}

fn find_kw<'a>(cat: &'a Catalog, cats: &[&str], kws: &[&str]) -> Option<&'a Item> {
    cats.iter()
        .flat_map(|c| cat.cat_slice(c).iter().map(|&i| &cat.items[i]))
        .find(|x| {
            let nl = x.n.to_lowercase();
            x.p.is_some()
                && !x.st.as_deref().unwrap_or("").to_lowercase().contains("снят")
                && kws.iter().all(|k| nl.contains(k))
        })
        .or_else(|| {
            cats.iter()
                .flat_map(|c| cat.cat_slice(c).iter().map(|&i| &cat.items[i]))
                .find(|x| {
                    let nl = x.n.to_lowercase();
                    kws.iter().all(|k| nl.contains(k))
                })
        })
}

fn push_group(groups: &mut Vec<CompanionGroup>, title: &str, reason: &str, items: Vec<CompanionItem>) {
    if !items.is_empty() {
        groups.push(CompanionGroup {
            title: title.to_string(),
            reason: reason.to_string(),
            items,
        });
    }
}

/// Универсальный подбор сопутствующих аксессуаров и обвязки для ЛЮБОЙ позиции каталога.
pub fn recommend_companions(cat: &Catalog, item: &Item) -> Vec<CompanionGroup> {
    let mut groups = Vec::new();
    let c = item.c.as_str();
    let nl = item.n.to_lowercase();
    let cur = item.attr_f64("cur").unwrap_or(16.0);

    // 1. Твердотельные реле ТТР
    if c == "kp_ssr" && (nl.contains("твердотельн") || nl.contains("ттр")) {
        let mut list = Vec::new();
        let is_3p = nl.contains("3ф");
        let hs = if is_3p || cur >= 60.0 { "РТР061" } else { "РТР060" };
        push_opt(&mut list, cat.find_bs("kp", hs), 1, "Радиатор охлаждения");
        push_opt(&mut list, cat.find_bs("kp", "КПТ-8-17Г"), 1, "Термопаста");
        push_opt(&mut list, cat.find_bs("kp", "РД-2"), 1, "Крепление на DIN-рейку");
        push_opt(
            &mut list,
            cat.find_bs("kp", if is_3p { "ВР-680В" } else { "ВР-470В" }),
            if is_3p { 3 } else { 1 },
            "Варисторная защита",
        );
        push_group(
            &mut groups,
            "Обязательная обвязка ТТР",
            "При токе > 5 А без радиатора и термопасты КПТ-8 твердотельное реле перегревается и выходит из строя.",
            list,
        );
        return groups;
    }

    // 2. Модульные автоматы, УЗО, АВДТ
    if matches!(c, "mcb" | "uzo" | "avdt" | "k_din" | "sd_break" | "sd_uzo" | "i_modul" | "wk_mod" | "se_mod") {
        let cs = term_cs_for_current(cur);
        let mut list = Vec::new();
        push_opt(&mut list, pick_term_by_cs(cat, cs, "cw"), 2, format!("Клемма {cs} мм²"));
        push_opt(&mut list, cat.find_bs("cw", "CA702"), 2, "Концевые стопоры DIN");
        push_opt(&mut list, find_kw(cat, &["swacc", "i_modul", "k_din"], &["шин", "гребен"]), 1, "Шина соединительная PIN");
        push_opt(&mut list, find_kw(cat, &["swacc", "k_din", "i_modul"], &["контакт", "доп"]), 1, "Доп. контакт состояния");
        push_opt(&mut list, find_kw(cat, &["c_lug"], &["ншви"]), 4, "Наконечники НШВИ");
        push_group(
            &mut groups,
            "Рекомендуемые аксессуары и обвязка",
            &format!("Для подключения линии {cur:.0} А рекомендуется клемма {cs} мм², наконечники НШВИ и гребенчатая шина."),
            list,
        );
        return groups;
    }

    // 3. Силовые автоматы MCCB / ACB
    if matches!(c, "mccb" | "acb" | "k_power") {
        let mut list = Vec::new();
        push_opt(&mut list, find_kw(cat, &["swacc", "k_power"], &["независим", "расцеп"]), 1, "Независимый расцепитель");
        push_opt(&mut list, find_kw(cat, &["swacc", "k_power"], &["контакт", "авар"]), 1, "Аварийный / доп. контакт");
        push_opt(&mut list, find_kw(cat, &["c_lug"], &["тмл"]), 6, "Наконечники ТМЛ");
        push_group(
            &mut groups,
            "Аксессуары силового автомата",
            "Обычно комплектуются аварийным контактом, независимым расцепителем и наконечниками ТМЛ для силового кабеля.",
            list,
        );
        return groups;
    }

    // 4. Контакторы
    if matches!(c, "km" | "k_ctrl" | "sd_ctrl") {
        let mut list = Vec::new();
        let tr = ["relay", "k_rel"]
            .iter()
            .flat_map(|cid| cat.cat_slice(cid).iter().map(|&i| &cat.items[i]))
            .find(|x| {
                x.attr_f64("rmin").map(|v| v <= cur).unwrap_or(false)
                    && x.attr_f64("rmax").map(|v| v >= cur).unwrap_or(false)
            });
        push_opt(&mut list, tr, 1, "Тепловое реле защиты");
        push_opt(&mut list, find_kw(cat, &["swacc"], &["доп", "контакт"]), 1, "Приставка доп. контактов");
        push_opt(&mut list, pick_term_by_cs(cat, term_cs_for_current(cur), "st"), 3, "Силовые клеммы");
        push_group(
            &mut groups,
            "Обвязка пускателя / контактора",
            "Для защиты электродвигателя добавьте тепловое реле по рабочему току и блок доп. контактов.",
            list,
        );
        return groups;
    }

    // 5. ПЛК, I/O, ПР, БУЭП, МЗТА Контар
    if matches!(c, "o_plc" | "o_pr" | "o_io" | "r_plc" | "r_io" | "b_plc" | "b_io" | "m_plc" | "mz_plc" | "w_plc" | "w_io" | "g_plc" | "si_plc" | "dl_plc")
        || (c == "td_auto" && nl.contains("буэп"))
    {
        let mut list = Vec::new();
        push_opt(&mut list, cat.find_bs("mw", "HDR-60-24"), 1, "БП =24 В DIN (60 Вт)");
        push_opt(&mut list, cat.find_bs("sl", "ST1101L"), 1, "Онлайн-ИБП Штиль 1 кВА");
        push_opt(&mut list, cat.find_bs("cw", "CTS2.5UN"), 16, "Клеммы сигналов 2.5 мм²");
        push_opt(&mut list, cat.find_bs("cw", "CSFL4U"), 2, "Защита цепей =24В (LED)");
        push_opt(&mut list, cat.find_bs("qt", "QSW-2100-5T-I-DC"), 1, "Пром. Ethernet-коммутатор");
        push_opt(&mut list, find_kw(cat, &["c_ctrl"], &["кипэв"]), 25, "Кабель RS-485 (м)");
        push_group(
            &mut groups,
            "Для запуска ПЛК / блока автоматики",
            "Требуется питание =24 В DC, защита питания (ИБП/ИнСтаб), клеммный ряд и связь (Ethernet / RS-485).",
            list,
        );
        return groups;
    }

    // 6. ПЧ и УПП
    if matches!(c, "v_vfd" | "v_mcd" | "o_drive" | "m_drive" | "iv_drv" | "eh_drv" | "in_drv" | "vs_drv" | "rd_drv" | "si_drv" | "dl_drv") {
        let mut list = Vec::new();
        let kw = item.attr_f64("kw").unwrap_or(2.2);
        let in_a = kw * 1000.0 / (3.0_f64.sqrt() * 380.0 * 0.85 * 0.88);
        let cb = ["mcb", "mccb", "k_din"]
            .iter()
            .flat_map(|cid| cat.cat_slice(cid).iter().map(|&i| &cat.items[i]))
            .find(|x| {
                x.attr_str("poles").as_deref() == Some("3P")
                    && x.attr_f64("cur").map(|v| v >= in_a * 1.25 && v <= in_a * 2.5).unwrap_or(false)
                    && x.p.is_some()
            });
        push_opt(&mut list, cb, 1, "Вводной автомат 3P");
        push_opt(&mut list, cat.find_bs("td", "РНЛ-1"), 1, "Контроль фаз и обрыва");
        push_opt(&mut list, cat.cat_slice("v_opt").first().map(|&i| &cat.items[i]), 1, "Дроссель / фильтр ЭМС");
        push_opt(&mut list, cat.find_bs("t", "MG20-IP68-КВТ").or_else(|| cat.find_bs("mt", "MG20")), 2, "Кабельные вводы IP68");
        push_group(
            &mut groups,
            "Комплект защиты и подключения ПЧ / УПП",
            "Для корректной работы ПЧ/УПП добавьте вводной автомат, реле контроля фаз/обрыва РНЛ-1 и герметичный ввод IP68.",
            list,
        );
        return groups;
    }

    // 7. Блоки питания 24 / 12 / 48 В
    if matches!(c, "mw_din" | "mw_psu" | "psu" | "o_comm" | "ar_psu") {
        let mut list = Vec::new();
        let mcb = cat
            .cat_slice("mcb")
            .iter()
            .map(|&i| &cat.items[i])
            .find(|x| x.attr_str("poles").as_deref() == Some("1P") && x.attr_f64("cur") == Some(6.0) && x.p.is_some());
        push_opt(&mut list, mcb, 1, "Защита первичной цепи ~230В");
        push_opt(&mut list, cat.find_bs("cw", "CTS2.5UN"), 6, "Шина распределения +24В");
        push_opt(&mut list, cat.find_bs("cw", "CTS2.5UNBU"), 6, "Шина распределения 0В");
        push_opt(&mut list, cat.find_bs("cw", "JX2.5/10"), 2, "Перемычки на 10 пол.");
        push_opt(&mut list, cat.find_bs("mw", "DR-UPS40"), 1, "Резервирование DC-UPS");
        push_group(
            &mut groups,
            "Обвязка блока питания",
            "Для распределения +24В / 0В и защиты первичной цепи рекомендуется автомат 1P C6, клеммы с перемычками и при необходимости модуль резервирования.",
            list,
        );
        return groups;
    }

    // 8. Пром. Ethernet-коммутаторы
    if matches!(c, "mx_eth" | "ky_eth" | "qt_eth") {
        let mut list = Vec::new();
        let poe = nl.contains("poe");
        push_opt(
            &mut list,
            cat.find_bs("qt", if poe { "QDR-120-48" } else { "QDR-60-24" })
                .or_else(|| cat.find_bs("mw", "HDR-60-24")),
            1,
            if poe { "БП PoE+ =48 В" } else { "БП DIN =24 В" },
        );
        if nl.contains("sfp") {
            push_opt(&mut list, cat.find_bs("qt", "QFP-1G-LX-10I"), 2, "SFP 1 Гбит/с SM 10 км");
        }
        push_opt(&mut list, cat.find_bs("st", "УЗИП-СТЭЗ-24DC"), 1, "Защита питания =24В");
        push_group(
            &mut groups,
            "Подключение промышленного коммутатора",
            "Убедитесь, что в спецификации есть БП постоянного тока и оптические SFP-трансиверы (для портов SFP).",
            list,
        );
        return groups;
    }

    // 9. Реле промежуточные / интерфейсные
    if matches!(c, "relay" | "sh_rel" | "st_rel" | "fn_rel" | "k_rel" | "z_relay" | "j_auto" | "nv_rel")
        || (c == "td_auto" && nl.contains("реле rl"))
    {
        let mut list = Vec::new();
        if c == "td_auto" {
            let sock = if nl.contains("rl-4") { "RL-S4" } else if nl.contains("rl-1") { "RL-S1" } else { "RL-S2" };
            push_opt(&mut list, cat.find_bs("td", sock), 1, "Колодка DIN");
            push_opt(&mut list, cat.find_bs("td", "RL-M24"), 1, "Модуль защиты катушки");
        } else if c == "fn_rel" {
            let sock = if item.s.starts_with("55.") { "94.04" } else { "95.05" };
            push_opt(&mut list, cat.find_bs("fn", sock), 1, "Колодка Finder DIN");
            push_opt(&mut list, cat.find_bs("fn", "99.02.9.024.99"), 1, "Модуль LED + диод");
        } else if c == "sh_rel" {
            push_opt(&mut list, cat.cat_slice("sh_acc").first().map(|&i| &cat.items[i]), 1, "Колодка / модуль индикации");
        }
        push_opt(&mut list, cat.find_bs("st", "КНВ 2,5-2"), 4, "Клеммы подключения 2.5 мм²");
        push_group(
            &mut groups,
            "Комплектующие для реле",
            "Добавьте колодку на DIN-рейку и защитный диодный/RC модуль для подавления выбросов при отключении катушки.",
            list,
        );
        return groups;
    }

    // 10. Датчики КИПиА, ИТП и НПК ТЕКО
    if matches!(c, "o_sens" | "el_kip" | "pm_kip" | "vz_kip" | "rm_kip" | "rs_kip" | "m_kip" | "tk_sens" | "eh_kip") {
        let mut list = Vec::new();
        if c == "vz_kip" && (nl.contains("тепловычислител") || item.s.starts_with("ТСРВ")) {
            push_opt(&mut list, cat.find_bs("vz", "ЭРСВ-440Ф-DN50"), 2, "Расходомеры подача/обратка");
            push_opt(&mut list, cat.find_bs("vz", "ВЗЛЕТ-ТПС-Pt100-K2"), 1, "Пара термометров Pt100");
            push_opt(&mut list, cat.find_bs("pm", "РД-2-1.6"), 1, "Реле защиты давления ИТП");
            push_opt(&mut list, cat.find_bs("sl", "IS550"), 1, "Стабилизатор ИнСтаб 550 ВА");
            push_group(
                &mut groups,
                "Комплект узла учёта тепла (УУТЭ / ИТП)",
                "Тепловычислителю ТСРВ необходимы 2 расходомера теплоносителя, подобранная пара Pt100 и стабилизированное питание.",
                list,
            );
            return groups;
        }
        if c == "tk_sens" && nl.contains("namur") {
            push_opt(&mut list, cat.find_bs("tk", "БСД-01"), 1, "Барьер искрозащиты NAMUR");
        } else if c == "tk_sens" && (nl.contains("s4") || nl.contains("m12")) {
            push_opt(&mut list, cat.find_bs("tk", "CS S42-31-2"), 1, "Кабель-разъём M12 2 м");
        }
        if c == "pm_kip" && nl.contains("бзк") {
            push_opt(&mut list, cat.find_bs("sl", "ST1101L"), 1, "Онлайн-ИБП Штиль для котла");
            push_opt(&mut list, cat.find_bs("pm", "РД-2-0.6"), 1, "Реле давления газа/воды");
            push_opt(&mut list, cat.find_bs("pm", "СУ-01-4К"), 1, "Защита от сухого хода");
        }
        push_opt(&mut list, cat.find_bs("cw", "CSFL4U"), 1, "Питание датчика (предохр. + LED)");
        push_opt(&mut list, cat.find_bs("cw", "CDTTU"), 1, "Размыкатель петли 4–20 мА");
        push_opt(&mut list, cat.find_bs("mw", "HDR-60-24"), 1, "БП =24 В DIN");
        push_opt(&mut list, find_kw(cat, &["c_ctrl"], &["кпс"]), 15, "Кабель сигнальный (м)");
        push_group(
            &mut groups,
            "Подключение датчика КИПиА",
            "Для обслуживания цепей датчиков рекомендуется клемма с предохранителем и размыкателем (для NAMUR — барьер БСД-01 / БРИЗ).",
            list,
        );
        return groups;
    }

    // 10b. ИБП и стабилизаторы напряжения (ГК Штиль / ИМПУЛЬС / Бастион)
    if matches!(c, "sl_ups" | "ba_ups" | "im_ups") {
        let mut list = Vec::new();
        if item.s == "ST1101L" {
            push_opt(&mut list, cat.find_bs("sl", "BMT-36-9"), 1, "Батарейный модуль 36 В");
        } else if item.s == "ST1103L" {
            push_opt(&mut list, cat.find_bs("sl", "BMT-96-9"), 1, "Батарейный модуль 96 В");
        }
        let mcb = cat.cat_slice("mcb").iter().map(|&i| &cat.items[i])
            .find(|x| x.attr_str("poles").as_deref() == Some("2P") && x.attr_f64("cur") == Some(16.0) && x.p.is_some());
        push_opt(&mut list, mcb, 1, "Вводной автомат защиты");
        push_opt(&mut list, cat.find_bs("st", "УЗИП-СТЭЗ-AC275-2P"), 1, "УЗИП Тип 2 на ввод");
        push_opt(&mut list, cat.find_bs("t", "НШВИ-2.5-8"), 1, "Наконечники НШВИ КВТ");
        push_group(
            &mut groups,
            "Обвязка и защита ИБП / стабилизатора",
            "Рекомендуется вводной автомат, УЗИП Тип 2 и внешний батарейный модуль (для онлайн-ИБП без встроенных АКБ).",
            list,
        );
        return groups;
    }

    // 10c. Взрывозащищённые шкафы и коробки (ЗАВОД ГОРЭЛТЕХ)
    if c == "gt_ex" && (nl.contains("шкаф") || nl.contains("коробк")) {
        let mut list = Vec::new();
        push_opt(&mut list, cat.find_bs("gt", "ВК-М20-Exd-Б"), 4, "Exd-кабельные вводы M20");
        push_opt(&mut list, cat.find_bs("st", "КНВ 2,5-2"), 12, "Клеммы DIN 2.5 мм²");
        push_opt(&mut list, cat.find_bs("el", "ЭЛЕМЕР-БРИЗ-АИ"), 1, "Барьер искрозащиты БРИЗ");
        push_group(
            &mut groups,
            "Комплектация взрывозащищённого шкафа / коробки",
            "Для сохранения маркировки Ex используйте сертифицированные Ex-вводы ВК и барьеры искрозащиты.",
            list,
        );
        return groups;
    }

    // 10d. Промышленные и офисные LED-светильники (VARTON / Световые Технологии)
    if matches!(c, "vt_led" | "sv_led") {
        let mut list = Vec::new();
        let mcb = cat.cat_slice("mcb").iter().map(|&i| &cat.items[i])
            .find(|x| x.attr_str("poles").as_deref() == Some("1P") && x.attr_f64("cur") == Some(10.0) && x.p.is_some());
        push_opt(&mut list, mcb, 1, "Автомат линии освещения C10");
        push_opt(&mut list, cat.find_bs("t", "PG13.5-IP68-КВТ"), 2, "Кабельные вводы IP68 КВТ");
        push_opt(&mut list, cat.find_bs("wg", "221-413"), 4, "Клеммы подключения 3-пров.");
        push_group(
            &mut groups,
            "Подключение группы освещения",
            "Добавьте автомат защиты C10, герметичные кабельные вводы КВТ и соединительные клеммы.",
            list,
        );
        return groups;
    }

    // 11. Шкафы, корпуса НКУ и микроклимат
    if c == "fn_clim" {
        let mut list = Vec::new();
        if nl.contains("вентилятор") {
            let gr = if item.s.contains("2055") { "7F.02.0.000.2000" } else { "7F.02.0.000.3000" };
            push_opt(&mut list, cat.find_bs("fn", gr), 1, "Выходная решётка IP54");
            push_opt(&mut list, cat.find_bs("fn", "7T.81.0.000.2303"), 1, "Термостат вентиляции NO");
        } else if nl.contains("нагреватель") {
            push_opt(&mut list, cat.find_bs("fn", "7T.81.0.000.2403"), 1, "Термостат обогрева NC");
        }
        push_opt(&mut list, cat.find_bs("cw", "CTS2.5UN"), 4, "Клеммы питания ~230В");
        push_group(
            &mut groups,
            "Обвязка системы микроклимата шкафа",
            "Вентилятору нужна выходная решётка IP54 и термостат NO; нагревателю — термостат NC.",
            list,
        );
        return groups;
    }
    if matches!(c, "p_cab" | "dk_enc" | "sd_cab" | "enc" | "x_cab") {
        let mut list = Vec::new();
        push_opt(&mut list, cat.find_bs("mt", "MG20"), 4, "Кабельные вводы IP68");
        push_opt(&mut list, find_kw(cat, &["u_chan"], &["перфор"]), 2, "Перфокороб (2 м)");
        push_opt(&mut list, cat.find_bs("cw", "CA702"), 4, "Концевые стопоры DIN");
        push_opt(&mut list, cat.find_bs("fn", "7F.50.8.230.2055"), 1, "Фильтр-вентилятор IP54");
        push_opt(&mut list, cat.find_bs("fn", "7T.81.0.000.2303"), 1, "Термостат вентиляции NO");
        push_group(
            &mut groups,
            "Оснащение шкафа НКУ",
            "Для сборки щита понадобятся перфорированные кабель-каналы, кабельные вводы IP68, стопоры и при необходимости охлаждение.",
            list,
        );
        return groups;
    }

    // 12. Клеммы без встроенного профиля (o_term, dk_wire)
    if matches!(c, "o_term" | "dk_wire") && item.k.is_none() {
        let mut list = Vec::new();
        push_opt(&mut list, cat.find_bs("mt", "MTU-P"), 1, "Торцевая заглушка");
        push_opt(&mut list, cat.find_bs("mt", "MTU-BS"), 2, "Концевой стопор DIN");
        push_opt(&mut list, cat.find_bs("mt", "MTU-J2.5-10"), 1, "Перемычка на 10 пол.");
        push_opt(&mut list, cat.find_bs("mt", "MTU-M5"), 1, "Маркировка 100 шт.");
        push_group(
            &mut groups,
            "Комплектующие для клеммного ряда",
            "Не забудьте торцевую заглушку, два концевых стопора на DIN-рейку и перемычки.",
            list,
        );
        return groups;
    }

    // 13. Кабели
    if matches!(c, "c_power" | "c_ctrl" | "i_cable") {
        let mut list = Vec::new();
        let cs = item.attr_f64("cs").unwrap_or(2.5);
        let lug = cat.cat_slice("c_lug").iter().map(|&i| &cat.items[i]).find(|x| {
            let t = x.n.to_lowercase();
            (if cs <= 10.0 { t.contains("ншви") } else { t.contains("тмл") })
                && x.attr_f64("cs").map(|v| (v - cs).abs() < 0.5).unwrap_or(false)
        });
        push_opt(&mut list, lug, 10, "Наконечники (2 конца)");
        push_opt(&mut list, cat.find_bs("mt", "MG20"), 2, "Сальники IP68");
        push_opt(&mut list, find_kw(cat, &["u_pipe"], &["гофр"]), 10, "Гофротруба защитная");
        push_group(
            &mut groups,
            "Оконцевание и прокладка кабеля",
            "Добавьте наконечники по сечению жилы, сальники для ввода в шкаф и защитную гофротрубу.",
            list,
        );
    }

    groups
}

/// Умный ассистент зависимостей спецификации (live co-pilot).
pub fn analyze_spec_hints(cat: &Catalog, rows: &[ExportRow]) -> Vec<SmartHint> {
    if rows.is_empty() {
        return Vec::new();
    }
    let mut hints = Vec::new();

    let mut term_triggers: Vec<(String, String)> = Vec::new(); // (brand, sku)
    let mut has_endplate = false;
    let mut has_endstop = false;
    let mut fuse_terms: Vec<String> = Vec::new();
    let mut has_fuse_cart = false;
    let mut ssr_triggers: Vec<(String, f64, bool)> = Vec::new();
    let mut has_heatsink = false;
    let mut has_paste = false;
    let mut has_varistor = false;
    let mut relay_td: Vec<String> = Vec::new();
    let mut has_rl_sock = false;
    let mut relay_kp: Vec<String> = Vec::new();
    let mut has_pyf_sock = false;
    let mut has_buep1 = false;
    let mut has_buep_ext = false;
    let mut vfd_skus: Vec<String> = Vec::new();
    let mut has_rnl = false;
    let mut has_cb3p = false;
    let mut km_skus: Vec<String> = Vec::new();
    let mut has_thermal = false;
    let mut plc_skus: Vec<String> = Vec::new();
    let mut eth_plc_count = 0usize;
    let mut has_psu24 = false;
    let mut has_switch = false;
    let mut sfp_switches: Vec<String> = Vec::new();
    let mut has_sfp = false;
    let mut cab_skus: Vec<String> = Vec::new();
    let mut has_gland = false;
    let mut has_duct = false;
    let mut has_fan = false;
    let mut est_heat_w = 0.0_f64;
    let mut load_24v_w = 0.0_f64;
    let mut psu_24v_cap_w = 0.0_f64;
    let mut max_cb_a = 0.0_f64;
    let mut has_small_power_cable = false;
    let mut relay_fn: Vec<String> = Vec::new();
    let mut has_fn_sock = false;
    let mut heat_skus: Vec<String> = Vec::new();
    let mut has_rcd30 = false;
    let mut has_thermo = false;
    let mut ex_sens_skus: Vec<String> = Vec::new();
    let mut has_exi_barrier = false;
    // Новые счётчики Co-Pilot v1.4.0 (правила 16–18)
    let mut has_ups_or_stab = false;
    let mut boiler_skus: Vec<String> = Vec::new();
    let mut power_cb_cable_skus: Vec<String> = Vec::new();
    let mut has_lugs = false;
    let mut itp_hvac_skus: Vec<String> = Vec::new();
    let mut has_heat_meter = false;
    let mut has_itp_safety = false;

    for r in rows {
        let q_f = r.q.max(1.0);
        let nl = r.n.to_lowercase();
        let sl = r.s.to_lowercase();
        let db = cat.find_bs(&r.b, &r.s);
        let c = db.map(|x| x.c.as_str()).unwrap_or("");
        let grp = db.and_then(|x| x.attr_str("group")).unwrap_or_default().to_lowercase();

        // Определяем аксессуары клемм
        if nl.contains("торцевая крышка") || nl.contains("торцевая заглушка") || nl.contains("концевая крышка")
            || sl.starts_with("ep") || sl.starts_with("mtu-p") || sl.starts_with("d-ds") || sl.starts_with("d-ws")
            || matches!(r.s.as_str(), "444120" | "444160" | "446109" | "446110" | "445000" | "11000015" | "11000065" | "11000085" | "11100005" | "12000015" | "13000015" | "3047028" | "3030417" | "2002-1291" | "2004-1291" | "1050000000")
        {
            has_endplate = true;
        }
        if nl.contains("концевой стопор") || nl.contains("концевой фиксатор") || nl.contains("ограничитель на din")
            || matches!(r.s.as_str(), "CA702" | "CA802" | "CA103" | "15100000" | "495049" | "495089" | "11060000127" | "MTU-BS" | "3022276" | "249-116" | "0383560000")
        {
            has_endstop = true;
        }

        // Сами клеммные блоки
        let is_term_acc = grp.contains("крыш") || grp.contains("стопор") || grp.contains("перемыч") || grp.contains("маркир") || grp.contains("ввод") || grp.contains("кнопк") || grp.contains("строител");
        if (matches!(c, "cw_term" | "st_term" | "kl_term" | "dg_term" | "mt_term" | "px_term" | "wg_term" | "wm_term" | "o_term") && !is_term_acc)
            || (nl.contains("клемма ") && !nl.contains("крышка") && !nl.contains("стопор") && !nl.contains("заглушка") && !nl.contains("рычажков"))
        {
            term_triggers.push((r.b.clone(), r.s.clone()));
            if nl.contains("предохранител") || matches!(r.s.as_str(), "CF4U" | "CSFL4U" | "CSFL4U220" | "MTU-4F" | "MTU-4F24" | "MTU-4F220" | "354100" | "354120" | "КНВ 4-П" | "КНВ 4-П24" | "DS4-F" | "DS4-F24" | "3046032" | "2002-1611" | "1011000000") {
                fuse_terms.push(r.s.clone());
            }
        }
        if nl.contains("плавкая вставка") || sl.contains("пб-5х20") {
            has_fuse_cart = true;
        }

        // ТТР и аксессуары
        if nl.contains("твердотельн") || (c == "kp_ssr" && (sl.starts_with("hd-") || sl.starts_with("ht-") || sl.starts_with("md-"))) {
            let cur = db.and_then(|x| x.attr_f64("cur")).unwrap_or(25.0);
            let is_3p = nl.contains("3ф") || sl.starts_with("ht-");
            ssr_triggers.push((r.s.clone(), cur, is_3p));
            est_heat_w += cur * (if is_3p { 2.4 } else { 1.1 }) * q_f;
        }
        if nl.contains("радиатор") || sl.starts_with("ртр") { has_heatsink = true; }
        if nl.contains("термопаст") || sl.contains("кпт-8") { has_paste = true; }
        if nl.contains("варистор") || sl.starts_with("вр-") { has_varistor = true; }

        // Колодки реле (ТДС, KIPPRIBOR, Finder)
        if r.b == "td" && sl.starts_with("rl-") && !sl.starts_with("rl-s") && !sl.starts_with("rl-m") {
            relay_td.push(r.s.clone());
        }
        if sl.starts_with("rl-s") { has_rl_sock = true; }
        if r.b == "kp" && sl.starts_with("rp-403") {
            relay_kp.push(r.s.clone());
        }
        if sl == "pyf-04be" { has_pyf_sock = true; }
        if r.b == "fn" && (r.s.starts_with("40.") || r.s.starts_with("55.")) {
            relay_fn.push(r.s.clone());
        }
        if r.b == "fn" && (r.s == "95.05" || r.s == "94.04") { has_fn_sock = true; }
        if matches!(c, "relay" | "sh_rel" | "st_rel" | "fn_rel") && (nl.contains("24v dc") || nl.contains("24в dc")) {
            load_24v_w += 1.2 * q_f;
        }

        // БУЭП
        if sl == "буэп-1" { has_buep1 = true; }
        if sl.contains("буэп-бкк") || sl.contains("amb-l") { has_buep_ext = true; }

        // ПЧ / УПП
        if matches!(c, "v_vfd" | "v_mcd" | "o_drive" | "m_drive" | "iv_drv" | "eh_drv" | "in_drv" | "vs_drv" | "rd_drv" | "si_drv" | "dl_drv") || nl.contains("преобразователь частоты") || nl.contains("пчв") {
            vfd_skus.push(r.s.clone());
            let kw = db.and_then(|x| x.attr_f64("kw")).unwrap_or(2.2);
            est_heat_w += kw * 35.0 * q_f;
        }
        if sl.contains("рнл-1") { has_rnl = true; }
        if matches!(c, "mcb" | "mccb" | "acb" | "k_din" | "k_power" | "kn_pwr" | "hy_pwr" | "sd_break" | "i_modul" | "tdm_mod" | "ab_mod" | "lg_mod" | "ea_mod") {
            power_cb_cable_skus.push(r.s.clone());
            let cur = db.and_then(|x| x.attr_f64("cur")).unwrap_or(0.0);
            if cur > max_cb_a { max_cb_a = cur; }
            if db.and_then(|x| x.attr_str("poles")).as_deref() == Some("3P") {
                has_cb3p = true;
            }
        }
        if matches!(c, "c_power" | "c_ctrl" | "sp_cab" | "i_cable") {
            power_cb_cable_skus.push(r.s.clone());
            if matches!(c, "c_power" | "i_cable") && db.and_then(|x| x.attr_f64("cs")).map(|v| v <= 1.51).unwrap_or(false) {
                has_small_power_cable = true;
            }
        }

        // Контакторы
        if c == "km" || nl.contains("контактор") {
            km_skus.push(r.s.clone());
            est_heat_w += 4.0 * q_f;
        }
        if nl.contains("тепловое реле") || nl.contains("ртл") || nl.contains("ртн") {
            has_thermal = true;
        }

        // ПЛК / I/O / HMI / Датчики
        if matches!(c, "o_plc" | "o_io" | "o_pr" | "o_hmi" | "wt_hmi" | "r_plc" | "r_io" | "b_plc" | "b_io" | "m_plc" | "m_hmi" | "mz_plc" | "w_plc" | "w_io" | "g_plc" | "si_plc" | "dl_plc")
            || nl.contains("плк") || nl.contains("cpu 12") || nl.contains("мв210") || nl.contains("му210")
        {
            plc_skus.push(r.s.clone());
            let unit_w = if matches!(c, "o_hmi" | "m_hmi" | "wt_hmi") { 12.0 } else if matches!(c, "o_io" | "r_io" | "b_io" | "w_io") { 4.5 } else { 10.0 };
            load_24v_w += unit_w * q_f;
            est_heat_w += unit_w * 0.8 * q_f;
            if nl.contains("210") || nl.contains("eth") || nl.contains("profinet") || nl.contains("s7-") || nl.contains("r500") || nl.contains("k3.") || nl.contains("plc-m") || nl.contains("komega") {
                eth_plc_count += 1;
            }
        }
        if matches!(c, "tk_sens" | "o_sens" | "eh_kip" | "el_kip" | "pm_kip") && !nl.contains("блок питания") {
            load_24v_w += 1.2 * q_f;
        }
        if (matches!(c, "mw_din" | "mw_psu" | "psu" | "o_comm" | "ar_psu") || nl.contains("блок питания") || nl.contains("hdr-") || nl.contains("ndr-") || nl.contains("qdr-"))
            && (nl.contains("24") || sl.contains("-24"))
        {
            has_psu24 = true;
            let w = db
                .and_then(|x| x.attr_f64("watts"))
                .or_else(|| crate::wizards::parse_num_before_units(&r.n, &["Вт", "W"]))
                .or_else(|| {
                    if sl.contains("30-") { Some(30.0) }
                    else if sl.contains("60-") { Some(60.0) }
                    else if sl.contains("100-") { Some(100.0) }
                    else if sl.contains("120-") { Some(120.0) }
                    else if sl.contains("240-") { Some(240.0) }
                    else if sl.contains("480-") { Some(480.0) }
                    else { Some(60.0) }
                })
                .unwrap_or(60.0);
            psu_24v_cap_w += w * q_f;
            est_heat_w += w * 0.14 * q_f;
        }

        // Коммутаторы и SFP
        if matches!(c, "mx_eth" | "ky_eth" | "qt_eth") || nl.contains("коммутатор") || sl.starts_with("qsw-") {
            if !nl.contains("sfp-модуль") && !sl.starts_with("qfp-") && !sl.starts_with("qdr-") {
                has_switch = true;
                load_24v_w += 8.0 * q_f;
                est_heat_w += 7.5 * q_f;
                if nl.contains("sfp") {
                    sfp_switches.push(r.s.clone());
                }
            }
        }
        if nl.contains("sfp-модуль") || sl.starts_with("qfp-") || (nl.contains("sfp") && nl.contains("трансивер")) {
            has_sfp = true;
        }

        // Шкафы и микроклимат
        if matches!(c, "p_cab" | "dk_enc" | "sd_cab" | "enc" | "x_cab") || nl.contains("шкаф ") || nl.contains("корпус щр") {
            cab_skus.push(r.s.clone());
        }
        if c == "fn_clim" && nl.contains("вентилятор") || nl.contains("вентилятор с фильтром") || nl.contains("фильтр-вентилятор") {
            has_fan = true;
        }
        if nl.contains("сальник") || nl.contains("кабельный ввод") || c == "t_gland" || sl.starts_with("mg") || sl.starts_with("pg") {
            has_gland = true;
        }
        if c == "c_lug" || nl.contains("ншви") || nl.contains("тмл") || nl.contains("гмл") || nl.contains("наконечник") {
            has_lugs = true;
        }
        if matches!(c, "sl_ups" | "ba_ups" | "im_ups" | "dk_ups") || nl.contains("ибп") || nl.contains("стабилизатор") || nl.contains("инстаб") || nl.contains("ups") {
            has_ups_or_stab = true;
        }
        if (c == "pm_kip" && (nl.contains("бзк") || nl.contains("котел") || nl.contains("су-01")))
            || nl.contains("котельн") || nl.contains("горелк")
        {
            boiler_skus.push(r.s.clone());
        }
        if matches!(c, "vz_kip" | "pm_kip" | "mz_plc" | "rm_kip" | "rd_kip")
            || nl.contains("итп") || nl.contains("цтп") || nl.contains("котел") || nl.contains("вентил")
            || nl.contains("приточ") || nl.contains("теплообмен") || nl.contains("тепловычислител")
        {
            itp_hvac_skus.push(r.s.clone());
        }
        if nl.contains("тепловычислител") || sl.contains("тсрв") || nl.contains("расходомер") || sl.starts_with("эрсв") || sl.starts_with("урсв") || sl.starts_with("эм-профи") {
            has_heat_meter = true;
        }
        if (nl.contains("реле") && nl.contains("давлен")) || sl.starts_with("рд-2") || sl.starts_with("рд-016")
            || sl.starts_with("ддм-") || sl.starts_with("аир-") || sl.starts_with("тсп-") || nl.contains("датчик давления")
        {
            has_itp_safety = true;
        }
        if nl.contains("перфор") && (nl.contains("короб") || nl.contains("канал")) {
            has_duct = true;
        }

        // Греющий кабель и УЗО 30 мА / терморегулятор
        if c == "tl_heat" && (nl.contains("кабель") || sl.contains("нтм2") || sl.contains("freezstop")) {
            heat_skus.push(r.s.clone());
        } else if nl.contains("греющий кабель") || nl.contains("саморегулирующ") {
            heat_skus.push(r.s.clone());
        }
        if (matches!(c, "uzo" | "avdt" | "sd_uzo") || nl.contains("узо") || nl.contains("авдт") || nl.contains("дифавтомат"))
            && (db.and_then(|x| x.attr_f64("leak")).map(|v| v <= 35.0).unwrap_or(false) || nl.contains("30ма") || nl.contains("30 ма"))
        {
            has_rcd30 = true;
        }
        if nl.contains("терморегулятор") || nl.contains("ртм-2000") || sl == "2214069" || sl == "тр-510" {
            has_thermo = true;
        }

        // Ex / NAMUR датчики и барьеры искрозащиты
        if c == "ka_exi" || nl.contains("барьер искрозащит") || nl.contains("бриз") {
            has_exi_barrier = true;
        } else if (nl.contains("namur") || nl.contains("exd") || nl.contains("exia") || nl.contains("взрывозащищ"))
            && !matches!(c, "sv_led" | "vt_led" | "gt_ex")
        {
            ex_sens_skus.push(r.s.clone());
        }
    }

    // 1. Клеммные блоки без торцевых крышек / концевых стопоров
    if !term_triggers.is_empty() && (!has_endplate || !has_endstop) {
        let first_b = term_triggers[0].0.as_str();
        let (ep_b, ep_s, es_b, es_s) = match first_b {
            "cw" => ("cw", "EP2.5/4UN", "cw", "CA702"),
            "st" => ("st", "11000015", "st", "15100000"),
            "kl" => ("kl", "444120", "kl", "495049"),
            "dg" => ("dg", "D-DS2.5", "dg", "11060000127"),
            "px" => ("px", "3047028", "px", "3022276"),
            "wg" => ("wg", "2002-1291", "wg", "249-116"),
            "wm" => ("wm", "1050000000", "wm", "0383560000"),
            _ => ("mt", "MTU-P", "mt", "MTU-BS"),
        };
        let mut fixes = Vec::new();
        if !has_endplate {
            if let Some(it) = cat.find_bs(ep_b, ep_s) {
                fixes.push(HintFix { item: it.clone(), qty: 2, label: format!("Крышка {} × 2", it.s) });
            }
        }
        if !has_endstop {
            if let Some(it) = cat.find_bs(es_b, es_s) {
                fixes.push(HintFix { item: it.clone(), qty: 2, label: format!("Стопор {} × 2", it.s) });
            }
        }
        if !fixes.is_empty() {
            hints.push(SmartHint {
                id: "TERM_END_KIT".into(),
                severity: "warn",
                trigger_skus: term_triggers.iter().take(3).map(|(_, s)| s.clone()).collect(),
                title: "К клеммам нужны торцевая крышка и стопоры DIN".into(),
                why: "Без крышки токоведущая сторона последней клеммы остаётся открытой, а без 2 стопоров ряд смещается по DIN-рейке TH35.".into(),
                fixes,
            });
        }
    }

    // 2. Предохранительные клеммы без плавких вставок
    if !fuse_terms.is_empty() && !has_fuse_cart {
        let mut fixes = Vec::new();
        if let Some(it) = cat.find_bs("kp", "ПБ-5Х20-2А") {
            fixes.push(HintFix { item: it.clone(), qty: fuse_terms.len().max(2) as u32, label: format!("Вставка {} × {}", it.s, fuse_terms.len().max(2)) });
        }
        if !fixes.is_empty() {
            hints.push(SmartHint {
                id: "FUSE_TERM_CARTRIDGE".into(),
                severity: "warn",
                trigger_skus: fuse_terms.into_iter().take(3).collect(),
                title: "Добавьте плавкие вставки 5×20 мм".into(),
                why: "Предохранительные клеммы поставляются пустыми — без вставки 5×20 цепь не замкнётся.".into(),
                fixes,
            });
        }
    }

    // 3. ТТР без радиатора / термопасты / варистора
    if !ssr_triggers.is_empty() && (!has_heatsink || !has_paste || !has_varistor) {
        let any_3p = ssr_triggers.iter().any(|(_, cur, p3)| *p3 || *cur >= 60.0);
        let mut fixes = Vec::new();
        if !has_heatsink {
            if let Some(it) = cat.find_bs("kp", if any_3p { "РТР061" } else { "РТР060" }) {
                fixes.push(HintFix { item: it.clone(), qty: ssr_triggers.len() as u32, label: format!("Радиатор {} × {}", it.s, ssr_triggers.len()) });
            }
        }
        if !has_paste {
            if let Some(it) = cat.find_bs("kp", "КПТ-8-17Г") {
                fixes.push(HintFix { item: it.clone(), qty: 1, label: format!("Термопаста {}", it.s) });
            }
        }
        if !has_varistor {
            let vr = if any_3p { "ВР-680В" } else { "ВР-470В" };
            let q = if any_3p { 3 } else { 1 };
            if let Some(it) = cat.find_bs("kp", vr) {
                fixes.push(HintFix { item: it.clone(), qty: q, label: format!("Варистор {} × {q}", it.s) });
            }
        }
        if !fixes.is_empty() {
            hints.push(SmartHint {
                id: "SSR_HEATSINK".into(),
                severity: "err",
                trigger_skus: ssr_triggers.iter().take(3).map(|(s, _, _)| s.clone()).collect(),
                title: "Твердотельному реле нужен радиатор и термопаста".into(),
                why: "При рабочем токе > 5 А симистор ТТР выделяет ~1.2 Вт/А. Без радиатора и КПТ-8 произойдёт тепловой пробой.".into(),
                fixes,
            });
        }
    }

    // 4. Колодки для реле ТДС-Прибор RL и KIPPRIBOR RP
    if !relay_td.is_empty() && !has_rl_sock {
        let mut fixes = Vec::new();
        if let Some(it) = cat.find_bs("td", "RL-S2") {
            fixes.push(HintFix { item: it.clone(), qty: relay_td.len() as u32, label: format!("Колодка {} × {}", it.s, relay_td.len()) });
        }
        if let Some(it) = cat.find_bs("td", "RL-M24") {
            fixes.push(HintFix { item: it.clone(), qty: relay_td.len() as u32, label: format!("Диод {} × {}", it.s, relay_td.len()) });
        }
        if !fixes.is_empty() {
            hints.push(SmartHint {
                id: "RELAY_SOCKET".into(),
                severity: "warn",
                trigger_skus: relay_td.into_iter().take(3).collect(),
                title: "Для реле RL требуется колодка на DIN-рейку".into(),
                why: "Промежуточные реле вставляются в розетку RL-S; для катушек =24 В рекомендуется диодный модуль RL-M24.".into(),
                fixes,
            });
        }
    }
    if !relay_kp.is_empty() && !has_pyf_sock {
        if let Some(it) = cat.find_bs("kp", "PYF-04BE") {
            hints.push(SmartHint {
                id: "RELAY_KP_SOCKET".into(),
                severity: "warn",
                trigger_skus: relay_kp.clone(),
                title: "Добавьте колодку PYF-04BE для реле RP-403".into(),
                why: "Без колодки PYF-04BE реле невозможно закрепить на DIN-рейке TH35.".into(),
                fixes: vec![HintFix { item: it.clone(), qty: relay_kp.len() as u32, label: format!("Колодка {} × {}", it.s, relay_kp.len()) }],
            });
        }
    }
    if !relay_fn.is_empty() && !has_fn_sock {
        let is_55 = relay_fn.iter().any(|s| s.starts_with("55."));
        if let Some(it) = cat.find_bs("fn", if is_55 { "94.04" } else { "95.05" }) {
            hints.push(SmartHint {
                id: "RELAY_FN_SOCKET".into(),
                severity: "warn",
                trigger_skus: relay_fn.iter().take(3).cloned().collect(),
                title: format!("Добавьте DIN-колодку Finder {} для реле", it.s),
                why: "Миниатюрные реле Finder 40/55 устанавливаются на DIN-рейку через колодку 95.05 / 94.04.".into(),
                fixes: vec![HintFix { item: it.clone(), qty: relay_fn.len() as u32, label: format!("Колодка {} × {}", it.s, relay_fn.len()) }],
            });
        }
    }

    // 5. БУЭП-1 без индикатора / блока клапана
    if has_buep1 && !has_buep_ext {
        let mut fixes = Vec::new();
        if let Some(it) = cat.find_bs("td", "AMB-LD-24RG") {
            fixes.push(HintFix { item: it.clone(), qty: 1, label: format!("Индикатор {}", it.s) });
        }
        if let Some(it) = cat.find_bs("td", "БУЭП-БКК") {
            fixes.push(HintFix { item: it.clone(), qty: 1, label: format!("Клапаны {}", it.s) });
        }
        if !fixes.is_empty() {
            hints.push(SmartHint {
                id: "BUEP_EXPANSION".into(),
                severity: "info",
                trigger_skus: vec!["БУЭП-1".into()],
                title: "Дополните блок БУЭП-1 индикацией / контролем клапанов".into(),
                why: "Для наглядной индикации режимов и подключения клапанов дымоудаления удобно добавить AMB-LD-24RG и БУЭП-БКК.".into(),
                fixes,
            });
        }
    }

    // 6. ПЧ / УПП без автомата или РНЛ-1
    if !vfd_skus.is_empty() && (!has_cb3p || !has_rnl) {
        let mut fixes = Vec::new();
        if !has_rnl {
            if let Some(it) = cat.find_bs("td", "РНЛ-1") {
                fixes.push(HintFix { item: it.clone(), qty: 1, label: format!("Реле {}", it.s) });
            }
        }
        if !has_cb3p {
            let cb = cat.cat_slice("mcb").iter().map(|&i| &cat.items[i])
                .find(|x| x.attr_str("poles").as_deref() == Some("3P") && x.attr_f64("cur") == Some(16.0) && x.p.is_some());
            if let Some(it) = cb {
                fixes.push(HintFix { item: it.clone(), qty: 1, label: format!("Автомат 3P {}", it.s) });
            }
        }
        if !fixes.is_empty() {
            hints.push(SmartHint {
                id: "VFD_PROTECTION".into(),
                severity: "warn",
                trigger_skus: vfd_skus.iter().take(2).cloned().collect(),
                title: "Рекомендуется защита ввода и контроль обрыва фаз для ПЧ/УПП".into(),
                why: "Автомат 3P защищает цепи питания, а реле ТДС-Прибор РНЛ-1 контролирует фазы и обрыв линии перед ПЧ/УПП.".into(),
                fixes,
            });
        }
    }

    // 7. Контактор без теплового реле
    if !km_skus.is_empty() && !has_thermal && !has_cb3p {
        if let Some(it) = cat.cat_slice("relay").iter().map(|&i| &cat.items[i]).find(|x| x.n.to_lowercase().contains("тепловое") && x.p.is_some()) {
            hints.push(SmartHint {
                id: "KM_THERMAL".into(),
                severity: "info",
                trigger_skus: km_skus.into_iter().take(2).collect(),
                title: "Для контактора добавьте защиту от перегрузки".into(),
                why: "Контактор не защищает двигатель от перегрузки и КЗ — требуется тепловое реле или автомат защиты двигателя.".into(),
                fixes: vec![HintFix { item: it.clone(), qty: 1, label: format!("Тепл. реле {}", it.s) }],
            });
        }
    }

    // 8. ПЛК / I/O без БП =24 В, клемм или коммутатора
    if !plc_skus.is_empty() && !has_psu24 {
        let need_w = 12.0 + (plc_skus.len() as f64) * 5.0;
        let sku = if need_w <= 48.0 { "HDR-60-24" } else if need_w <= 96.0 { "NDR-120-24" } else { "NDR-240-24" };
        if let Some(it) = cat.find_bs("mw", sku) {
            hints.push(SmartHint {
                id: "PLC_PSU_24V".into(),
                severity: "err",
                trigger_skus: plc_skus.iter().take(2).map(|s| s.clone()).collect(),
                title: "Для ПЛК и модулей I/O нужен блок питания =24 В".into(),
                why: format!("В спецификации {} поз. АСУ ТП (оценка ~{need_w:.0} Вт). Без БП =24 В система не запустится.", plc_skus.len()),
                fixes: vec![HintFix { item: it.clone(), qty: 1, label: format!("БП {} × 1", it.s) }],
            });
        }
    }
    if eth_plc_count >= 3 && !has_switch {
        if let Some(it) = cat.find_bs("qt", "QSW-2100-5T-I-DC") {
            hints.push(SmartHint {
                id: "PLC_SWITCH".into(),
                severity: "warn",
                trigger_skus: plc_skus.iter().take(3).cloned().collect(),
                title: "Добавьте промышленный Ethernet-коммутатор".into(),
                why: format!("В проекте {eth_plc_count} сетевых устройств ПЛК/I/O — для их объединения нужен коммутатор на DIN-рейку."),
                fixes: vec![HintFix { item: it.clone(), qty: 1, label: format!("Коммутатор {}", it.s) }],
            });
        }
    }

    // 9. SFP-коммутатор без SFP-трансиверов
    if !sfp_switches.is_empty() && !has_sfp {
        if let Some(it) = cat.find_bs("qt", "QFP-1G-LX-10I") {
            hints.push(SmartHint {
                id: "SWITCH_SFP".into(),
                severity: "info",
                trigger_skus: sfp_switches,
                title: "У коммутатора есть порты SFP — нужны ли трансиверы?".into(),
                why: "Оптические порты SFP поставляются без трансиверов. Для связи по волокну добавьте QFP-1G-LX-10I.".into(),
                fixes: vec![HintFix { item: it.clone(), qty: 2, label: format!("SFP {} × 2", it.s) }],
            });
        }
    }

    // 10. Шкаф без кабельных вводов и перфокороба
    if !cab_skus.is_empty() && (!has_gland || !has_duct) {
        let mut fixes = Vec::new();
        if !has_gland {
            if let Some(it) = cat.find_bs("mt", "MG20") {
                fixes.push(HintFix { item: it.clone(), qty: 4, label: format!("Вводы {} × 4", it.s) });
            }
        }
        if !has_duct {
            if let Some(it) = find_kw(cat, &["u_chan"], &["перфор"]) {
                fixes.push(HintFix { item: it.clone(), qty: 2, label: format!("Короб {} × 2", it.s) });
            }
        }
        if !fixes.is_empty() {
            hints.push(SmartHint {
                id: "CAB_ACCESSORIES".into(),
                severity: "info",
                trigger_skus: cab_skus,
                title: "Для сборки шкафа добавьте сальники IP68 и перфокороб".into(),
                why: "Кабельные вводы сохраняют степень защиты IP шкафа, а перфокороб обеспечивает аккуратную разводку жгутов.".into(),
                fixes,
            });
        }
    }

    // 11. Баланс мощности БП =24 В DC (перегрузка или отсутствие запаса 25%)
    if has_psu24 && load_24v_w > 0.0 && load_24v_w * 1.25 > psu_24v_cap_w {
        let req_w = (load_24v_w * 1.25).ceil();
        let rec_sku = if req_w <= 60.0 { "HDR-60-24" } else if req_w <= 100.0 { "HDR-100-24" } else if req_w <= 120.0 { "NDR-120-24" } else { "NDR-240-24" };
        let mut fixes = Vec::new();
        if let Some(it) = cat.find_bs("mw", rec_sku) {
            fixes.push(HintFix { item: it.clone(), qty: 1, label: format!("Добавить {}", it.s) });
        }
        hints.push(SmartHint {
            id: "PSU_24V_BUDGET".into(),
            severity: "err",
            trigger_skus: vec![format!("{psu_24v_cap_w:.0} Вт")],
            title: format!("Недостаточная мощность БП =24 В ({psu_24v_cap_w:.0} Вт < {req_w:.0} Вт)"),
            why: format!("Суммарная нагрузка ПЛК/I/O/коммутаторов/реле ~{load_24v_w:.0} Вт; с запасом 25% требуется ≥ {req_w:.0} Вт."),
            fixes,
        });
    }

    // 12. Тепловой баланс шкафа (> 120 Вт тепловыделения без вентиляции)
    if est_heat_w >= 120.0 && !has_fan {
        let high = est_heat_w >= 240.0;
        let mut fixes = Vec::new();
        if let Some(it) = cat.find_bs("fn", if high { "7F.50.8.230.3100" } else { "7F.50.8.230.2055" }) {
            fixes.push(HintFix { item: it.clone(), qty: 1, label: format!("Вентилятор {}", it.s) });
        }
        if let Some(it) = cat.find_bs("fn", if high { "7F.02.0.000.3000" } else { "7F.02.0.000.2000" }) {
            fixes.push(HintFix { item: it.clone(), qty: 1, label: format!("Решётка {}", it.s) });
        }
        if let Some(it) = cat.find_bs("fn", "7T.81.0.000.2303") {
            fixes.push(HintFix { item: it.clone(), qty: 1, label: format!("Термостат NO {}", it.s) });
        }
        if !fixes.is_empty() {
            hints.push(SmartHint {
                id: "CAB_THERMAL_CLIMATE".into(),
                severity: "warn",
                trigger_skus: vec![format!("{est_heat_w:.0} Вт")],
                title: format!("Высокое тепловыделение (~{est_heat_w:.0} Вт) — нужен обдув шкафа"),
                why: "При тепловыделении ≥ 120 Вт (ПЧ, ТТР, мощные БП) внутри закрытого шкафа НКУ нужен фильтр-вентилятор IP54, выходная решётка и термостат NO (+35 °C).".into(),
                fixes,
            });
        }
    }

    // 13. Проверка согласования автомата и кабеля 1.5 мм² (ПУЭ-7 Табл. 1.3.4)
    if max_cb_a >= 25.0 && has_small_power_cable {
        hints.push(SmartHint {
            id: "CB_CABLE_COORD".into(),
            severity: "warn",
            trigger_skus: vec![format!("QF {max_cb_a:.0} А")],
            title: "Проверьте согласование автомата ≥25 А с кабелем 1.5 мм²".into(),
            why: "По ПУЭ-7 Табл. 1.3.4 для меди 1.5 мм² максимальный номинал автомата — 10 А (макс. 16 А). Убедитесь, что кабель 1.5 мм² защищён отдельным автоматом 10 А.".into(),
            fixes: Vec::new(),
        });
    }

    // 14. Греющий кабель без обязательного УЗО 30 мА (ПУЭ-7 / ГОСТ Р МЭК 62395)
    if !heat_skus.is_empty() && (!has_rcd30 || !has_thermo) {
        let mut fixes = Vec::new();
        if !has_rcd30 {
            if let Some(rcd) = cat.items.iter().find(|x| matches!(x.c.as_str(), "uzo" | "sd_uzo") && x.attr_str("poles").as_deref() == Some("2P") && x.attr_f64("leak") == Some(30.0) && x.p.is_some()) {
                fixes.push(HintFix { item: rcd.clone(), qty: 1, label: format!("УЗО 30 мА {}", rcd.s) });
            }
        }
        if !has_thermo {
            if let Some(tr) = cat.find_bs("tl", "2214069") {
                fixes.push(HintFix { item: tr.clone(), qty: 1, label: "Регулятор РТМ-2000".into() });
            }
        }
        if !fixes.is_empty() {
            hints.push(SmartHint {
                id: "HEAT_TRACE_RCD".into(),
                severity: "err",
                trigger_skus: heat_skus.into_iter().take(2).collect(),
                title: "Для греющего кабеля обязательно УЗО 30 мА и терморегулятор".into(),
                why: "По ГОСТ Р МЭК 62395 и ПУЭ-7 каждая линия электрообогрева должна защищаться УЗО 30 мА, а терморегулятор снижает энергопотребление на 40–60%.".into(),
                fixes,
            });
        }
    }

    // 15. Датчики NAMUR / Ex без барьера искрозащиты [Ex ia Ga] IIC
    if !ex_sens_skus.is_empty() && !has_exi_barrier {
        let mut fixes = Vec::new();
        if let Some(b1) = cat.find_bs("ka", "КА5131Ex") {
            fixes.push(HintFix { item: b1.clone(), qty: 1, label: "Барьер AI КА5131Ex".into() });
        }
        if let Some(b2) = cat.find_bs("el", "ЭЛЕМЕР-БРИЗ-ДИ") {
            fixes.push(HintFix { item: b2.clone(), qty: 1, label: "Барьер БРИЗ-ДИ".into() });
        } else if let Some(b2) = cat.find_bs("ka", "КА5241Ex") {
            fixes.push(HintFix { item: b2.clone(), qty: 1, label: "Барьер NAMUR КА5241Ex".into() });
        }
        if !fixes.is_empty() {
            hints.push(SmartHint {
                id: "EXI_BARRIER_SUGGEST".into(),
                severity: "warn",
                trigger_skus: ex_sens_skus.into_iter().take(2).collect(),
                title: "Для датчиков Ex / NAMUR добавьте барьер искрозащиты".into(),
                why: "Цепи из взрывоопасной зоны подключаются к ПЛК через искробезопасный барьер [Ex ia Ga] IIC с гальванической развязкой (КонтрАвт КА5000Ex / ЭЛЕМЕР-БРИЗ).".into(),
                fixes,
            });
        }
    }

    // 16. Рекомендация онлайн-ИБП / стабилизатора ГК «Штиль» для ПЛК, ПЧ и котельной автоматики
    if (!plc_skus.is_empty() || !vfd_skus.is_empty() || !boiler_skus.is_empty()) && !has_ups_or_stab {
        let mut fixes = Vec::new();
        if let Some(ups) = cat.find_bs("sl", "ST1101L") {
            fixes.push(HintFix { item: ups.clone(), qty: 1, label: "Онлайн-ИБП Штиль ST1101L".into() });
        }
        if let Some(bm) = cat.find_bs("sl", "BMT-36-9") {
            fixes.push(HintFix { item: bm.clone(), qty: 1, label: "АКБ модуль BMT-36-9".into() });
        }
        if let Some(stab) = cat.find_bs("sl", "IS1000") {
            fixes.push(HintFix { item: stab.clone(), qty: 1, label: "Стабилизатор ИнСтаб IS1000".into() });
        }
        if !fixes.is_empty() {
            let mut trig: Vec<String> = Vec::new();
            for s in boiler_skus.iter().chain(plc_skus.iter()).chain(vfd_skus.iter()).take(3) {
                trig.push(s.clone());
            }
            hints.push(SmartHint {
                id: "UPS_STAB_SUGGEST".into(),
                severity: if !boiler_skus.is_empty() { "warn" } else { "info" },
                trigger_skus: trig,
                title: "Защитите питание ПЛК / автоматики онлайн-ИБП или ИнСтаб (ГК «Штиль»)".into(),
                why: "Просадки и кратковременные отключения сети ~230 В приводят к сбросу ПЛК, сбою котловой автоматики и потере архивов. Инверторный стабилизатор или онлайн-ИБП с двойным преобразованием обеспечивает чистый синус и резерв.".into(),
                fixes,
            });
        }
    }

    // 17. Наконечники КВТ (НШВИ / ТМЛ) и кабельные вводы PG / MG IP68 при наличии автоматов/кабеля
    if !power_cb_cable_skus.is_empty() && (!has_lugs || !has_gland) {
        let mut fixes = Vec::new();
        if !has_lugs {
            if let Some(nshvi) = cat.find_bs("t", "НШВИ-2.5-8") {
                fixes.push(HintFix { item: nshvi.clone(), qty: 1, label: "НШВИ 2.5-8 (100 шт.) КВТ".into() });
            }
            if max_cb_a >= 40.0 {
                if let Some(tml) = cat.find_bs("t", "ТМЛ-16-8-6") {
                    fixes.push(HintFix { item: tml.clone(), qty: 6, label: "ТМЛ 16-8-6 КВТ × 6".into() });
                }
            }
        }
        if !has_gland {
            if let Some(mg) = cat.find_bs("t", "MG20-IP68-КВТ") {
                fixes.push(HintFix { item: mg.clone(), qty: 4, label: "Вводы MG20 IP68 КВТ × 4".into() });
            }
            if let Some(pg) = cat.find_bs("t", "PG16-IP68-КВТ") {
                fixes.push(HintFix { item: pg.clone(), qty: 4, label: "Вводы PG16 IP68 КВТ × 4".into() });
            }
        }
        if !fixes.is_empty() {
            hints.push(SmartHint {
                id: "KVT_LUGS_GLANDS".into(),
                severity: "info",
                trigger_skus: power_cb_cable_skus.into_iter().take(3).collect(),
                title: "Добавьте наконечники КВТ (НШВИ/ТМЛ) и кабельные вводы PG/MG IP68".into(),
                why: "Многопроволочные жилы в клеммах автоматов требуют опрессовки наконечниками НШВИ/ТМЛ по ПУЭ, а герметичные вводы КВТ PG/MG IP68 защищают ввод кабеля в щит от пыли и влаги.".into(),
                fixes,
            });
        }
    }

    // 18. Узел учёта тепла и датчики безопасности для ИТП / вентиляции / котельной (Взлёт / ПРОМА / ЭЛЕМЕР)
    if !itp_hvac_skus.is_empty() && (!has_heat_meter || !has_itp_safety) {
        let mut fixes = Vec::new();
        if !has_heat_meter {
            if let Some(tsrv) = cat.find_bs("vz", "ТСРВ-043") {
                fixes.push(HintFix { item: tsrv.clone(), qty: 1, label: "Тепловычислитель Взлёт ТСРВ-043".into() });
            }
            if let Some(ersv) = cat.find_bs("vz", "ЭРСВ-440Ф-DN50") {
                fixes.push(HintFix { item: ersv.clone(), qty: 2, label: "Расходомер ЭРСВ-440Ф Ду50 × 2".into() });
            }
        }
        if !has_itp_safety {
            if let Some(rd) = cat.find_bs("pm", "РД-2-1.6") {
                fixes.push(HintFix { item: rd.clone(), qty: 1, label: "Реле давления ПРОМА РД-2".into() });
            }
            if let Some(air) = cat.find_bs("el", "АИР-10H-ДИ-1.6") {
                fixes.push(HintFix { item: air.clone(), qty: 1, label: "Датчик ЭЛЕМЕР АИР-10H".into() });
            }
            if let Some(tsp) = cat.find_bs("el", "ТСП-0193-Pt100-120") {
                fixes.push(HintFix { item: tsp.clone(), qty: 2, label: "Термодатчик ЭЛЕМЕР ТСП × 2".into() });
            }
        }
        if !fixes.is_empty() {
            hints.push(SmartHint {
                id: "ITP_HVAC_METERING".into(),
                severity: "info",
                trigger_skus: itp_hvac_skus.into_iter().take(3).collect(),
                title: "Дополните проект ИТП / HVAC узлом учёта Взлёт и датчиками ПРОМА / ЭЛЕМЕР".into(),
                why: "Для автоматизации ИТП, ЦТП и котельных требуются коммерческий узел учёта тепла (Взлёт ТСРВ + ЭРСВ) и аварийная защита по давлению/температуре (ПРОМА РД-2, ЭЛЕМЕР АИР/ТСП).".into(),
                fixes,
            });
        }
    }

    hints
}
