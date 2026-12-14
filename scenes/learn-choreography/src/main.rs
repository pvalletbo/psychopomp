//! Lesson 2: choreography. The same three-box system is built twice, at the
//! same moment. The top row does everything at once on linear fades, and both
//! requests fly together, so there is no single thing to follow. The bottom row
//! staggers its entrances, draws each wire only when both ends exist, and lets
//! one request cause the next: one focal action at a time, energy with a source.
use psychopomp::{
    author::{PlanBuilder, SECOND, STAGGER, millis, stagger},
    math::easing::Ease,
    stage::{StageActor, StageElement, StagePlan, reply_after},
    tone::Tone,
};

const XS: [f32; 3] = [420.0, 960.0, 1500.0];
const NAMES: [&str; 3] = ["client", "api", "database"];

fn row(prefix: &str, y: f32, caption: &str) -> Vec<StageElement> {
    let id = |name: &str| format!("{prefix}-{name}");
    let mut elements = vec![StageElement::label(
        &id("caption"),
        [960.0, y - 130.0, 0.0],
        30.0,
        &[(caption, Tone::Muted)],
    )];
    for (name, x) in NAMES.iter().zip(XS) {
        elements.push(StageElement::card(
            &id(name),
            [x, y, 0.0],
            [300.0, 100.0],
            name,
        ));
    }
    elements.push(StageElement::beam(&id("wire-1"), &id("client"), &id("api")));
    elements.push(StageElement::beam(
        &id("wire-2"),
        &id("api"),
        &id("database"),
    ));
    elements.push(StageElement::packet(&id("request"), &id("wire-1")).labeled("GET /order"));
    elements.push(StageElement::packet(&id("query"), &id("wire-2")).labeled("SELECT"));
    elements
}

fn main() -> anyhow::Result<()> {
    let mut elements = row("flat", 330.0, "everything at once");
    elements.extend(row("good", 790.0, "choreographed"));
    let plan = StagePlan {
        post: Default::default(),
        elements,
    };
    let mut scene = PlanBuilder::new("learn-choreography", 5 * SECOND);
    let mut stage = StageActor::declare(&mut scene, "stage", &plan)?;

    // Top row: one linear fade for everything, wires pop on together, and both
    // packets launch at once even though the query has no reason to exist yet.
    let at = millis(300);
    for name in NAMES {
        let opacity = stage.channel(&mut scene, &format!("flat-{name}.opacity"), 0.0);
        scene.ease(&opacity, at, 1.0, 0.3, Ease::Linear);
    }
    for wire in ["flat-wire-1", "flat-wire-2"] {
        for property in ["port", "draw"] {
            let channel = stage.channel(&mut scene, &format!("{wire}.{property}"), 0.0);
            scene.ease(&channel, at, 1.0, 0.3, Ease::Linear);
        }
    }
    stage.send(&mut scene, "flat-request", millis(900), 0.8);
    stage.send(&mut scene, "flat-query", millis(900), 0.8);

    // Bottom row: entrances ripple 120 ms apart, each card settles like a rigid
    // panel with its text following, each wire draws once both ends are ready,
    // and the query launches only after the request has arrived at the api.
    let mut ready = [0; 3];
    stagger(0..3, at, STAGGER, |index, start| {
        ready[index] = stage.settle_in(&mut scene, &format!("good-{}", NAMES[index]), start);
        ready[index]
    });
    let wired_1 = stage.connect(&mut scene, "good-wire-1", ready[1], 0.42);
    let wired_2 = stage.connect(&mut scene, "good-wire-2", ready[2], 0.42);
    let arrived = stage.send(
        &mut scene,
        "good-request",
        wired_1.max(wired_2) + millis(150),
        0.8,
    );
    stage.land(&mut scene, "good-api", arrived);
    let answered = stage.send(&mut scene, "good-query", reply_after(arrived), 0.8);
    stage.land(&mut scene, "good-database", answered);

    std::fs::create_dir_all("target")?;
    std::fs::write(
        "target/learn-choreography.json",
        serde_json::to_string_pretty(&scene.finish()?)?,
    )?;
    Ok(())
}
