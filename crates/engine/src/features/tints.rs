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
    if map.is_empty() {
        return 0;
    }
    each_xml(b, |x| x.replace_all(FILL, |c| map.get(&rgb_of(c)).map(|to| fill_with(c, *to))))
}
