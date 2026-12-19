//! Scope bench: a first test shot for the "signal station" look. Every object
//! is green vector line art on black: a workbench, an oscilloscope, two vacuum
//! tubes, and two cutout characters made of lab parts, Tubby (a vacuum tube
//! with an amber filament for a heart) and Ohm (a multimeter). The world
//! traces on like a scope beam, the screen wakes with a sweeping trace, the
//! characters talk in choppy cutout style (mouth swaps, hops, head tilts), the
//! trace morphs into a heartbeat, and the camera dives into the screen, where
//! every future diagram will live.
//!
//! Writes `target/scope-bench.json` (or the given path). Render with:
//! `cargo run --release -- plan render target/scope-bench.json output/scope-bench.mp4 --theme black`
use anyhow::Result;
use psychopomp::{
    art::{SvgArt, TrimMode},
    author::{PlanBuilder, SECOND, seconds},
    math::easing::Ease,
    paint::Paint,
    score::{Beat, Score, Stage},
    stage::{Move, StageElement, StagePlan, StagePost},
};

/// One look for the shot: every line's ink, by role. Brightness carries
/// depth (the room dim, the props bright, the trace hottest), and the
/// characters take their own inks so they read as actors, not scenery.
#[derive(Clone, Copy)]
struct Palette {
    name: &'static str,
    /// Backdrop light: a radial glow from `[0]` at the scope to `[1]` at the edges.
    sky: [&'static str; 2],
    room: &'static str,
    room_opacity: f32,
    props: &'static str,
    graticule: &'static str,
    trace: &'static str,
    beam: &'static str,
    tubby: &'static str,
    heart: &'static str,
    ohm: &'static str,
    text: &'static str,
}

const PALETTES: [Palette; 4] = [
    // The original green, refined: amber signal, cyan heart, mint characters.
    Palette {
        name: "phosphor",
        sky: ["#0B2416", "#000000"],
        room: "#2FA85E",
        room_opacity: 0.45,
        props: "#3CF57E",
        graticule: "#1E7A44",
        trace: "#FFB347",
        beam: "#FFF1C9",
        tubby: "#C9FFE0",
        heart: "#6CF0FF",
        ohm: "#9DFFC4",
        text: "#C9FFE0",
    },
    // An amber CRT: warm room, green signal, cyan heart.
    Palette {
        name: "amber",
        sky: ["#24140A", "#000000"],
        room: "#B86E1C",
        room_opacity: 0.45,
        props: "#FFB347",
        graticule: "#7A4A12",
        trace: "#7CFF9E",
        beam: "#E9FFEE",
        tubby: "#FFE2B0",
        heart: "#6CF0FF",
        ohm: "#FFD08A",
        text: "#FFE2B0",
    },
    // Radar night: a blue room, a green scope, warm characters.
    Palette {
        name: "radar",
        sky: ["#0A1A33", "#000000"],
        room: "#3D7BC2",
        room_opacity: 0.45,
        props: "#5CC8FF",
        graticule: "#1F4D7A",
        trace: "#7CFFB0",
        beam: "#E6FFF2",
        tubby: "#FFD27A",
        heart: "#FF6B5E",
        ohm: "#FF9E7A",
        text: "#CDEBFF",
    },
    // Signal station: teal room, aqua props, amber trace, cartoon-colored cast.
    Palette {
        name: "signal",
        sky: ["#0B2026", "#000000"],
        room: "#3A8A8A",
        room_opacity: 0.4,
        props: "#4FF2C2",
        graticule: "#1F6B5C",
        trace: "#FFB347",
        beam: "#FFF4D6",
        tubby: "#FF8FB1",
        heart: "#FFD166",
        ohm: "#8AB4FF",
        text: "#E8F6F0",
    },
];

fn palette() -> Palette {
    let name = std::env::args().nth(2).unwrap_or_else(|| "phosphor".into());
    PALETTES
        .into_iter()
        .find(|p| p.name == name)
        .unwrap_or_else(|| panic!("unknown palette '{name}'"))
}

impl Palette {
    /// The ink for an art element (or its glow twin), by id.
    fn ink(&self, id: &str) -> &'static str {
        let id = id.trim_end_matches("-glow");
        match id {
            "bench" => self.room,
            "graticule" => self.graticule,
            "trace" => self.trace,
            "beam" => self.beam,
            "tubby-heart" => self.heart,
            _ if id.starts_with("tubby") => self.tubby,
            _ if id.starts_with("ohm") => self.ohm,
            _ => self.props,
        }
    }
}

/// `hex` scaled toward black by `k`.
fn shade(hex: &str, k: f32) -> String {
    let rgb = psychopomp::paint::parse_hex_rgb(hex).expect("palette hex");
    let c = |v: u8| ((v as f32) * k).round().clamp(0.0, 255.0) as u8;
    format!("#{:02X}{:02X}{:02X}", c(rgb[0]), c(rgb[1]), c(rgb[2]))
}

/// Replace every `INK` in an art (and its morphs) with `color`.
fn inked(element: StageElement, color: &str) -> StageElement {
    let json = serde_json::to_string(&element).expect("element serializes");
    serde_json::from_str(&json.replace("INK", color)).expect("element parses")
}

fn svg(w: f32, h: f32, body: &str) -> SvgArt {
    SvgArt::new(format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}"><g fill="none" stroke="INK" stroke-linecap="round" stroke-linejoin="round">{body}</g></svg>"#
    ))
}

fn polyline(points: impl IntoIterator<Item = (f32, f32)>) -> String {
    let mut d = String::new();
    for (k, (x, y)) in points.into_iter().enumerate() {
        d.push_str(&format!("{}{x:.1} {y:.1} ", if k == 0 { "M" } else { "L" }));
    }
    d
}

/// The workbench, shelf, and wall seam: dim scenery that frames the props.
fn bench() -> SvgArt {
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
fn scope() -> SvgArt {
    svg(
        760.0,
        560.0,
        r#"
        <path fill="black" stroke-width="2.4" d="M50 22 L640 16 L728 60 L130 60 Z"/>
        <path fill="black" stroke-width="2.4" d="M50 22 L130 60 L120 432 L50 392 Z"/>
        <rect fill="black" stroke-width="3" x="120" y="60" width="620" height="380" rx="14"/>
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
fn graticule() -> SvgArt {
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

const TRACE_SAMPLES: usize = 280;

fn trace_points(y: impl Fn(f32) -> f32) -> String {
    polyline((0..=TRACE_SAMPLES).map(|k| {
        let x = 18.0 + 280.0 * k as f32 / TRACE_SAMPLES as f32;
        (x, y(x))
    }))
}

fn sine(x: f32) -> f32 {
    118.0 - 62.0 * (std::f32::consts::TAU * 2.5 * (x - 18.0) / 280.0).sin()
}

/// An ECG beat at `c`: P bump, Q dip, tall R, S dip, T bump.
fn heartbeat(x: f32) -> f32 {
    let g = |d: f32, w: f32| (-(d * d) / (2.0 * w * w)).exp();
    [96.0, 232.0].iter().fold(118.0, |y, c| {
        let d = x - c;
        y - 10.0 * g(d + 30.0, 5.0) + 12.0 * g(d + 6.0, 2.2) - 88.0 * g(d, 2.8)
            + 30.0 * g(d - 6.0, 2.6)
            - 16.0 * g(d - 32.0, 8.0)
    })
}

fn trace_art(curve: fn(f32) -> f32, color: &str, width: f32) -> SvgArt {
    SvgArt::new(format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 316 236"><path fill="none" stroke="{color}" stroke-width="{width}" stroke-linecap="round" stroke-linejoin="round" d="{}"/></svg>"#,
        trace_points(curve)
    ))
}

/// A background vacuum tube, 100 × 220.
fn tube() -> SvgArt {
    svg(
        100.0,
        220.0,
        r#"
        <path fill="black" stroke-width="2.2" d="M25 190 L25 80 Q25 28 50 20 Q75 28 75 80 L75 190 Z"/>
        <path stroke-width="2" d="M46 21 L50 8 L54 21"/>
        <rect fill="black" stroke-width="2.2" x="18" y="190" width="64" height="18" rx="3"/>
        <path stroke-width="2" d="M34 208 L34 218 M46 208 L46 218 M54 208 L54 218 M66 208 L66 218"/>
        <rect stroke-width="1.6" x="38" y="86" width="24" height="84"/>
        <path stroke-width="1.2" d="M38 104 L62 104 M38 122 L62 122 M38 140 L62 140 M38 158 L62 158"/>
        "#,
    )
}

/// Tubby's glass body, 160 × 320, centered on the rig.
fn tubby_body() -> SvgArt {
    svg(
        160.0,
        320.0,
        r#"
        <path fill="black" stroke-width="3" d="M30 270 L30 110 Q30 30 80 18 Q130 30 130 110 L130 270 Z"/>
        <path stroke-width="2.6" d="M73 20 L80 2 L87 20"/>
        <rect fill="black" stroke-width="3" x="20" y="270" width="120" height="30" rx="5"/>
        <path stroke-width="2.6" d="M46 300 L46 318 M68 300 L68 318 M92 300 L92 318 M114 300 L114 318"/>
        <rect stroke-width="2" x="58" y="168" width="44" height="86"/>
        <path stroke-width="1.4" d="M58 186 L102 186 M58 236 L102 236"/>
        "#,
    )
}

fn eyes(open: bool, gap: f32, r: f32) -> SvgArt {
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

fn tubby_mouth(open: bool) -> SvgArt {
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
fn tubby_arm() -> SvgArt {
    svg(
        70.0,
        70.0,
        r#"<path stroke-width="2.8" d="M6 6 L34 40 L60 30 M60 30 L66 22 M60 30 L68 34"/>"#,
    )
}

fn filament() -> SvgArt {
    SvgArt::new(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 60 30"><path fill="none" stroke="INK" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" d="M6 22 L15 8 L24 22 L33 8 L42 22 L51 8"/></svg>"#,
    )
}

/// Ohm the multimeter, 190 × 240, centered on the rig.
fn ohm_body() -> SvgArt {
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
        <rect fill="black" stroke-width="3" x="5" y="5" width="180" height="230" rx="18"/>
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

fn ohm_eyes(open: bool) -> SvgArt {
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

fn ohm_mouth(open: bool) -> SvgArt {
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

fn subtitle(id: &str, text: &str, color: &str) -> Result<StageElement> {
    Ok(serde_json::from_value(serde_json::json!({
        "kind": "type", "id": id, "at": [960, 968, 0],
        "spec": { "text": text, "face": "mono", "size": 36, "align": "center",
                  "paint": serde_json::to_value(Paint::hex(color))? }
    }))?)
}

pub const SCREEN: [f32; 3] = [660.0, 480.0, 0.0];
const TUBBY: [f32; 3] = [1400.0, 560.0, 0.0];
const OHM: [f32; 3] = [1700.0, 618.0, 0.0];

/// The lines in order: speaker, text, start, seconds.
const LINES: [(&str, &str, f64, f64); 4] = [
    ("tubby", "TUBBY: Is that... a heartbeat?", 4.1, 1.7),
    (
        "ohm",
        "OHM: It's a sine wave. Fifty hertz. From the wall.",
        6.2,
        2.4,
    ),
    ("tubby", "TUBBY: So the wall is alive.", 9.0, 1.5),
    ("ohm", "OHM: ...I need a new bench.", 11.2, 1.4),
];

/// Phosphor glow: every art gets a wider, blurred twin drawn just behind it.
/// The Stage's bloom only lifts light brighter than the palette, so a line's
/// halo is drawn here, and every write to an art is mirrored onto its twin.
fn with_glow(element: StageElement, palette: &Palette) -> Vec<StageElement> {
    match element {
        StageElement::Group {
            id,
            at,
            pivot,
            clip,
            children,
        } => vec![StageElement::Group {
            id,
            at,
            pivot,
            clip,
            children: children
                .into_iter()
                .flat_map(|c| with_glow(c, palette))
                .collect(),
        }],
        StageElement::Art { ref id, .. } => {
            let ink = palette.ink(id);
            let element = inked(element, ink);
            let mut glow = element.clone();
            let StageElement::Art {
                id, stroke, width, ..
            } = &mut glow
            else {
                unreachable!()
            };
            *id = format!("{id}-glow");
            *stroke = Some(Paint::hex(&shade(ink, 0.55)));
            *width = Some(GLOW_WIDTH);
            vec![glow, element]
        }
        other => vec![other],
    }
}

const GLOW_WIDTH: f32 = 5.0;
const GLOW_BLUR: f32 = 11.0;

fn arts(plan: &StagePlan) -> Vec<String> {
    fn walk(element: &StageElement, out: &mut Vec<String>) {
        match element {
            StageElement::Art { id, .. } => out.push(id.clone()),
            StageElement::Group { children, .. } => children.iter().for_each(|c| walk(c, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    plan.elements.iter().for_each(|e| walk(e, &mut out));
    out
}

fn stage(palette: &Palette) -> Result<StagePlan> {
    let mut elements = vec![
        StageElement::backdrop(
            "sky",
            Paint::radial_hex([0.36, 0.45], 0.8, palette.sky[0], palette.sky[1]),
        ),
        StageElement::art("bench", [960.0, 540.0, 0.0], bench()).trim_mode(TrimMode::Sequence),
        StageElement::art("scope", [700.0, 520.0, 0.0], scope()).trim_mode(TrimMode::Sequence),
        StageElement::art("graticule", SCREEN, graticule()),
        StageElement::art("trace", SCREEN, trace_art(sine, "INK", 2.6))
            .morph_to(trace_art(heartbeat, "INK", 2.6))
            .morph_to(trace_art(sine, "INK", 2.6)),
        StageElement::art("beam", SCREEN, trace_art(sine, "INK", 4.0))
            .morph_to(trace_art(heartbeat, "INK", 4.0))
            .morph_to(trace_art(sine, "INK", 4.0)),
        StageElement::art("tube-a", [1130.0, 600.0, 0.0], tube()),
        StageElement::art("tube-b", [1222.0, 592.0, 0.0], tube()),
        StageElement::group("tubby", TUBBY)
            .pivot([0.0, 160.0])
            .children([
                StageElement::art("tubby-body", [0.0, 0.0, 0.0], tubby_body()),
                StageElement::art("tubby-heart", [0.0, 50.0, 0.0], filament()),
                StageElement::art("tubby-eyes", [0.0, -62.0, 0.0], eyes(true, 40.0, 14.0))
                    .morph_to(eyes(false, 40.0, 14.0)),
                StageElement::art("tubby-mouth", [0.0, -22.0, 0.0], tubby_mouth(false))
                    .morph_to(tubby_mouth(true)),
                StageElement::group("tubby-arm", [-52.0, 30.0, 0.0])
                    .pivot([0.0, 0.0])
                    .child(StageElement::art(
                        "tubby-arm-art",
                        [-31.0, 29.0, 0.0],
                        tubby_arm(),
                    )),
            ]),
        StageElement::group("ohm", OHM)
            .pivot([0.0, 120.0])
            .children([
                StageElement::art("ohm-body", [0.0, 0.0, 0.0], ohm_body()),
                StageElement::art("ohm-eyes", [0.0, -75.0, 0.0], ohm_eyes(true))
                    .morph_to(ohm_eyes(false)),
                StageElement::art("ohm-mouth", [0.0, -46.0, 0.0], ohm_mouth(false))
                    .morph_to(ohm_mouth(true)),
            ]),
    ];
    // An invisible frame for the camera to fit: art has no footprint of its own.
    elements.push(serde_json::from_value(serde_json::json!({
        "kind": "shape", "id": "screen", "at": SCREEN, "shape": { "rect": [316, 236] },
        "stroke": "muted"
    }))?);
    for (k, (_, text, _, _)) in LINES.iter().enumerate() {
        elements.push(subtitle(&format!("line-{k}"), text, palette.text)?);
    }
    let elements = elements
        .into_iter()
        .flat_map(|e| with_glow(e, palette))
        .collect();
    Ok(StagePlan {
        post: StagePost {
            bloom: 0.85,
            grain: 0.02,
            vignette: 0.45,
            backdrop: 0.0,
        },
        elements,
    })
}

/// The ids a write to `id` reaches: an art and its glow twin, or just `id`.
fn twins(id: &str) -> Vec<String> {
    if id.ends_with("-glow") || !GLOWING.with(|g| g.borrow().iter().any(|a| a == id)) {
        vec![id.to_string()]
    } else {
        vec![id.to_string(), format!("{id}-glow")]
    }
}

thread_local! {
    static GLOWING: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Write one beat to `element.property` and to its glow twin.
fn on<'s, B: Beat>(score: &mut Score, at: u64, property: &str, make: impl Fn(String) -> B + 's) {
    let (element, channel) = property.split_once('.').unwrap_or((property, ""));
    for id in twins(element) {
        let target = if channel.is_empty() {
            id
        } else {
            format!("{id}.{channel}")
        };
        score.at(at, make(target));
    }
}

/// Cutout talking: the mouth swaps open and shut on a ragged beat while the
/// whole rig hops and tilts a few pixels, with no easing between poses.
fn talk(score: &mut Score, stage: &Stage, who: &str, start: f64, length: f64) {
    let beats: [f64; 8] = [0.11, 0.09, 0.14, 0.08, 0.12, 0.1, 0.16, 0.09];
    let mut t = start;
    let mut k = 0;
    let mouth = format!("{who}-mouth.morph");
    while t < start + length {
        let open = k % 2 == 0;
        on(score, seconds(t), &mouth, |p| {
            stage.set(p, if open { 1.0 } else { 0.0 })
        });
        score.at(
            seconds(t),
            stage.set(format!("{who}.y"), if open { -7.0 } else { 0.0 }),
        );
        let tilt = [0.035, -0.02, 0.025, -0.03][k % 4];
        score.at(seconds(t), stage.set(format!("{who}.rotation"), tilt));
        t += beats[k % beats.len()];
        k += 1;
    }
    on(score, seconds(t), &mouth, |p| stage.set(p, 0.0));
    score.at(seconds(t), stage.set(format!("{who}.y"), 0.0));
    score.at(seconds(t), stage.set(format!("{who}.rotation"), 0.0));
}

/// A two-frame blink, as cutouts do it.
fn blink(score: &mut Score, stage: &Stage, eyes: &str, at: f64) {
    let morph = format!("{eyes}.morph");
    on(score, seconds(at), &morph, |p| stage.set(p, 1.0));
    on(score, seconds(at + 0.1), &morph, |p| stage.set(p, 0.0));
}

fn main() -> Result<()> {
    let palette = palette();
    let plan = stage(&palette)?;
    let glowing = arts(&plan)
        .into_iter()
        .filter(|id| !id.ends_with("-glow"))
        .collect::<Vec<_>>();
    GLOWING.with(|g| *g.borrow_mut() = glowing.clone());
    let mut scene = PlanBuilder::new("scope-bench", 16 * SECOND);
    let stage = Stage::declare(&mut scene, "stage", &plan)?;
    let camera = stage.camera();
    let mut score = scene.score();

    // Every glow twin is a soft, fill-less halo under its line.
    for id in &glowing {
        score.at(0, stage.channel(format!("{id}-glow.blur"), GLOW_BLUR));
        score.at(0, stage.channel(format!("{id}-glow.fill"), 0.0));
    }

    // Everything starts dark; the world traces on like a beam drawing it.
    for (id, opacity) in [
        ("bench", palette.room_opacity),
        ("scope", 1.0),
        ("tube-a", 0.6),
        ("tube-b", 0.6),
    ] {
        on(&mut score, 0, &format!("{id}.trim-end"), |p| {
            stage.channel(p, 0.0)
        });
        on(&mut score, 0, &format!("{id}.opacity"), |p| {
            stage.channel(p, opacity)
        });
    }
    for id in ["graticule", "trace", "beam", "tubby", "ohm", "screen"] {
        on(&mut score, 0, &format!("{id}.opacity"), |p| {
            stage.channel(p, 0.0)
        });
    }
    for (k, _) in LINES.iter().enumerate() {
        score.at(0, stage.channel(format!("line-{k}.opacity"), 0.0));
    }
    on(&mut score, 0, "tubby-heart.opacity", |p| {
        stage.channel(p, 0.0)
    });
    for (id, at, length) in [
        ("bench", 0.1, 2.2),
        ("scope", 0.4, 2.2),
        ("tube-a", 1.3, 1.2),
        ("tube-b", 1.5, 1.2),
    ] {
        on(&mut score, seconds(at), id, |p| stage.trim_in(p, length));
    }

    // Ohm draws on with the props; his face lights up after.
    on(&mut score, 0, "ohm-body.trim-end", |p| {
        stage.channel(p, 0.0)
    });
    score.at(seconds(1.6), stage.set("ohm.opacity", 1.0));
    on(&mut score, seconds(1.6), "ohm-body", |p| {
        stage.trim_in(p, 1.3)
    });
    for part in ["ohm-eyes", "ohm-mouth"] {
        on(&mut score, 0, &format!("{part}.opacity"), |p| {
            stage.channel(p, 0.0)
        });
        on(&mut score, seconds(2.9), &format!("{part}.opacity"), |p| {
            stage.set(p, 1.0)
        });
    }

    // The screen wakes: graticule, then a trace drawn by a sweeping hot beam.
    on(&mut score, seconds(2.5), "graticule.opacity", |p| {
        stage.ease(p, 0.8, 0.4, Ease::GLIDE)
    });
    on(&mut score, seconds(2.7), "trace.opacity", |p| {
        stage.set(p, 0.75)
    });
    on(&mut score, 0, "trace.trim-end", |p| stage.channel(p, 0.0));
    on(&mut score, seconds(2.7), "trace", |p| stage.trim_in(p, 0.9));
    on(&mut score, seconds(2.7), "beam.opacity", |p| {
        stage.set(p, 1.0)
    });
    on(&mut score, 0, "beam.trim-end", |p| stage.channel(p, 0.07));
    on(&mut score, 0, "beam.trim-offset", |p| stage.channel(p, 0.0));
    on(&mut score, seconds(2.7), "beam.trim-offset", |p| {
        stage.ease(p, 13.0, 13.3, Ease::Linear)
    });

    // Tubby pops in, cutout style: no fade, a squash, and a settle.
    score.at(0, stage.channel("tubby.scale-y", 1.0));
    score.at(seconds(3.5), stage.set("tubby.opacity", 1.0));
    score.at(seconds(3.5), stage.set("tubby.scale-y", 0.7));
    score.at(seconds(3.5), stage.bounce("tubby.scale-y", 1.0, 0.45, 0.5));
    on(&mut score, seconds(3.6), "tubby-heart.opacity", |p| {
        stage.hit(p, 1.0, 0.75)
    });
    blink(&mut score, &stage, "tubby-eyes", 3.95);
    blink(&mut score, &stage, "ohm-eyes", 5.1);

    // He points at the scope while he asks.
    score.at(0, stage.channel("tubby-arm.rotation", 0.0));
    score.at(seconds(4.0), stage.set("tubby-arm.rotation", 1.9));
    score.at(seconds(6.0), stage.set("tubby-arm.rotation", 0.0));

    for (k, (who, _, start, length)) in LINES.iter().enumerate() {
        score.at(
            seconds(*start - 0.05),
            stage.set(format!("line-{k}.opacity"), 1.0),
        );
        score.at(
            seconds(start + length + 0.35),
            stage.set(format!("line-{k}.opacity"), 0.0),
        );
        talk(&mut score, &stage, who, *start, *length);
    }
    blink(&mut score, &stage, "tubby-eyes", 7.4);
    blink(&mut score, &stage, "ohm-eyes", 9.6);

    // "So the wall is alive": the trace agrees, and Tubby's heart beats with it.
    for id in ["trace", "beam"] {
        on(&mut score, seconds(10.5), id, |p| stage.morph(p, 1, 0.5));
    }
    for t in [10.9, 11.6, 12.3] {
        on(&mut score, seconds(t), "tubby-heart.opacity", |p| {
            stage.hit(p, 1.0, 0.6)
        });
    }
    // Ohm, deadpan: eyes half shut.
    on(&mut score, seconds(11.0), "ohm-eyes.morph", |p| {
        stage.set(p, 0.6)
    });

    // The dive: the world fades and the camera falls into the screen.
    let dive = seconds(12.9);
    score.at(dive, camera.frame(&["screen"], 20.0, Move::Glide(1.8)));
    for id in ["bench", "tube-a", "tube-b"] {
        on(&mut score, dive, &format!("{id}.opacity"), |p| {
            stage.ease(p, 0.0, 1.0, Ease::GLIDE)
        });
    }
    for id in ["tubby", "ohm"] {
        score.at(
            dive,
            stage.ease(format!("{id}.opacity"), 0.0, 1.0, Ease::GLIDE),
        );
    }
    for id in ["trace", "beam"] {
        on(&mut score, seconds(14.2), id, |p| stage.morph(p, 2, 0.8));
    }

    scene.finish()?.write_or_print(Some(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "target/scope-bench.json".into()),
    ))?;
    Ok(())
}
