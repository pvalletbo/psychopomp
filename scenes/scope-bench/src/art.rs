//! The shot's line art, as SVG with `INK` (stroke and pupil color) and `BG`
//! (occluding fills) tokens that the palette replaces per element.
use anyhow::Result;
use psychopomp::{art::SvgArt, paint::Paint, stage::StageElement};

pub fn svg(w: f32, h: f32, body: &str) -> SvgArt {
    SvgArt::new(format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}"><g fill="none" stroke="INK" stroke-linecap="round" stroke-linejoin="round">{body}</g></svg>"#
    ))
}

pub fn polyline(points: impl IntoIterator<Item = (f32, f32)>) -> String {
    let mut d = String::new();
    for (k, (x, y)) in points.into_iter().enumerate() {
        d.push_str(&format!("{}{x:.1} {y:.1} ", if k == 0 { "M" } else { "L" }));
    }
    d
}

/// The workbench, shelf, and wall seam: dim scenery that frames the props.
pub fn bench() -> SvgArt {
    // The desk's front edge rises to the right, like the moodboard's three-quarter view.
    svg(
        1920.0,
        1080.0,
        r#"
        <path stroke-width="2" d="M260 128 L1400 104 L1400 140 L260 166 Z"/>
        <path stroke-width="2" d="M260 128 L330 92 L1460 72 L1400 104 M1460 72 L1460 108 L1400 140"/>
        <path stroke-width="2.4" d="M0 604 L1920 560"/>
        <path stroke-width="2.4" d="M0 820 L1920 740"/>
        <path stroke-width="2.4" d="M0 862 L1920 782"/>
        <path stroke-width="2" d="M180 855 L180 1080 M232 853 L232 1080 M1690 792 L1690 1080 M1742 790 L1742 1080"/>
        <path stroke-width="1.4" d="M1560 0 L1560 566"/>
        "#,
    )
}

/// The oscilloscope, in a 760 × 560 box whose screen is 316 × 236 at (182, 122).
pub fn scope() -> SvgArt {
    svg(
        760.0,
        560.0,
        r#"
        <path fill="BG" stroke-width="2.4" d="M50 22 L640 16 L728 60 L130 60 Z"/>
        <path fill="BG" stroke-width="2.4" d="M50 22 L130 60 L120 432 L50 392 Z"/>
        <rect fill="BG" stroke-width="3" x="120" y="60" width="620" height="380" rx="14"/>
        <rect stroke-width="3" x="160" y="100" width="360" height="280" rx="18"/>
        <rect stroke-width="2.4" x="182" y="122" width="316" height="236" rx="34"/>
        <path stroke-width="2" d="M545 90 L545 410"/>
        <circle stroke-width="2.4" cx="612" cy="150" r="28"/>
        <circle stroke-width="2" cx="612" cy="150" r="20"/>
        <path stroke-width="2.4" d="M612 150 L612 124"/>
        <circle stroke-width="2.4" cx="692" cy="150" r="20"/>
        <path stroke-width="2.4" d="M692 150 L704 134"/>
        <rect stroke-width="2" x="566" y="200" width="22" height="12" rx="2"/>
        <rect stroke-width="2" x="600" y="200" width="22" height="12" rx="2"/>
        <rect stroke-width="2" x="634" y="200" width="22" height="12" rx="2"/>
        <rect stroke-width="2" x="668" y="200" width="22" height="12" rx="2"/>
        <circle stroke-width="2.4" cx="612" cy="275" r="28"/>
        <path stroke-width="2.4" d="M612 275 L632 256"/>
        <circle stroke-width="2.4" cx="692" cy="275" r="22"/>
        <path stroke-width="2.4" d="M692 275 L692 253"/>
        <circle stroke-width="2" cx="600" cy="372" r="14"/>
        <circle stroke-width="2" cx="692" cy="372" r="14"/>
        <circle stroke-width="2.4" cx="210" cy="410" r="12"/>
        <circle stroke-width="2" cx="210" cy="410" r="5"/>
        <circle stroke-width="2" cx="300" cy="410" r="9"/>
        <circle stroke-width="2" cx="346" cy="410" r="9"/>
        <rect stroke-width="2" x="420" y="402" width="34" height="16" rx="3"/>
        <rect stroke-width="2" x="150" y="440" width="60" height="14" rx="3"/>
        <rect stroke-width="2" x="650" y="440" width="60" height="14" rx="3"/>
        <path stroke-width="2.2" d="M210 422 C 214 520, 420 548, 560 504 C 660 474, 720 510, 758 548"/>
        "#,
    )
}

/// The screen's graticule: a center cross with minor ticks.
pub fn graticule() -> SvgArt {
    let mut ticks = String::new();
    for k in 1..12 {
        let x = 18.0 + k as f32 * 280.0 / 12.0;
        ticks.push_str(&format!("M{x:.1} 113 L{x:.1} 123 "));
    }
    for k in 1..8 {
        let y = 14.0 + k as f32 * 208.0 / 8.0;
        ticks.push_str(&format!("M153 {y:.1} L163 {y:.1} "));
    }
    svg(
        316.0,
        236.0,
        &format!(
            r#"<path stroke-width="1.4" d="M18 118 L298 118 M158 14 L158 222"/><path stroke-width="1.4" d="{ticks}"/>"#
        ),
    )
}

pub const TRACE_SAMPLES: usize = 280;

pub fn trace_points(y: impl Fn(f32) -> f32) -> String {
    polyline((0..=TRACE_SAMPLES).map(|k| {
        let x = 18.0 + 280.0 * k as f32 / TRACE_SAMPLES as f32;
        (x, y(x))
    }))
}

pub fn sine(x: f32) -> f32 {
    118.0 - 62.0 * (std::f32::consts::TAU * 2.5 * (x - 18.0) / 280.0).sin()
}

/// An ECG beat at `c`: P bump, Q dip, tall R, S dip, T bump.
pub fn heartbeat(x: f32) -> f32 {
    let g = |d: f32, w: f32| (-(d * d) / (2.0 * w * w)).exp();
    [96.0, 232.0].iter().fold(118.0, |y, c| {
        let d = x - c;
        y - 10.0 * g(d + 30.0, 5.0) + 12.0 * g(d + 6.0, 2.2) - 88.0 * g(d, 2.8)
            + 30.0 * g(d - 6.0, 2.6)
            - 16.0 * g(d - 32.0, 8.0)
    })
}

pub fn trace_art(curve: fn(f32) -> f32, color: &str, width: f32) -> SvgArt {
    SvgArt::new(format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 316 236"><path fill="none" stroke="{color}" stroke-width="{width}" stroke-linecap="round" stroke-linejoin="round" d="{}"/></svg>"#,
        trace_points(curve)
    ))
}

/// A background vacuum tube, 100 × 220.
pub fn tube() -> SvgArt {
    svg(
        100.0,
        220.0,
        r#"
        <path fill="BG" stroke-width="2.2" d="M25 190 L25 80 Q25 28 50 20 Q75 28 75 80 L75 190 Z"/>
        <path stroke-width="2" d="M46 21 L50 8 L54 21"/>
        <rect fill="BG" stroke-width="2.2" x="18" y="190" width="64" height="18" rx="3"/>
        <path stroke-width="2" d="M34 208 L34 218 M46 208 L46 218 M54 208 L54 218 M66 208 L66 218"/>
        <rect stroke-width="1.6" x="38" y="86" width="24" height="84"/>
        <path stroke-width="1.2" d="M38 104 L62 104 M38 122 L62 122 M38 140 L62 140 M38 158 L62 158"/>
        "#,
    )
}

/// Tubby's glass body, 160 × 320, centered on the rig.
pub fn tubby_body() -> SvgArt {
    svg(
        160.0,
        320.0,
        r#"
        <path fill="BG" stroke-width="3" d="M30 270 L30 110 Q30 30 80 18 Q130 30 130 110 L130 270 Z"/>
        <path stroke-width="2.6" d="M73 20 L80 2 L87 20"/>
        <rect fill="BG" stroke-width="3" x="20" y="270" width="120" height="30" rx="5"/>
        <path stroke-width="2.6" d="M46 300 L46 318 M68 300 L68 318 M92 300 L92 318 M114 300 L114 318"/>
        <rect stroke-width="2" x="58" y="168" width="44" height="86"/>
        <path stroke-width="1.4" d="M58 186 L102 186 M58 236 L102 236"/>
        "#,
    )
}

pub fn eyes(open: bool, gap: f32, r: f32) -> SvgArt {
    let (l, rr) = (40.0 - gap / 2.0, 40.0 + gap / 2.0);
    let body = if open {
        format!(
            r#"<circle stroke-width="2.6" cx="{l}" cy="20" r="{r}"/><circle stroke-width="2.6" cx="{rr}" cy="20" r="{r}"/>
               <circle fill="INK" stroke-width="1" cx="{:.1}" cy="22" r="{:.1}"/><circle fill="INK" stroke-width="1" cx="{:.1}" cy="22" r="{:.1}"/>"#,
            l + 3.0,
            r * 0.4,
            rr + 3.0,
            r * 0.4
        )
    } else {
        format!(
            r#"<path stroke-width="2.6" d="M{} 21 Q{l} 25 {} 21"/><path stroke-width="2.6" d="M{} 21 Q{rr} 25 {} 21"/>
               <circle fill="INK" stroke-width="1" cx="{l}" cy="22" r="0.5"/><circle fill="INK" stroke-width="1" cx="{rr}" cy="22" r="0.5"/>"#,
            l - r,
            l + r,
            rr - r,
            rr + r
        )
    };
    svg(80.0, 40.0, &body)
}

pub fn tubby_mouth(open: bool) -> SvgArt {
    svg(
        60.0,
        40.0,
        if open {
            r#"<path stroke-width="2.6" d="M18 12 Q30 6 42 12 Q46 30 30 34 Q14 30 18 12 Z"/>"#
        } else {
            r#"<path stroke-width="2.6" d="M16 16 Q30 26 44 16"/>"#
        },
    )
}

/// Tubby's arm, hanging from the shoulder at the art's top-left.
pub fn tubby_arm() -> SvgArt {
    svg(
        70.0,
        70.0,
        r#"<path stroke-width="2.8" d="M6 6 L34 40 L60 30 M60 30 L66 22 M60 30 L68 34"/>"#,
    )
}

pub fn filament() -> SvgArt {
    SvgArt::new(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 60 30"><path fill="none" stroke="INK" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" d="M6 22 L15 8 L24 22 L33 8 L42 22 L51 8"/></svg>"#,
    )
}

/// Ohm the multimeter, 190 × 240, centered on the rig.
pub fn ohm_body() -> SvgArt {
    let mut ticks = String::new();
    for k in 0..9 {
        let a = std::f32::consts::PI * (1.15 + 0.7 * k as f32 / 8.0);
        let (s, c) = a.sin_cos();
        ticks.push_str(&format!(
            "M{:.1} {:.1} L{:.1} {:.1} ",
            95.0 + 44.0 * c,
            160.0 + 44.0 * s,
            95.0 + 52.0 * c,
            160.0 + 52.0 * s
        ));
    }
    svg(
        190.0,
        240.0,
        &format!(
            r#"
        <rect fill="BG" stroke-width="3" x="5" y="5" width="180" height="230" rx="18"/>
        <rect stroke-width="2.6" x="25" y="22" width="140" height="72" rx="6"/>
        <circle stroke-width="2.6" cx="95" cy="160" r="36"/>
        <path stroke-width="2.6" d="M95 160 L82 130"/>
        <path stroke-width="1.8" d="{ticks}"/>
        <circle stroke-width="2.4" cx="45" cy="214" r="8"/>
        <circle stroke-width="2.4" cx="145" cy="214" r="8"/>
        "#
        ),
    )
}

pub fn ohm_eyes(open: bool) -> SvgArt {
    let h = if open { 18.0 } else { 3.0 };
    let y = 20.0 - h / 2.0;
    svg(
        100.0,
        40.0,
        &format!(
            r#"<rect fill="INK" stroke-width="1" x="26" y="{y}" width="12" height="{h}" rx="1"/><rect fill="INK" stroke-width="1" x="62" y="{y}" width="12" height="{h}" rx="1"/>"#
        ),
    )
}

pub fn ohm_mouth(open: bool) -> SvgArt {
    svg(
        80.0,
        30.0,
        if open {
            r#"<path stroke-width="2.6" d="M26 8 L54 8 L48 22 L32 22 Z"/>"#
        } else {
            r#"<path stroke-width="2.6" d="M24 15 L56 15"/>"#
        },
    )
}

pub fn subtitle(id: &str, text: &str, color: &str) -> Result<StageElement> {
    Ok(serde_json::from_value(serde_json::json!({
        "kind": "type", "id": id, "at": [960, 968, 0],
        "spec": { "text": text, "face": "mono", "size": 36, "align": "center",
                  "paint": serde_json::to_value(Paint::hex(color))? }
    }))?)
}

/// A rounded box for the screen diagram, `w` × `h`.
pub fn node_box(w: f32, h: f32) -> SvgArt {
    svg(
        w + 8.0,
        h + 8.0,
        &format!(
            r#"<rect fill="BG" stroke-width="2.2" x="4" y="4" width="{w}" height="{h}" rx="7"/>"#
        ),
    )
}

/// A horizontal arrow `length` long, pointing right (or left when `back`).
pub fn arrow(length: f32, back: bool) -> SvgArt {
    let (from, to, head) = if back {
        (length - 2.0, 2.0, 10.0)
    } else {
        (2.0, length - 2.0, length - 10.0)
    };
    svg(
        length,
        20.0,
        &format!(
            r#"<path stroke-width="2" d="M{from} 10 L{to} 10"/><path stroke-width="2" d="M{head} 4 L{to} 10 L{head} 16"/>"#
        ),
    )
}

/// The message capsule that rides the arrow.
pub fn capsule(w: f32) -> SvgArt {
    svg(
        w + 4.0,
        18.0,
        &format!(
            r#"<rect fill="BG" stroke-width="1.8" x="2" y="2" width="{w}" height="14" rx="7"/>"#
        ),
    )
}

/// Small type in `color` at `at`, for diagram labels.
pub fn small_type(
    id: &str,
    at: [f32; 3],
    text: &str,
    size: f32,
    color: &str,
) -> Result<StageElement> {
    Ok(serde_json::from_value(serde_json::json!({
        "kind": "type", "id": id, "at": at,
        "spec": { "text": text, "face": "mono", "size": size, "align": "center",
                  "paint": serde_json::to_value(Paint::hex(color))? }
    }))?)
}

/// The scope's glass: the dark tube face the screen's light lives on.
pub fn screen_glass() -> SvgArt {
    SvgArt::new(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 316 236"><rect fill="BG" stroke="none" x="0" y="0" width="316" height="236" rx="34"/></svg>"#,
    )
}

/// Graph paper: a fine grid every 24 px with a heavier line every fifth.
pub fn graph_paper() -> SvgArt {
    let (w, h, step) = (2400.0_f32, 1400.0_f32, 24.0_f32);
    let mut fine = String::new();
    let mut bold = String::new();
    let mut k = 0;
    let mut x = 0.0;
    while x <= w {
        let line = format!("M{x} 0 L{x} {h} ");
        if k % 5 == 0 {
            bold.push_str(&line)
        } else {
            fine.push_str(&line)
        }
        x += step;
        k += 1;
    }
    k = 0;
    let mut y = 0.0;
    while y <= h {
        let line = format!("M0 {y} L{w} {y} ");
        if k % 5 == 0 {
            bold.push_str(&line)
        } else {
            fine.push_str(&line)
        }
        y += step;
        k += 1;
    }
    SvgArt::new(format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}"><path fill="none" stroke="INK" stroke-width="0.8" d="{fine}"/><path fill="none" stroke="INK" stroke-width="1.4" d="{bold}"/></svg>"#
    ))
}

/// Line boil: the same drawing with every coordinate nudged by up to
/// `amount` units, deterministically from `seed`. Cycling a drawing through a
/// few boiled copies makes it shimmer like hand-inked animation, where each
/// frame is traced again. Only geometry moves (`d`, `x`, `y`, `cx`, `cy`, `r`);
/// stroke widths and the view box stay put.
pub fn boil(art: &SvgArt, amount: f32, seed: u32) -> SvgArt {
    const GEOMETRY: [&str; 6] = ["d", "x", "y", "cx", "cy", "r"];
    let src = art.svg();
    let mut out = String::with_capacity(src.len());
    let mut n: u32 = seed.wrapping_mul(2_654_435_761);
    let mut rest = src;
    while let Some(eq) = rest.find("=\"") {
        let (head, tail) = rest.split_at(eq + 2);
        out.push_str(head);
        let name_start = head[..eq]
            .rfind([' ', '<', '\n', '\t'])
            .map_or(0, |i| i + 1);
        let name = &head[name_start..eq];
        let end = tail.find('"').unwrap_or(tail.len());
        let (value, after) = tail.split_at(end);
        if GEOMETRY.contains(&name) {
            let mut token = String::new();
            let mut flush = |token: &mut String, out: &mut String| {
                if let Ok(v) = token.parse::<f32>() {
                    n ^= n << 13;
                    n ^= n >> 17;
                    n ^= n << 5;
                    let jitter = (n as f32 / u32::MAX as f32 - 0.5) * 2.0 * amount;
                    let v = if name == "r" {
                        (v + jitter * 0.5).max(0.5)
                    } else {
                        v + jitter
                    };
                    out.push_str(&format!("{v:.2}"));
                } else {
                    out.push_str(token);
                }
                token.clear();
            };
            for c in value.chars() {
                if c.is_ascii_digit() || c == '.' || (c == '-' && token.is_empty()) {
                    token.push(c);
                } else {
                    flush(&mut token, &mut out);
                    out.push(c);
                }
            }
            flush(&mut token, &mut out);
        } else {
            out.push_str(value);
        }
        rest = after;
    }
    out.push_str(rest);
    SvgArt::new(out)
}

/// The light a lit tube throws onto the page around it: a thick outline of
/// the screen, blurred into a halo.
pub fn screen_halo() -> SvgArt {
    SvgArt::new(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 316 236"><rect fill="none" stroke="INK" stroke-width="10" x="0" y="0" width="316" height="236" rx="34"/></svg>"#,
    )
}
