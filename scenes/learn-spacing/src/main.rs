//! Lesson 1: timing and spacing. Six cards make the same 1,000 px move that
//! starts at the same instant; only the curve differs. Render a contact sheet
//! or an onion skin to see the spacing: where the frames bunch up, the card is
//! slow; where they spread out, it is fast.
use psychopomp::{
    author::{PlanBuilder, SECOND, millis},
    caption::CaptionAlign,
    math::easing::Ease,
    stage::{StageActor, StageElement, StagePlan},
    tone::Tone,
};

const LABEL_X: f32 = 470.0;
const START_X: f32 = 580.0;
const DISTANCE: f32 = 1100.0;
const MOVE_SECONDS: f32 = 1.2;

enum Curve {
    Ease(Ease),
    Spring { bounce: f32 },
}

fn main() -> anyhow::Result<()> {
    let rows = [
        ("linear", "linear", Curve::Ease(Ease::Linear)),
        ("ease-out", "ease-out (cubic)", Curve::Ease(Ease::CubicOut)),
        (
            "ease-in-out",
            "ease-in-out (cubic)",
            Curve::Ease(Ease::CubicInOut),
        ),
        (
            "glide",
            "glide (smootherstep)",
            Curve::Ease(Ease::Smootherstep),
        ),
        ("spring", "spring, bounce 0", Curve::Spring { bounce: 0.0 }),
        (
            "bouncy",
            "spring, bounce 0.35",
            Curve::Spring { bounce: 0.35 },
        ),
    ];
    // The names stay put on the left; only the plain squares move, so an
    // onion skin shows nothing but spacing.
    let mut elements = Vec::new();
    for (index, (id, title, _)) in rows.iter().enumerate() {
        let y = 190.0 + 140.0 * index as f32;
        elements.push(
            StageElement::label(
                &format!("{id}-name"),
                [LABEL_X, y, 0.0],
                30.0,
                &[(title, Tone::Muted)],
            )
            .align(CaptionAlign::Right),
        );
        elements.push(StageElement::card(id, [START_X, y, 0.0], [84.0, 84.0], ""));
    }
    let plan = StagePlan {
        post: Default::default(),
        elements,
    };

    let mut scene = PlanBuilder::new("learn-spacing", 3 * SECOND);
    let mut stage = StageActor::declare(&mut scene, "stage", &plan)?;
    let start = millis(400);
    for (id, _, curve) in &rows {
        let property = format!("{id}.x");
        match curve {
            Curve::Ease(ease) => {
                stage.ease(&mut scene, &property, start, DISTANCE, MOVE_SECONDS, *ease)
            }
            Curve::Spring { bounce } => stage.bounce(
                &mut scene,
                &property,
                start,
                DISTANCE,
                MOVE_SECONDS,
                *bounce,
            ),
        }
    }

    std::fs::create_dir_all("target")?;
    std::fs::write(
        "target/learn-spacing.json",
        serde_json::to_string_pretty(&scene.finish()?)?,
    )?;
    Ok(())
}
