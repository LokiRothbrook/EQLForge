//! XML color passes: gauge fill tints, pet HP bars, readable labels and the
//! player's own HP / mana / endurance colors.

use crate::build::Builder;
use crate::color::parse_hex;
use crate::img::ops::Rgb;
use crate::xml::{cap, rx};
use anyhow::Result;
use std::collections::{HashMap, HashSet};

pub const HP_RED: Rgb = (200, 40, 40);
pub const MANA: Rgb = (28, 118, 236);
pub const ENDURANCE: Rgb = (228, 138, 22);

const FILL: &str = r"(<FillTint>\s*(?:<Alpha>\d+</Alpha>\s*)?<R>)(\d+)(</R>\s*<G>)(\d+)(</G>\s*<B>)(\d+)(</B>)";

fn tint_map() -> HashMap<Rgb, Rgb> {
    let mut m = HashMap::new();
    let pairs: &[(&[Rgb], Rgb)] = &[
        (&[(150, 0, 0), (220, 0, 0)], HP_RED),
        (&[(0, 100, 200)], MANA),
        (&[(100, 100, 0)], ENDURANCE),
        (&[(220, 150, 0), (230, 160, 0)], (186, 96, 255)),
        (&[(51, 150, 51)], (52, 232, 178)),
        (&[(130, 0, 130), (170, 0, 170)], (255, 76, 236)),
        (&[(200, 0, 200)], (255, 96, 242)),
        (&[(0, 240, 240)], (70, 240, 255)),
        (&[(0, 100, 60)], (44, 210, 150)),
        (&[(214, 85, 0), (176, 64, 0)], (255, 128, 48)),
        (&[(108, 40, 108)], (204, 88, 255)),
        (&[(90, 0, 90)], (176, 64, 228)),
        (&[(250, 0, 250)], (255, 96, 250)),
        (&[(220, 220, 0), (240, 240, 0)], (255, 214, 64)),
    ];
    for (from, to) in pairs {
        for f in *from {
            m.insert(*f, *to);
        }
    }
    m
}

fn each_xml(b: &mut Builder, mut f: impl FnMut(&mut crate::xml::XFile) -> usize) -> usize {
    let mut n = 0;
    for name in b.fs.xml_names() {
        if let Ok(x) = b.fs.xml(&name) {
            n += f(x);
        }
    }
    n
}

fn rgb_of(c: &regex::bytes::Captures) -> Rgb {
    let p = |i| cap(c, i).parse::<u32>().unwrap_or(0).min(255) as u8;
    (p(2), p(4), p(6))
}

fn fill_with(c: &regex::bytes::Captures, to: Rgb) -> String {
    format!("{}{}{}{}{}{}{}", cap(c, 1), to.0, cap(c, 3), to.1, cap(c, 5), to.2, cap(c, 7))
}

/// Neon gauge tints (themed afterwards by the palette pass).
pub fn remap_tints(b: &mut Builder) -> Result<()> {
    let map = tint_map();
    let n = each_xml(b, |x| x.replace_all(FILL, |c| map.get(&rgb_of(c)).map(|to| fill_with(c, *to))));
    b.say(format!("remapped {n} gauge tints"));
    Ok(())
}

/// Pet health bars (the client forces the pet window's color) use the
/// same red as player / target HP everywhere.
pub fn hp_gauge_types(b: &mut Builder) -> Result<()> {
    let types: HashSet<u32> = [16, 17, 18, 19, 20, 21].into_iter().chain(1301..1312).collect();
    let gauge = r#"(<Gauge\s+item\s*=\s*"[^"]+"\s*>)(.*?)(</Gauge>)"#;
    let eq = rx(r"<EQType>(\d+)</EQType>");
    let fill = rx(FILL);
    let n = each_xml(b, |x| {
        x.replace_all(gauge, |c| {
            let body = c.get(2).unwrap().as_bytes();
            let t: u32 = eq.captures(body).map(|e| cap(&e, 1).parse().unwrap_or(0)).unwrap_or(0);
            if !types.contains(&t) || !fill.is_match(body) {
                return None;
            }
            let nb = fill.replacen(body, 1, |fc: &regex::bytes::Captures| crate::xml::to_latin1(&fill_with(fc, HP_RED)));
            Some(format!("{}{}{}", cap(c, 1), crate::xml::latin1(&nb), cap(c, 3)))
        })
    });
    b.say(format!("pet health bars -> HP red ({n} gauges)"));
    Ok(())
}

/// Player HP / mana / endurance numbers in white (the client still turns
/// them green when buffed).
pub fn label_colors(b: &mut Builder) -> Result<()> {
    let labels = [("PW_HPNumbers", (255, 255, 255)), ("PW_MPNumbers", (255, 255, 255)), ("PW_ENNumbers", (255, 255, 255))];
    let tc = rx(r"<TextColor>.*?</TextColor>");
    let font = rx(r"(</Font>)");
    let n = each_xml(b, |x| {
        let nl = x.nl;
        let mut k = 0;
        for (item, (r, g, bb)) in labels {
            let pat = format!(r#"(<Label item\s*=\s*"{}"\s*>)(.*?)(</Label>)"#, regex::escape(item));
            let color = format!("<TextColor>{nl}\t\t\t<R>{r}</R>{nl}\t\t\t<G>{g}</G>{nl}\t\t\t<B>{bb}</B>{nl}\t\t</TextColor>");
            k += x.replace_all(&pat, |c| {
                let body = c.get(2).unwrap().as_bytes();
                let nb = if tc.is_match(body) {
                    tc.replacen(body, 1, regex::bytes::NoExpand(color.as_bytes())).into_owned()
                } else {
                    font.replacen(body, 1, |fc: &regex::bytes::Captures| {
                        let mut v = fc[1].to_vec();
                        v.extend_from_slice(format!("{nl}\t\t{color}").as_bytes());
                        v
                    })
                    .into_owned()
                };
                Some(format!("{}{}{}", cap(c, 1), crate::xml::latin1(&nb), cap(c, 3)))
            });
        }
        k
    });
    b.say(format!("recolored {n} labels"));
    Ok(())
}

/// The player's own HP / mana / endurance colors, set after the palette
/// pass so a picked color is used exactly. `stock` maps the game's own tints.
pub fn user_gauge_colors(b: &mut Builder, stock: bool) -> usize {
    let g = b.recipe.gauges.clone();
    let mut map: HashMap<Rgb, Rgb> = HashMap::new();
    let hp = parse_hex(&g.hp).unwrap_or(HP_RED);
    let mana = parse_hex(&g.mana).unwrap_or(MANA);
    let end = parse_hex(&g.endurance).unwrap_or(ENDURANCE);
    if stock {
        let d = crate::recipe::Gauges::default();
        if g.hp != d.hp {
            map.insert((150, 0, 0), hp);
            map.insert((220, 0, 0), hp);
        }
        if g.mana != d.mana {
            map.insert((0, 100, 200), mana);
        }
        if g.endurance != d.endurance {
            map.insert((100, 100, 0), end);
        }
    } else {
        map.insert(HP_RED, hp);
        map.insert(MANA, mana);
        map.insert(ENDURANCE, end);
    }
    map.retain(|k, v| k != v);
    let mut n = 0;
    if !map.is_empty() {
        n += each_xml(b, |x| x.replace_all(FILL, |c| map.get(&rgb_of(c)).map(|to| fill_with(c, *to))));
    }
    let picks = gauge_picks(&g);
    if !picks.is_empty() {
        n += each_xml(b, |x| tint_types(x, &picks));
    }
    // your own row in the group window (the player window's bar types, so by name)
    if g.group.custom() {
        let [hp, mana, end, _] = group_bar_colors(&b.recipe, [hp, mana, end]);
        if let Ok(x) = b.fs.xml("EQUI_GroupWindow.xml") {
            n += tint_items(x, &[("EF_GWYouHP", hp), ("EF_GWYouMana", mana), ("EF_GWYouEnd", end)]);
        }
    }
    n
}

/// The group window's health, mana, endurance and pet bars as built, given
/// the player window's health, mana and endurance.
pub fn group_bar_colors(r: &crate::recipe::Recipe, player: [Rgb; 3]) -> [Rgb; 4] {
    let gb = &r.gauges.group;
    let follow = [player[0], player[1], player[2], player[0]];
    if !gb.custom() {
        return follow;
    }
    [pick(&gb.hp, follow[0]), pick(&gb.mana, follow[1]), pick(&gb.endurance, follow[2]), pick(&gb.pet, follow[3])]
}

/// Give the gauges named here their own fill color.
fn tint_items(x: &mut crate::xml::XFile, picks: &[(&str, Rgb)]) -> usize {
    let fill = rx(FILL);
    let mut n = 0;
    for (item, to) in picks {
        let pat = format!(r#"(<Gauge\s+item\s*=\s*"{}"\s*>)(.*?)(</Gauge>)"#, regex::escape(item));
        n += x.replace_all(&pat, |c| {
            let body = c.get(2).unwrap().as_bytes();
            if !fill.is_match(body) {
                return None;
            }
            let nb = fill.replacen(body, 1, |fc: &regex::bytes::Captures| crate::xml::to_latin1(&fill_with(fc, *to)));
            Some(format!("{}{}{}", cap(c, 1), crate::xml::latin1(&nb), cap(c, 3)))
        });
    }
    n
}

/// The bars colored by what they are (their EQType) rather than their old color.
fn gauge_picks(g: &crate::recipe::Gauges) -> Vec<(u32, Rgb)> {
    // the target window's bars: the player window's colors, or its own
    let t = &g.target;
    let own = |c: &Option<String>| if t.custom() { c.clone() } else { None };
    let target_casting = own(&t.casting).or_else(|| g.casting.clone());
    [
        (CASTING, &g.casting),
        (EXP, &g.exp),
        (AA, &g.aa),
        (TARGET_CASTING, &target_casting),
        (TARGET_HP, &own(&t.hp)),
        (TARGET_MANA, &own(&t.mana)),
        (TARGET_ENDURANCE, &own(&t.endurance)),
        (TARGET_OF_TARGET, &own(&t.tot)),
    ]
    .into_iter()
    .filter_map(|(t, c)| Some((t, parse_hex(c.as_deref()?)?)))
    .chain(group_picks(g))
    .collect()
}

/// The group window's member bars (one EQType per member), when it has its
/// own colors.
fn group_picks(g: &crate::recipe::Gauges) -> Vec<(u32, Rgb)> {
    let gb = &g.group;
    if !gb.custom() {
        return vec![];
    }
    let hp = parse_hex(&g.hp).unwrap_or(HP_RED);
    let base = [
        (GROUP_HP, pick(&gb.hp, hp)),
        (GROUP_MANA, pick(&gb.mana, parse_hex(&g.mana).unwrap_or(MANA))),
        (GROUP_ENDURANCE, pick(&gb.endurance, parse_hex(&g.endurance).unwrap_or(ENDURANCE))),
        (GROUP_PET, pick(&gb.pet, hp)),
    ];
    base.into_iter().flat_map(|(t0, c)| (0..GROUP_ROWS).map(move |i| (t0 + i, c))).collect()
}

/// The group window's bars: member 1's EQType, one more per member.
const GROUP_HP: u32 = 1001;
const GROUP_MANA: u32 = 1101;
const GROUP_ENDURANCE: u32 = 1201;
const GROUP_PET: u32 = 1301;
const GROUP_ROWS: u32 = 11;

/// What the game calls the casting, experience and AA bars (a gauge's EQType).
const CASTING: u32 = 7;
const EXP: u32 = 4;
const AA: u32 = 5;
/// The target window's bars.
const TARGET_HP: u32 = 6;
const TARGET_MANA: u32 = 186;
const TARGET_CASTING: u32 = 187;
const TARGET_ENDURANCE: u32 = 188;
const TARGET_OF_TARGET: u32 = 27;

/// Give every gauge of these EQTypes its own fill color, in any window.
fn tint_types(x: &mut crate::xml::XFile, picks: &[(u32, Rgb)]) -> usize {
    let eq = rx(r"<EQType>\s*(\d+)\s*</EQType>");
    let fill = rx(FILL);
    x.replace_all(r#"(<Gauge\s+item\s*=\s*"[^"]+"\s*>)(.*?)(</Gauge>)"#, |c| {
        let body = c.get(2).unwrap().as_bytes();
        let t: u32 = cap(&eq.captures(body)?, 1).parse().ok()?;
        let to = picks.iter().find(|p| p.0 == t)?.1;
        if !fill.is_match(body) {
            return None;
        }
        let nb = fill.replacen(body, 1, |fc: &regex::bytes::Captures| crate::xml::to_latin1(&fill_with(fc, to)));
        Some(format!("{}{}{}", cap(c, 1), crate::xml::latin1(&nb), cap(c, 3)))
    })
}

/// The colors the casting, experience, AA and target of target bars get when
/// none is picked: the game's own, or the neon tints with segmented bars,
/// through the palette whenever the build recolors the windows' XML.
pub fn default_bar_colors(r: &crate::recipe::Recipe) -> [Rgb; 4] {
    let mut out: [Rgb; 4] = [(130, 0, 130), (220, 150, 0), (51, 150, 51), (0, 100, 60)];
    let neon = r.look.gauges == "neon";
    if neon {
        let m = tint_map();
        out = out.map(|c| m.get(&c).copied().unwrap_or(c));
    }
    let remap = r.palette.remap();
    if (neon || r.look.text == "neon") && !remap.is_identity() {
        out = out.map(|c| remap.remap_rgb(c, true));
    }
    out
}

fn pick(c: &Option<String>, d: Rgb) -> Rgb {
    c.as_deref().and_then(parse_hex).unwrap_or(d)
}

/// The casting, experience and AA bar colors as built: picked or default.
pub fn bar_colors(r: &crate::recipe::Recipe) -> [Rgb; 3] {
    let d = default_bar_colors(r);
    let g = &r.gauges;
    [pick(&g.casting, d[0]), pick(&g.exp, d[1]), pick(&g.aa, d[2])]
}

/// The target window's health, mana, endurance, target of target and
/// casting bars as built, given the player window's health, mana and
/// endurance as they look.
pub fn target_bar_colors(r: &crate::recipe::Recipe, player: [Rgb; 3]) -> [Rgb; 5] {
    let d = default_bar_colors(r);
    let t = &r.gauges.target;
    let follow = [player[0], player[1], player[2], d[3], bar_colors(r)[0]];
    if !t.custom() {
        return follow;
    }
    [pick(&t.hp, follow[0]), pick(&t.mana, follow[1]), pick(&t.endurance, follow[2]), pick(&t.tot, follow[3]), pick(&t.casting, follow[4])]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picked_bar_colors_follow_the_bar_not_its_old_color() {
        let gauge = |n: &str, t: u32| {
            format!("<Gauge item=\"{n}\"><EQType>{t}</EQType><FillTint><R>9</R><G>9</G><B>9</B></FillTint><LinesFillTint><R>9</R><G>9</G><B>9</B></LinesFillTint></Gauge>")
        };
        let t = format!("<XML>{}{}{}</XML>", gauge("Cast", 7), gauge("Mana", 2), gauge("Exp", 4));
        let mut x = crate::xml::XFile::new("t.xml", t.into_bytes());
        assert_eq!(tint_types(&mut x, &[(CASTING, (1, 2, 3))]), 1);
        let s = x.text();
        assert!(s.contains("<EQType>7</EQType><FillTint><R>1</R><G>2</G><B>3</B></FillTint><LinesFillTint><R>9</R>"));
        assert_eq!(s.matches("<FillTint><R>9</R>").count(), 2);
    }

    #[test]
    fn unpicked_bars_keep_the_games_colors() {
        let mut r = crate::recipe::Recipe::default();
        r.look.gauges = "stock".into();
        r.look.text = "stock".into();
        assert_eq!(bar_colors(&r), [(130, 0, 130), (220, 150, 0), (51, 150, 51)]);
        r.gauges.exp = Some("#102030".into());
        assert_eq!(bar_colors(&r)[1], (16, 32, 48));
    }

    fn built(r: &crate::recipe::Recipe) -> String {
        let gauge = |n: &str, t: u32| format!("<Gauge item=\"{n}\"><EQType>{t}</EQType><FillTint><R>9</R><G>9</G><B>9</B></FillTint></Gauge>");
        let body: String = [("Cast", 7), ("TCast", 187), ("THP", 6), ("TMana", 186), ("TEnd", 188), ("ToT", 27)].iter().map(|(n, t)| gauge(n, *t)).collect();
        let mut x = crate::xml::XFile::new("t.xml", format!("<XML>{body}</XML>").into_bytes());
        tint_types(&mut x, &gauge_picks(&r.gauges));
        x.text()
    }

    #[test]
    fn target_bars_follow_the_player_window_or_use_their_own() {
        let fill = |s: &str, t: u32| s.split(&format!("<EQType>{t}</EQType>")).nth(1).unwrap()[..40].to_string();
        let mut r = crate::recipe::Recipe::default();
        r.gauges.casting = Some("#010203".into());
        let s = built(&r);
        assert!(fill(&s, 187).contains("<R>1</R><G>2</G><B>3</B>"), "{s}");
        assert!(fill(&s, 6).contains("<R>9</R>"));
        // custom colors are only used when chosen
        r.gauges.target.hp = Some("#0a0b0c".into());
        r.gauges.target.casting = Some("#040506".into());
        assert!(fill(&built(&r), 6).contains("<R>9</R>"));
        r.gauges.target.colors = "custom".into();
        let s = built(&r);
        assert!(fill(&s, 6).contains("<R>10</R><G>11</G><B>12</B>"));
        assert!(fill(&s, 187).contains("<R>4</R><G>5</G><B>6</B>"));
        assert!(fill(&s, 7).contains("<R>1</R><G>2</G><B>3</B>"));
        assert!(fill(&s, 27).contains("<R>9</R>") && fill(&s, 186).contains("<R>9</R>"));
        let c = target_bar_colors(&r, [(1, 1, 1), (2, 2, 2), (3, 3, 3)]);
        assert_eq!(c, [(10, 11, 12), (2, 2, 2), (3, 3, 3), (0, 100, 60), (4, 5, 6)]);
    }
}
