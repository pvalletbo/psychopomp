//! Scope bench: a test shot for the "signal station" look. Every object is
//! vector line art: a workbench, an oscilloscope, two vacuum tubes, and two
//! cutout characters made of lab parts, Tubby (a vacuum tube with a filament
//! for a heart) and Ohm (a multimeter).
//!
//! The shot: fade up on a wide establishing shot while the camera dollies in
//! and the world traces on like a scope beam; the screen wakes with a
//! sweeping trace; the characters talk in choppy cutout style (mouth swaps,
//! hops, head tilts); the trace morphs into a heartbeat; the camera dives
//! into the screen, which clears and draws a two-box diagram, client and
//! server, with messages flowing between them.
//!
//! `cargo run -p psychopomp-scope-bench [-- OUT.json [PALETTE [preview]]]`
//! writes `target/scope-bench.json`; `PALETTE` is one of `palettes::PALETTES`
//! (default `phosphor`), and `preview` renders at 30 fps. Render with
//! `cargo run --release -- plan render target/scope-bench.json output/scope-bench.mp4 --theme black`.
mod art;
mod palettes;

use anyhow::Result;
use art::*;
use palettes::Palette;
use psychopomp::{
    art::{SvgArt, TrimMode},
    author::{PlanBuilder, SECOND, seconds},
    canvas::CanvasPlan,
    math::easing::Ease,
    paint::Paint,
    score::{Score, Stage},
    stage::{Move, StageElement, StagePlan, StagePost},
};

const SCREEN: [f32; 3] = [660.0, 480.0, 0.0];
const TUBBY: [f32; 3] = [1400.0, 560.0, 0.0];
const OHM: [f32; 3] = [1700.0, 618.0, 0.0];

/// The diagram inside the screen, in world pixels.
const CLIENT: [f32; 3] = [566.0, 478.0, 0.0];
const SERVER: [f32; 3] = [754.0, 478.0, 0.0];
const WIRE_OUT_Y: f32 = 466.0;
const WIRE_BACK_Y: f32 = 492.0;
/// How far a capsule travels between the boxes.
const RUN: f32 = 98.0;

/// The lines in order: speaker, text, start, seconds.
const LINES: [(&str, &str, f64, f64); 4] = [
    ("tubby", "TUBBY: Is that... a heartbeat?", 4.6, 1.7),
    (
        "ohm",
        "OHM: It's a sine wave. Fifty hertz. From the wall.",
        6.7,
        2.4,
    ),
    ("tubby", "TUBBY: So the wall is alive.", 9.5, 1.5),
    ("ohm", "OHM: ...I need a new bench.", 11.7, 1.4),
];

/// Replace the `INK` and `BG` tokens in an art (and its morphs), recursing into groups.
fn inked(element: StageElement, palette: &Palette) -> StageElement {
    match element {
        StageElement::Group {
            id,
            at,
            pivot,
            clip,
            children,
        } => StageElement::Group {
            id,
            at,
            pivot,
            clip,
            children: children.into_iter().map(|c| inked(c, palette)).collect(),
        },
        StageElement::Art { ref id, .. } => {
            let ink = palette.ink(id);
            let json = serde_json::to_string(&element).expect("art serializes");
            let mut json = json.replace("INK", ink).replace("BG", palette.bg_for(id));
            if palette.pen != 1.0 && !Palette::on_screen(id) {
                json = thicken(&json, palette.pen);
            }
            serde_json::from_str(&json).expect("art parses")
        }
        other => other,
    }
}

/// Every `stroke-width` in serialized art multiplied by `k`: a heavier pen.
fn thicken(json: &str, k: f32) -> String {
    let key = "stroke-width=\\\"";
    let mut out = String::with_capacity(json.len());
    let mut rest = json;
    while let Some(at) = rest.find(key) {
        let (head, tail) = rest.split_at(at + key.len());
        out.push_str(head);
        let end = tail.find('\\').unwrap_or(0);
        match tail[..end].parse::<f32>() {
            Ok(w) => out.push_str(&format!("{:.2}", w * k)),
            Err(_) => out.push_str(&tail[..end]),
        }
        rest = &tail[end..];
    }
    out.push_str(rest);
    out
}

/// The traces on the screen: each line, plus (in the hybrid) its soft
/// halo, a wider blurred copy that takes the same writes.
fn traces(palette: &Palette, id: &str) -> Vec<String> {
    if palette.hybrid {
        vec![id.to_string(), format!("{id}-glow")]
    } else {
        vec![id.to_string()]
    }
}

/// The drawings that boil (redraw with a wobble) in a hand-inked palette.
const BOILING: [&str; 8] = [
    "bench",
    "scope",
    "tube-a",
    "tube-b",
    "tubby-body",
    "tubby-arm-art",
    "ohm-body",
    "tubby-heart",
];
/// Redraws per second while boiling: on threes at 24 fps.
const BOIL_RATE: f64 = 8.0;

/// An art element that, in a boiling palette, carries two redrawn copies of
/// itself as morph targets for the boil to cycle through.
fn sketch(id: &str, at: [f32; 3], art: SvgArt, palette: &Palette) -> StageElement {
    let element = StageElement::art(id, at, art.clone());
    if palette.boil > 0.0 && BOILING.contains(&id) {
        element
            .morph_to(boil(&art, palette.boil, 1))
            .morph_to(boil(&art, palette.boil, 2))
    } else {
        element
    }
}

fn stage(palette: &Palette) -> Result<StagePlan> {
    let screen_text = if palette.hybrid {
        palette.screen_ink
    } else {
        palette.props
    };
    let mut elements = vec![StageElement::backdrop(
        "sky",
        Paint::radial_hex([0.36, 0.45], 0.8, palette.sky[0], palette.sky[1]),
    )];
    if palette.hybrid {
        // The CRT's night, which takes over the frame on the dive.
        elements.push(StageElement::backdrop(
            "night",
            Paint::hex(palette.screen_bg),
        ));
    }
    if palette.grid.is_some() {
        elements.push(StageElement::art(
            "grid",
            [960.0, 540.0, 0.0],
            graph_paper(),
        ));
    }
    elements.extend([
        sketch("bench", [960.0, 540.0, 0.0], bench(), palette).trim_mode(TrimMode::Sequence),
        sketch("scope", [700.0, 520.0, 0.0], scope(), palette).trim_mode(TrimMode::Sequence),
    ]);
    if palette.hybrid {
        // The tube's light spilling onto the page around it, then the glass,
        // then each trace's halo under the trace.
        elements.push(StageElement::art("glass-halo", SCREEN, screen_halo()));
        elements.push(StageElement::art("glass", SCREEN, screen_glass()));
        for (id, width) in [("trace-glow", 9.0), ("beam-glow", 12.0)] {
            elements.push(
                StageElement::art(id, SCREEN, trace_art(sine, "INK", width))
                    .morph_to(trace_art(heartbeat, "INK", width))
                    .morph_to(trace_art(sine, "INK", width)),
            );
        }
    }
    elements.extend([
        StageElement::art("graticule", SCREEN, graticule()),
        StageElement::art("trace", SCREEN, trace_art(sine, "INK", 2.6))
            .morph_to(trace_art(heartbeat, "INK", 2.6))
            .morph_to(trace_art(sine, "INK", 2.6)),
        StageElement::art("beam", SCREEN, trace_art(sine, "INK", 4.0))
            .morph_to(trace_art(heartbeat, "INK", 4.0))
            .morph_to(trace_art(sine, "INK", 4.0)),
        sketch("tube-a", [1130.0, 600.0, 0.0], tube(), palette),
        sketch("tube-b", [1222.0, 592.0, 0.0], tube(), palette),
        StageElement::group("tubby", TUBBY)
            .pivot([0.0, 160.0])
            .children([
                sketch("tubby-body", [0.0, 0.0, 0.0], tubby_body(), palette),
                sketch("tubby-heart", [0.0, 50.0, 0.0], filament(), palette),
                StageElement::art("tubby-eyes", [0.0, -62.0, 0.0], eyes(true, 40.0, 14.0))
                    .morph_to(eyes(false, 40.0, 14.0)),
                StageElement::art("tubby-mouth", [0.0, -22.0, 0.0], tubby_mouth(false))
                    .morph_to(tubby_mouth(true)),
                StageElement::group("tubby-arm", [-52.0, 30.0, 0.0])
                    .pivot([0.0, 0.0])
                    .child(sketch(
                        "tubby-arm-art",
                        [-31.0, 29.0, 0.0],
                        tubby_arm(),
                        palette,
                    )),
            ]),
        StageElement::group("ohm", OHM)
            .pivot([0.0, 120.0])
            .children([
                sketch("ohm-body", [0.0, 0.0, 0.0], ohm_body(), palette),
                StageElement::art("ohm-eyes", [0.0, -75.0, 0.0], ohm_eyes(true))
                    .morph_to(ohm_eyes(false)),
                StageElement::art("ohm-mouth", [0.0, -46.0, 0.0], ohm_mouth(false))
                    .morph_to(ohm_mouth(true)),
            ]),
        // The diagram the screen turns into.
        StageElement::art("box-client", CLIENT, node_box(84.0, 48.0)),
        StageElement::art("box-server", SERVER, node_box(84.0, 48.0)),
        small_type(
            "label-client",
            [CLIENT[0], CLIENT[1] + 4.0, 0.0],
            "client",
            12.0,
            screen_text,
        )?,
        small_type(
            "label-server",
            [SERVER[0], SERVER[1] + 4.0, 0.0],
            "server",
            12.0,
            screen_text,
        )?,
        StageElement::art(
            "wire-out",
            [660.0, WIRE_OUT_Y, 0.0],
            arrow(RUN + 6.0, false),
        ),
        StageElement::art(
            "wire-back",
            [660.0, WIRE_BACK_Y, 0.0],
            arrow(RUN + 6.0, true),
        ),
        StageElement::group("msg-out", [660.0 - RUN / 2.0, WIRE_OUT_Y - 13.0, 0.0]).children([
            StageElement::art("capsule-out", [0.0, 0.0, 0.0], capsule(34.0)),
            small_type("text-out", [0.0, 2.6, 0.0], "GET", 8.0, palette.trace)?,
        ]),
        StageElement::group("msg-back", [660.0 + RUN / 2.0, WIRE_BACK_Y + 13.0, 0.0]).children([
            StageElement::art("capsule-back", [0.0, 0.0, 0.0], capsule(44.0)),
            small_type("text-back", [0.0, 2.6, 0.0], "200 OK", 8.0, palette.beam)?,
        ]),
    ]);
    for (k, (_, text, _, _)) in LINES.iter().enumerate() {
        elements.push(subtitle(&format!("line-{k}"), text, palette.text)?);
    }
    Ok(StagePlan {
        post: StagePost {
            bloom: palette.bloom,
            grain: palette.grain,
            vignette: palette.vignette,
            backdrop: 0.0,
        },
        elements: elements.into_iter().map(|e| inked(e, palette)).collect(),
    })
}

/// Cutout talking: the mouth swaps open and shut on a ragged beat while the
/// whole rig hops and tilts a few pixels, with no easing between poses.
fn talk(score: &mut Score, stage: &Stage, who: &str, start: f64, length: f64) {
    let beats: [f64; 8] = [0.11, 0.09, 0.14, 0.08, 0.12, 0.1, 0.16, 0.09];
    let mut t = start;
    let mut k = 0;
    while t < start + length {
        let open = k % 2 == 0;
        let at = seconds(t);
        score.at(
            at,
            stage.set(format!("{who}-mouth.morph"), f32::from(u8::from(open))),
        );
        score.at(
            at,
            stage.set(format!("{who}.y"), if open { -7.0 } else { 0.0 }),
        );
        let tilt = [0.035, -0.02, 0.025, -0.03][k % 4];
        score.at(at, stage.set(format!("{who}.rotation"), tilt));
        t += beats[k % beats.len()];
        k += 1;
    }
    for channel in ["-mouth.morph", ".y", ".rotation"] {
        score.at(seconds(t), stage.set(format!("{who}{channel}"), 0.0));
    }
}

/// A two-frame blink, as cutouts do it.
fn blink(score: &mut Score, stage: &Stage, eyes: &str, at: f64) {
    score.at(seconds(at), stage.set(format!("{eyes}.morph"), 1.0));
    score.at(seconds(at + 0.1), stage.set(format!("{eyes}.morph"), 0.0));
}

/// A message capsule appears at its start, glides along its wire, and lands
/// with a bump on the box it reaches. Returns when it lands.
fn send(score: &mut Score, stage: &Stage, msg: &str, to: &str, at: f64, distance: f32) -> f64 {
    let flight = 0.9;
    score.at(seconds(at), stage.set(format!("{msg}.x"), 0.0));
    score.at(seconds(at), stage.set(format!("{msg}.opacity"), 1.0));
    score.at(
        seconds(at),
        stage.ease(format!("{msg}.x"), distance, flight as f32, Ease::GLIDE),
    );
    let landed = at + flight;
    score.at(seconds(landed), stage.set(format!("{msg}.opacity"), 0.0));
    score.at(seconds(landed), stage.hit(format!("{to}.scale"), 1.1, 1.0));
    landed
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let out = args
        .next()
        .unwrap_or_else(|| "target/scope-bench.json".into());
    let palette = Palette::named(&args.next().unwrap_or_else(|| "phosphor".into()));
    let preview = args.next().is_some_and(|a| a == "preview");

    let plan = stage(&palette)?;
    let mut scene = PlanBuilder::new("scope-bench", 25 * SECOND);
    if preview {
        scene.set_canvas(CanvasPlan::landscape_1080p().fps(30));
    }
    let stage = Stage::declare(&mut scene, "stage", &plan)?;
    let camera = stage.camera();
    let mut score = scene.score();

    // The look: bloom from a low threshold so ordinary lines glow like
    // phosphor, and the CRT's scanlines and curved glass.
    score.at(0, stage.channel("post.threshold", palette.threshold));
    score.at(0, stage.channel("post.scanlines", palette.scanlines));
    score.at(0, stage.channel("post.curvature", palette.curvature));

    // Establishing shot: fade up from black on the whole bench while the
    // camera dollies in from farther back, and the world traces on.
    if !palette.hybrid {
        score.at(0, stage.channel("post.exposure", 0.0));
        score.at(0, stage.ease("post.exposure", 1.0, 1.4, Ease::GLIDE));
    }
    // A notebook page draws onto blank paper instead: the grid is printed,
    // there before the pen.
    if palette.hybrid {
        score.at(0, stage.channel("night.opacity", 0.0));
        score.at(0, stage.channel("grid.opacity", 0.55));
        score.at(0, stage.channel("glass.opacity", 0.0));
        score.at(
            seconds(2.2),
            stage.ease("glass.opacity", 1.0, 0.8, Ease::GLIDE),
        );
        score.at(0, stage.channel("glass-halo.opacity", 0.0));
        score.at(0, stage.channel("glass-halo.blur", 14.0));
        score.at(
            seconds(3.0),
            stage.ease("glass-halo.opacity", 0.45, 0.8, Ease::GLIDE),
        );
        for id in ["trace-glow", "beam-glow"] {
            score.at(0, stage.channel(format!("{id}.blur"), 5.0));
            score.at(0, stage.channel(format!("{id}.opacity"), 0.0));
        }
    }

    // Line boil: each hand-drawn line steps through its redrawn copies,
    // never holding still, like ink traced again every few frames.
    if palette.boil > 0.0 {
        let steps = (25.0 * BOIL_RATE) as usize;
        for id in BOILING {
            score.at(0, stage.channel(format!("{id}.morph"), 0.0));
            for k in 1..steps {
                score.at(
                    seconds(k as f64 / BOIL_RATE),
                    stage.set(format!("{id}.morph"), (k % 3) as f32),
                );
            }
        }
    }
    score.at(0, camera.establish(520.0, 3.4));
    for (id, opacity) in [
        ("bench", palette.room_opacity),
        ("scope", 1.0),
        ("tube-a", 0.6),
        ("tube-b", 0.6),
    ] {
        // On paper the blank fills would show before their outlines, so
        // they start invisible and come up with the ink (below).
        let start = if palette.hybrid && id != "bench" {
            0.0
        } else {
            opacity
        };
        score.at(0, stage.channel(format!("{id}.trim-end"), 0.0));
        score.at(0, stage.channel(format!("{id}.opacity"), start));
    }
    for id in [
        "graticule",
        "trace",
        "beam",
        "tubby",
        "ohm",
        "box-client",
        "box-server",
        "label-client",
        "label-server",
        "wire-out",
        "wire-back",
        "msg-out",
        "msg-back",
    ] {
        score.at(0, stage.channel(format!("{id}.opacity"), 0.0));
    }
    for (k, _) in LINES.iter().enumerate() {
        score.at(0, stage.channel(format!("line-{k}.opacity"), 0.0));
    }
    score.at(0, stage.channel("tubby-heart.opacity", 0.0));
    for (id, at, length, opacity) in [
        ("bench", 0.2, 2.4, palette.room_opacity),
        ("scope", 0.6, 2.4, 1.0),
        ("tube-a", 1.6, 1.2, 0.6),
        ("tube-b", 1.8, 1.2, 0.6),
    ] {
        score.at(seconds(at), stage.trim_in(id, length));
        if palette.hybrid && id != "bench" {
            score.at(
                seconds(at),
                stage.ease(format!("{id}.opacity"), opacity, length * 0.8, Ease::GLIDE),
            );
        }
    }

    // Ohm draws on with the props; his face lights up after.
    score.at(0, stage.channel("ohm-body.trim-end", 0.0));
    score.at(seconds(1.9), stage.set("ohm.opacity", 1.0));
    score.at(seconds(1.9), stage.trim_in("ohm-body", 1.3));
    if palette.hybrid {
        score.at(0, stage.channel("ohm-body.opacity", 0.0));
        score.at(
            seconds(1.9),
            stage.ease("ohm-body.opacity", 1.0, 1.0, Ease::GLIDE),
        );
    }
    for part in ["ohm-eyes", "ohm-mouth"] {
        score.at(0, stage.channel(format!("{part}.opacity"), 0.0));
        score.at(seconds(3.2), stage.set(format!("{part}.opacity"), 1.0));
    }

    // The screen wakes: graticule, then a trace drawn by a sweeping hot beam.
    score.at(
        seconds(3.0),
        stage.ease("graticule.opacity", 0.8, 0.4, Ease::GLIDE),
    );
    for id in traces(&palette, "trace") {
        let glow = id.ends_with("-glow");
        score.at(
            seconds(3.2),
            stage.set(format!("{id}.opacity"), if glow { 0.55 } else { 0.9 }),
        );
        score.at(0, stage.channel(format!("{id}.trim-end"), 0.0));
        score.at(seconds(3.2), stage.trim_in(id, 0.9));
    }
    for id in traces(&palette, "beam") {
        let glow = id.ends_with("-glow");
        score.at(
            seconds(3.2),
            stage.set(format!("{id}.opacity"), if glow { 0.7 } else { 1.0 }),
        );
        score.at(0, stage.channel(format!("{id}.trim-end"), 0.07));
        score.at(0, stage.channel(format!("{id}.trim-offset"), 0.0));
        score.at(
            seconds(3.2),
            stage.ease(format!("{id}.trim-offset"), 12.0, 12.0, Ease::Linear),
        );
    }

    // Tubby pops in, cutout style: no fade, a squash, and a settle.
    score.at(0, stage.channel("tubby.scale-y", 1.0));
    score.at(seconds(4.0), stage.set("tubby.opacity", 1.0));
    score.at(seconds(4.0), stage.set("tubby.scale-y", 0.7));
    score.at(seconds(4.0), stage.bounce("tubby.scale-y", 1.0, 0.45, 0.5));
    score.at(seconds(4.1), stage.hit("tubby-heart.opacity", 1.0, 0.75));
    blink(&mut score, &stage, "tubby-eyes", 4.45);
    blink(&mut score, &stage, "ohm-eyes", 5.6);

    // He points at the scope while he asks.
    score.at(0, stage.channel("tubby-arm.rotation", 0.0));
    score.at(seconds(4.5), stage.set("tubby-arm.rotation", 1.9));
    score.at(seconds(6.5), stage.set("tubby-arm.rotation", 0.0));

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
    blink(&mut score, &stage, "tubby-eyes", 7.9);
    blink(&mut score, &stage, "ohm-eyes", 10.1);

    // "So the wall is alive": the trace agrees, and Tubby's heart beats with it.
    for id in [traces(&palette, "trace"), traces(&palette, "beam")].concat() {
        score.at(seconds(11.0), stage.morph(id, 1, 0.5));
    }
    for t in [11.4, 12.1, 12.8] {
        score.at(seconds(t), stage.hit("tubby-heart.opacity", 1.0, 0.6));
    }
    // Ohm, deadpan: eyes half shut.
    score.at(seconds(11.5), stage.set("ohm-eyes.morph", 0.6));

    // The dive: the world fades and the camera falls into the screen.
    let dive = seconds(13.4);
    score.at(dive, camera.frame(&["graticule"], 14.0, Move::Glide(1.8)));
    for id in ["bench", "tube-a", "tube-b", "tubby", "ohm"] {
        score.at(
            dive,
            stage.ease(format!("{id}.opacity"), 0.0, 1.0, Ease::GLIDE),
        );
    }
    if palette.hybrid {
        // Into the tube: the paper gives way to the CRT's night, and only
        // then does the glow switch on, with scanlines and curved glass.
        let inside = 13.4 + 1.0;
        for id in ["grid", "scope", "glass-halo"] {
            score.at(
                dive,
                stage.ease(format!("{id}.opacity"), 0.0, 1.2, Ease::GLIDE),
            );
        }
        score.at(
            seconds(13.4 + 0.2),
            stage.ease("night.opacity", 1.0, 0.7, Ease::GLIDE),
        );
        for (channel, target) in [
            ("post.threshold", 0.3),
            ("post.scanlines", 0.35),
            ("post.curvature", 0.08),
            ("post.vignette", 0.5),
        ] {
            score.at(
                seconds(inside),
                stage.ease(channel, target, 0.9, Ease::GLIDE),
            );
        }
    }

    // Inside the screen: the trace clears, and a diagram draws on.
    for id in [traces(&palette, "trace"), traces(&palette, "beam")].concat() {
        score.at(
            seconds(15.0),
            stage.ease(format!("{id}.opacity"), 0.0, 0.4, Ease::GLIDE),
        );
    }
    score.at(
        seconds(15.0),
        stage.ease("graticule.opacity", 0.3, 0.6, Ease::GLIDE),
    );
    for (k, (node, label)) in [
        ("box-client", "label-client"),
        ("box-server", "label-server"),
    ]
    .into_iter()
    .enumerate()
    {
        let at = 15.3 + 0.3 * k as f64;
        score.at(0, stage.channel(format!("{node}.trim-end"), 0.0));
        score.at(seconds(at), stage.set(format!("{node}.opacity"), 1.0));
        score.at(seconds(at), stage.trim_in(node, 0.6));
        score.at(
            seconds(at + 0.4),
            stage.ease(format!("{label}.opacity"), 1.0, 0.3, Ease::GLIDE),
        );
    }
    for (wire, at, opacity) in [("wire-out", 16.2, 1.0), ("wire-back", 16.4, 0.8)] {
        score.at(0, stage.channel(format!("{wire}.trim-end"), 0.0));
        score.at(seconds(at), stage.set(format!("{wire}.opacity"), opacity));
        score.at(seconds(at), stage.trim_in(wire, 0.5));
    }

    // Messages flow: a request out, a response back, three times.
    let mut t = 17.0;
    for _ in 0..3 {
        let landed = send(&mut score, &stage, "msg-out", "box-server", t, RUN);
        send(
            &mut score,
            &stage,
            "msg-back",
            "box-client",
            landed + 0.3,
            -RUN,
        );
        t = landed + 1.5;
    }

    scene.finish()?.write_or_print(Some(out))?;
    Ok(())
}
