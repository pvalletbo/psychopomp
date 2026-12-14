# Learning motion graphics with Psychopomp

A study guide for our copy of Psychopomp. It explains how the engine works,
teaches the motion-design ideas it is built on, and lays out what to learn, and
in what order, to make explainer films like Kit Langton's. It ends with books,
talks and sites.

Two small lesson scenes were added next to this guide so you can see the ideas
instead of only reading about them:

| Scene | What it teaches |
| --- | --- |
| [`scenes/learn-spacing`](../../scenes/learn-spacing/src/main.rs) | Timing and spacing: six squares make the same move with six different curves |
| [`scenes/learn-choreography`](../../scenes/learn-choreography/src/main.rs) | Choreography: the same three-box system built "all at once" and "choreographed" |

The pictures in this guide were rendered from those scenes and from Kit's
[`scenes/hello`](../../scenes/hello/src/main.rs). The `.webm` files in
[`img/`](img) are the same scenes as 60 fps videos with motion blur. Watch them:
motion has to be judged in motion.

---

## Contents

1. [How Psychopomp works](#1-how-psychopomp-works)
2. [The motion-design vocabulary](#2-the-motion-design-vocabulary)
3. [Showing data and systems](#3-showing-data-and-systems)
4. [Telling the story](#4-telling-the-story)
5. [What to learn, in order](#5-what-to-learn-in-order)
6. [Resources](#6-resources)
7. [Running the lessons](#7-running-the-lessons)

---

## 1. How Psychopomp works

### 1.1 The one big idea: a frame is a function of time

Most animation tools *simulate*: every frame they move things a bit from where
they were in the previous frame. Psychopomp doesn't. Every animated value is a
formula of time, `value = f(t)`, so frame 120 can be drawn without drawing
frames 0 to 119 first.

That one decision gives you most of what makes the engine pleasant:

- **Scrubbing and jumping.** You can render any instant directly (`plan frame
  plan.json 2.7`), which is how the contact sheets below were made.
- **Identical output.** A preview and the final video are the same function, so
  what you checked is what you ship.
- **Motion blur.** A real camera keeps its shutter open for part of each frame,
  so fast things smear. Psychopomp samples the function 8 to 16 times inside
  each frame's shutter and averages them. Only possible because any instant can be
  computed.
- **Rewind.** Running time backwards is just evaluating the same formulas in
  reverse order.

### 1.2 The pipeline

```text
  you write                       compiled output                    pixels
┌──────────────────┐  cargo run  ┌────────────────────┐   psychopomp  ┌───────────────────┐
│  Scene Program   │ ──────────► │    Scene Plan      │ ────────────► │ 1080p60 MP4, still│
│  (small Rust     │             │    (JSON: actors,  │   (wgpu GPU   │ frames, contact   │
│   program)       │             │    channels, cues, │    renderer)  │ sheets, or a live │
│                  │             │    media)          │               │ presentation      │
└──────────────────┘             └────────────────────┘               └───────────────────┘
        ▲
        │ real durations and word timings
┌──────────────────┐
│ psychopomp-media │  narration and sound effects, generated once, recorded in media.lock.json
└──────────────────┘
```

| Crate | Job | Needs a GPU? |
| --- | --- | --- |
| `crates/psychopomp` | The vocabulary: actors, channels, springs, easing, beats, validation | No |
| `crates/psychopomp-media` | Voice and sound generation, word timestamps, the media lock | No |
| `crates/psychopomp-render` | The `psychopomp` CLI: checks, frames, sheets, video encoding, presentation | Yes |
| `crates/psychopomp-studio` | A Rune window with a scrubber and live tuning knobs (built for macOS) | Yes |
| `scenes/*` | One Rust program per film or showroom | No |

The split matters: a Scene Program compiles in under a second because it never
touches the GPU. You can rewrite choreography and regenerate the plan as fast as
you can save the file. The JSON plan is an *artifact*, like a compiled binary:
you read it to debug, you don't edit it.

### 1.3 Reading the hello scene line by line

```rust
let plan = StagePlan {
    post: Default::default(),           // post-processing: bloom, vignette, grain
    elements: vec![                     // the cast of the film
        StageElement::card("client", [560.0, 540.0, 0.0], [300.0, 110.0], "client"),
        StageElement::orb("server", [1360.0, 540.0, 0.0], 140.0),   // a sphere of 720 dots
        StageElement::beam("link", "client", "server"),             // a wire between them
        StageElement::packet("hello", "link").labeled("GET /hello"),// something that travels on it
    ],
};
let mut scene = PlanBuilder::new("hello", 4 * SECOND);              // a 4-second film
let mut stage = StageActor::declare(&mut scene, "stage", &plan)?;
let ready  = stage.settle_in(&mut scene, "client", 0);              // the card drifts into place
let wired  = stage.connect(&mut scene, "link", ready, 0.6);         // the wire draws on
let landed = stage.send(&mut scene, "hello", wired + SECOND / 2, 0.8); // a packet flies
stage.land(&mut scene, "server", landed);                           // the orb lights up
stage.jolt(&mut scene, landed, [1.0, 0.0], 0.6);                    // the camera takes the hit
```

Three things to notice:

1. **You describe meaning, not frames.** `settle_in`, `connect`, `send`, `land`
   are *beats*: named story events. Each one writes a bundle of tuned animation
   underneath (opacity, blur, scale, a content delay, a socket reveal…).
2. **Each beat returns when its main action is done**, and the next beat starts
   from that time. `ready` is when the card can be wired, not when its spring
   has fully stopped wobbling (more on that in 1.5). That is how cause and
   effect get chained: the packet cannot leave before the wire exists.
3. **Positions are in pixels on a 1920×1080 canvas**, with a third coordinate
   for depth (the Stage is "2.5D": flat things in a 3D space with a camera).

![hello scene contact sheet](img/hello-strip.png)

*Kit's hello scene at 0.3 to 3.2 s. 0.3 s: the card settles in. 0.7–1.1 s: the
wire's socket opens and the wire draws on. 1.9 s: light gathers at the card's
port before launch. 2.3 s: the packet flies, its trail cooling behind it.
2.6 s: contact on the orb's skin, a ring opens where it hit. 3.2 s: the light
cools and the scene goes quiet again. Video: [`img/hello.webm`](img/hello.webm).*

### 1.4 Channels: everything is a number over time

Under the beats, every moving thing is a **channel**: one number with a history.
`client.opacity`, `client.y`, `link.draw` (0 = not drawn, 1 = fully drawn),
`hello.age` (seconds since the packet was dispatched), `camera.zoom`.

You change a channel with **events**:

| Event | Meaning |
| --- | --- |
| `set` | Jump to a value now (a cut) |
| `ease` | Go to a value in exactly N seconds along a curve |
| `spring` | Go to a value like a physical spring (duration + bounce) |

The renderer samples all channels at time `t`, builds the picture, and draws it.

The important detail: a channel stores **position and velocity**. If a spring is
still moving when a new target arrives, the new motion starts *with the
current speed*. Nothing snaps or restarts. This is called *interruptible* or
*velocity-preserving* motion, and it is a big part of why Kit's animations feel
physical. (Apple's WWDC talk in the resources explains why springs are the only
common curve that can do this.)

### 1.5 Beats, spans and impulses

[DSL.md](../../DSL.md) formalises the timing model. The short version:

- A **span** is when a beat starts and when its *main action* completes (panel
  ready, wire connected, packet arrived).
- That is deliberately *not* when the physics stops. A packet's trail keeps
  cooling for seconds after it lands; the next beat doesn't wait for it.
- An **impulse** has zero length: a flash, a sound, a camera move that drifts in
  the background while the story continues.

Choreographers think this way too: the next dancer moves on the downbeat, not
when the previous one has stopped breathing hard.

### 1.6 Actors, recipes and Style Kits

The Stage (cards, orbs, wires, packets, 3D particle forms, icons, SVG art,
camera) is one actor. Others include:

- **Code editor** with *stable lines*: lines keep their identity across
  snapshots, so a diff animates (only `, Error` slides in) instead of the
  whole block being replaced. Same idea as Effect Institute.
- **Overlays**: callouts, captions, rolling numbers, charts, trees, sequence
  diagrams, checklists, meters, benchmark bars, subtitles, confetti.
- **Text surfaces**: terminal, Slack/iMessage-style chat, pull-request file
  lists, lower thirds, drawn natively so they match the theme.

A **Style Kit** fixes the look for a kind of film (canvas, palette, two
typefaces, post-processing): `explainer` (dark, CommitMono, one accent),
`editorial` (paper, serif, one vermilion), `kinetic_poster` (vertical, huge
Anton type, one orange), `product_showcase` (daylight glass). Starting from a
kit is how the repo avoids every film looking like the same dark diagram.

### 1.7 Narration sets the clock

For narrated films, voice comes first. `psychopomp-media` declares the lines
inside the Scene Program, generates them once (ElevenLabs by default), and
stores the audio plus **word timestamps** in `media.lock.json`. Then beats are
placed on words:

```rust
let contact = spoken.at_any(&["twenty-four", "twenty four"]);  // when this word is said
stage.send_arriving(&mut scene, "packet", contact, 0.8);        // the packet lands on it
```

Re-record the voice and the whole film re-times itself. The lock file works
like Terraform state: the program declares what audio should exist, the lock
records what does, and only changed lines are regenerated (and paid for).
Our Effect Institute fork does the same thing with Kokoro, running locally.

### 1.8 Rendering

- **Linear HDR.** Colours are mixed in linear light with values above 1.0, so
  glows add up like real light and highlights roll off smoothly instead of
  clipping. Bloom (the soft halo around bright things) only appears on what is
  really bright.
- **Shutter.** A 180° shutter sampled 8 times per frame (16 in the first
  second, where entrances move fastest), which is what makes fast packets
  smear like they would on film.
- **Encoding.** Frames are streamed to FFmpeg (H.264 + AAC).
- **Presentation mode.** `plan present` plays a plan live and lets you step
  through it with the keyboard, like Keynote.

### 1.9 The review loop (copy this habit)

Kit's workflow never starts by rendering the whole film:

```sh
cargo run -p psychopomp-<scene>                                    # write the plan (<1 s)
psychopomp plan validate target/<scene>.json                      # is it well formed?
psychopomp plan check    target/<scene>.json --pops --audio       # clipped text, 1-frame pops, loudness
psychopomp plan strip    target/<scene>.json all out.png -n 16    # contact sheet
psychopomp plan onion    target/<scene>.json 0.4:1.8:0.1 out.png  # onion skin: overlaid frames
psychopomp plan frame    target/<scene>.json 2.7 out.png --shutter
psychopomp plan render   target/<scene>.json out.mp4 --range 2..4 # short study clip
psychopomp plan render   target/<scene>.json out.mp4              # the full film, once
```

Animators have worked like this for a century: thumbnails, then key poses, then
a pencil test, then the final. A contact sheet is a pencil test you get for free.

### 1.10 Psychopomp and our Effect Institute fork

Kit lists Effect Institute as prior art for Psychopomp
([PRIOR_ART.md](../../PRIOR_ART.md#effect-institute)). The two share ideas but
are built for different outputs:

| | Our Effect Institute fork ("Code Walkthroughs") | Psychopomp |
| --- | --- | --- |
| Output | Interactive web page | Video file or native presentation |
| Authoring | TypeScript lesson DSL in `content/` | Rust Scene Programs in `scenes/` |
| States | Code snapshots, `arch` diagram views | Code snapshots, Stage beats, camera shots |
| Identity | Stable line IDs; shared node IDs morph between views | Stable line and inline-part IDs; same element across beats |
| Timing | Narration words trigger steps (`service.on("API")`) | Narration words place beats (`spoken.at_any`) |
| Motion | Motion (formerly Framer Motion) springs in the browser | Its own analytic springs, sampled offline |
| Voice | Kokoro, local and free | ElevenLabs by default (paid) |
| Look | Flat, crisp 2D | 2.5D with camera, light, bloom, motion blur |

Your `content/threads-to-tokio` lesson (threads turning into Tokio tasks, packets
flying between couriers, the listener and Postgres) is exactly the kind of story
Psychopomp's Stage was made for. Re-telling one of its sections as a Psychopomp
film would be a good first real project (see 5.8).

---

## 2. The motion-design vocabulary

Each idea below has: what it is, how it shows up in Psychopomp, and what to
practise. Kit's own rules live in
[`.agents/skills/explainer-motion`](../../.agents/skills/explainer-motion/SKILL.md)
and its [TECHNIQUES.md](../../.agents/skills/explainer-motion/TECHNIQUES.md);
this section explains them for a beginner.

### 2.1 States, not keyframes

Classic tools (After Effects, Keynote's manual mode) make you set every property
at every key moment, a *keyframe*. Explainer tools flip this: you describe
**meaningful states** ("the request is at the API", "thread 2 is blocked") and
the engine computes the motion between them.

The companion idea is **identity**: if the same object exists in two states, it
*moves* from one to the other instead of disappearing and reappearing. Keynote
calls this Magic Move; Psychopomp calls it Maximum Stability for code. Identity
is what lets a viewer *track* a thing with their eyes, and tracking is what
makes the change understandable.

*Practise:* take any diagram you've drawn and write down its states as
sentences before you think about motion at all.

### 2.2 Timing and spacing

The two oldest words in animation:

- **Timing**: how long a motion takes (number of frames).
- **Spacing**: how far the object moves *between* frames. Where frames are close
  together, the object is slow; where they are far apart, it is fast.

Two motions can have identical timing and feel completely different because of
spacing. That is what an **easing curve** controls.

![onion skin of six easing curves](img/spacing-onion.png)

*`scenes/learn-spacing` as an onion skin: every 0.1 s overlaid. All six squares
start at the same instant and travel the same 1,100 px. Video:
[`img/learn-spacing.webm`](img/learn-spacing.webm).*

Read it row by row:

| Curve | Spacing you see | Feels like | Use for |
| --- | --- | --- | --- |
| linear | Even gaps | A machine, a conveyor belt | Continuous things: progress bars, scrolling text, a clock hand |
| ease-out | Big gaps first, bunching at the end | Something arriving and braking | **Entrances**: things coming on screen |
| ease-in (not shown) | Bunching first, big gaps at the end | Something leaving and accelerating away | **Exits** (keep them short) |
| ease-in-out (cubic) | Bunched at both ends, huge middle gaps | A move between two resting places | Moves between rests, but it has a sudden change of acceleration in the middle |
| glide (smootherstep) | Like ease-in-out but a gentler peak | A heavy object moved by a careful hand | Kit's default for packets and timed moves |
| spring, bounce 0 | Leaves fast, long soft tail | A real object with weight | Things that might be interrupted, UI-like moves, cameras |
| spring, bounce 0.35 | Overshoots the target, then settles back | Something lively, a ball landing | Rare, *earned* moments: a hero landing, a success pop |

Notes on the less obvious rows:

- **Why smootherstep over cubic ease-in-out?** Its peak speed is 1.875× the
  average instead of 3×, and its acceleration is continuous, so there is no
  "kick" in the middle. Kit's rule: don't use cubic in-out by habit.
- **The spring rows haven't quite arrived at 1.6 s.** A spring's "duration" is a
  *perceived* duration. It keeps settling a little longer. That's realistic,
  and it's why beats return before physics ends (section 1.5).
- **Bounce must have a cause.** Emil Kowalski's guidance (quoted in
  PRIOR_ART.md) defaults product springs to *no* bounce; overshoot is for
  moments where a force (a collision, a gesture) justifies it.

*Practise:* render `learn-spacing` and change `MOVE_SECONDS` to 0.4 and to 2.0.
Notice that short moves feel snappy and long moves feel heavy, whatever the
curve. Then try `Ease::CubicBezier([0.45, 0.0, 0.2, 1.0])`, Kit's "draw" curve
for wires, and open [cubic-bezier.com](https://cubic-bezier.com) to see why.

### 2.3 Springs, properly

A spring is described by two numbers that you can feel:

- **Duration** (perceived): how long it takes to look settled.
- **Bounce**: 0 means no overshoot (*critically damped*); higher means it
  overshoots and oscillates.

Psychopomp's named feels, from TECHNIQUES.md, are a good starting palette:

| Name | Duration | Bounce | Use |
| --- | --- | --- | --- |
| `SNAP` | 0.30 s | 0 | Quick state change, focus shift |
| `EXIT` | 0.24 s | 0 | Leaving: simpler and faster than entering |
| `CONTENT` | 0.36 s | 0 | Text following its box, 65 ms behind |
| `ENTER` | 0.45 s | 0 | Something entering or a layout opening |
| `PANEL` | 0.60 s | 0.12 | A rigid panel settling into place |
| `MOVE` | 0.60 s | 0 | Point-to-point travel |
| `POP` | 0.32 s | 0.18 | A small floating thing (hover card, chip) |
| `LIVELY` | 0.85 s | 0.20 | The hero landing with deliberate overshoot |
| `CAMERA` | 1.60 s | 0 | A camera move with weight |

Two lessons hide in that table: **exits are faster than entrances** (the viewer
already knows the thing; don't make them watch it leave), and **bigger things
move slower** (a camera at 1.6 s, a chip at 0.32 s).

### 2.4 The 12 principles of animation, for diagrams

Disney animators Frank Thomas and Ollie Johnston wrote down twelve principles
in *The Illusion of Life* (1981). They were made for characters, but almost all
of them apply to boxes and wires:

| Principle | Meaning | In an explainer |
| --- | --- | --- |
| Squash and stretch | Things deform with force, keeping their volume | Rigid panels *don't*, but a struck cable twangs and a hit orb dents |
| Anticipation | A small preparation before the main action | Light gathers at the port for 340 ms before a packet launches |
| Staging | Make the idea unmistakable | One focal action at a time; quiet everything else |
| Straight ahead vs pose to pose | Draw frame by frame, or key poses first | States are poses; the engine fills in between |
| Follow-through and overlapping action | Parts don't all stop at once | Card body leads, its text follows 65 ms later; a trail keeps cooling after the packet lands |
| Slow in and slow out | Ease into and out of rests | Easing curves (2.2) |
| Arcs | Natural motion travels in curves | Camera orbits, bent wires, paths |
| Secondary action | A smaller action that supports the main one | A glow, a sound, a ring on arrival, never stealing focus |
| Timing | Duration gives weight and meaning | The spring table above |
| Exaggeration | Push it so it reads | Kit's "hype register" in the intro film; use rarely |
| Solid drawing | Things feel like volumes in space | 2.5D depth, consistent light direction, depth of field |
| Appeal | It's pleasant to look at | Restraint, clean shapes, generous margins |

*Practise:* watch Alan Becker's 12-principles series (resources) once, then
pause any explainer video you like and name which principle each beat uses.

### 2.5 Choreography: how motions relate to each other

Single motions can each be perfect and the whole can still feel like noise.
Choreography is about the *relationships*:

- **Stagger.** When several things enter, start them about **120 ms apart**.
  The eye reads them as a group with an order instead of a flash.
- **Cause before effect.** A reply must not start preparing before its request
  arrives (`stage::reply_after`). Wires draw only when both ends exist.
- **One focal action.** At any moment there should be one thing to look at.
  Stop background flow while the viewer reads.
- **Leading and trailing.** Light content can lead a heavy container, or a
  container can lead its content. Not everything ends in lockstep.
- **Handoff.** Move attention from the outgoing thing to the incoming thing.
  Two different payloads in the same spot at the same time is a collision.

![choreography contact sheet](img/choreography-strip.png)

*`scenes/learn-choreography`. Top row: everything fades in on one linear curve,
both wires pop on together, and the database query flies at the same moment
as the request, although nothing has asked for it yet. Bottom row: the cards
ripple in 120 ms apart and settle like panels, each wire draws once its ends
exist, the request lands on the API (which flashes), and only then does the
query leave for the database. Video:
[`img/learn-choreography.webm`](img/learn-choreography.webm).*

The top row isn't *ugly*. It's *unreadable*: at 1.3 s there are two packets in
flight and you can't tell which one matters, or why.

### 2.6 Energy has a source (Kit's central rule)

Every beat moves energy from one specific point to another: it **gathers** at a
source, **travels**, and is **absorbed** where it lands, leaving light that
cools. Consequences:

- **Quiet at rest.** When nothing is happening, nothing moves or glows. Motion
  and light *mean* something is happening, so idle animation is a lie.
- **Light is local.** A packet lights only the border near it, an arrival
  floods colour in *from the socket*, not as a wash over the whole card.
- **Receivers don't scale on a hit.** Growing on arrival reads as the receiver
  doing something by itself. A small ring and a flash read as being hit.
- **Physical metaphor.** Make the mechanism literal: a killed server shatters,
  a timeout is a ring sweeping closed, a dropped error falls.

*Practise:* for each beat in a storyboard, write three words: source, path,
sink. If you can't, the beat is decoration.

### 2.7 Colour, light and contrast

- **One accent.** Most of the frame is neutral (Clear Neutral: warm near-black
  `#080807`, graphite borders, bone-white ink). One colour marks the thing to
  follow. Semantic colours are fixed: red/coral = failure, sage = success,
  blue = request.
- **Value before hue.** What the eye sees first is light-versus-dark contrast,
  not colour. Squint at a frame (or blur it): the focal action should still win.
- **Bloom is for what's alive**: the packet head, the hero object. Borders and
  trails stay below the bloom threshold so they stay crisp.
- **Colour must never be the only signal.** State should also show in shape,
  text or icon, for colour-blind viewers and for clarity.

### 2.8 Composition and layout

- **Margins.** Explainers keep content inside x = 140..1780, y = 130..950 on a
  1920×1080 canvas, so headers and footers breathe.
- **Grouping by proximity and alignment.** Things that belong together sit
  together and line up; things that don't, don't. (Gestalt principles, 3.3.)
- **Frame 0 is alive.** The first frame should already show the ground and the
  main surface, not an empty field.
- **Thumbnail test.** Shrink the frame to the size of a phone thumbnail. If the
  focal action doesn't win, simplify.

### 2.9 Typography in motion

- **Two voices.** One display face for headlines, one text face for everything
  else. Kits pair, for example, Instrument Serif over Instrument Sans.
- **Scale contrast.** Display type is big and set tight; text type is small
  and quiet. Medium-everything is the enemy.
- **Reveal through slits and wipes, not fades.** Lines rising out of a mask
  feel deliberate; a uniform fade feels like a PowerPoint default.
- **Reading time.** A 6–9 word line needs 2.5–3.5 s on screen *after* it has
  settled. People read slower than you think when something is also moving.

### 2.10 Camera language

Borrowed from film; each move has a meaning:

| Move | Meaning |
| --- | --- |
| Establish (start wide or far back) | "Here's the world" |
| Push in / dolly in | "This matters" |
| Pull back | "Here are the consequences" |
| Follow | "This journey is the story" (use only then) |
| Focus pull (depth of field) | "Look at this plane, not that one" |
| Orbit | "There is depth here" (reveal, not decoration) |
| Dolly zoom | Vertigo: a shocking realisation, an impact |
| Whip | A fast transition with energy |
| Handheld sway | Liveness on a quiet beat, very small |
| Shake | **Only on impact** |

Cameras use slow, zero-bounce springs (1.0–1.8 s) or exact glides between rests.

### 2.11 Motion blur and frame rate

Video at 60 fps shows 60 still images a second. If an object jumps 80 px between
frames with no blur, the eye sees a strobe of copies (*judder*). Real cameras
blur during the exposure; Psychopomp simulates a 180° shutter (open for half of
each frame) with 8 to 16 samples. Related rule from Kit: never fake an ease with
stepped values; it stutters.

### 2.12 Transitions and continuity

- **Transform instead of cutting.** The camera flies into a card, the card opens
  into its code. The viewer never loses their place.
- **Rewind to show a fix.** Show the failure, rewind visibly (things
  reassemble), replay the same moment resolving differently.
- **Crossfade only simple content.** When two rich states would overlap, take
  the old one out first, then bring the new one in.

### 2.13 Sound

- **Synchresis.** Film theorist Michel Chion's word: when a sound and an image
  event happen at the same instant, the brain fuses them into one event. A soft
  tick exactly on contact makes a packet's arrival feel *solid*.
- **Transient on contact.** The sharp start of a sound lands on the frame
  where things touch; the tail can ring on as follow-through.
- **Under the voice.** Sound effects sit 10–18 dB below the narration.
- **Loudness.** Measure in LUFS: about −14 to −18 integrated, peaks below
  −1 dBTP (`plan check --audio` does this).
- **Silence is a tool.** Cutting everything to silence before the key line is
  Kit's "cut to silence" move.

### 2.14 Review like an animator

- Watch at normal speed, then at quarter speed, then frame by frame.
- Contact sheets for poses, onion skins for paths and spacing.
- Check each layer separately: the body, its content, the ports, the camera.
- Compare against the previous version, not against your memory of it.
- Endpoint stills can't prove smooth motion. Say what you actually watched.

---

## 3. Showing data and systems

Motion is the delivery. The harder part is deciding *what to draw*. This is the
field of information design and data visualisation.

### 3.1 Start from the sentence

Before choosing a chart or a diagram, write the one sentence the viewer should
remember: "Tokio handles 10,000 connections with 8 threads instead of 10,000."
Every visual choice then serves that sentence. If a part of the picture doesn't
help it, cut it.

### 3.2 Some encodings are read more accurately than others

Cleveland and McGill's experiments (1984) ranked how accurately people compare
values shown in different ways. From most to least accurate, roughly:

1. Position on a common scale (dots or bar ends on one axis)
2. Position on separate but aligned scales
3. Length
4. Angle and slope
5. Area
6. Volume, colour saturation and hue

So: bars and dot plots beat pie charts, and a pie chart beats a bubble chart,
when the job is comparing numbers. Use colour to *group* or *highlight*, not to
encode precise values.

### 3.3 Gestalt: how the eye groups things

- **Proximity**: close things read as a group.
- **Similarity**: same colour or shape reads as same kind.
- **Enclosure**: a box around things groups them (the `server process` group in
  your Tokio diagram).
- **Connection**: a line between things relates them more strongly than any of
  the above.
- **Continuity**: the eye follows smooth paths.
- **Common fate**: things that *move together* read as a group. This one is
  motion's superpower: you can regroup a diagram just by moving things.

### 3.4 Highlight by removing

Cole Nussbaumer Knaflic's method in *Storytelling with Data*: make everything
grey, then colour the one thing that answers the question. Remove borders,
gridlines and legends you don't need (Tufte called the rest "chartjunk"), and
label lines directly instead of using a legend.

### 3.5 Pick the form from the question

| Question | Form |
| --- | --- |
| Which is bigger? | Bar chart, dot plot |
| How did it change over time? | Line chart |
| What is it made of? | Stacked bar, treemap (not a pie with 9 slices) |
| How is it spread out? | Histogram, box plot |
| Are these two related? | Scatter plot |
| Where does it flow? | Sankey, a Stage of packets on wires |
| How is it organised? | Tree, nested groups |
| In what order do things happen? | Sequence diagram, swimlanes (Psychopomp's `Lanes`, `Sequence`) |
| What does it look like up close? | Zoom (C4-style levels) |

### 3.6 Animating data honestly

- **Object constancy.** When data changes, each mark should stay the same mark
  and move to its new value (Mike Bostock's essay). It's identity again.
- **Stage the transition.** Change one thing at a time: first the axis, then
  the bars, then the sort order. Heer and Robertson's study found that
  animated transitions help viewers follow changes in a chart, and that each
  stage should stay simple.
- **Rolling numbers** let the viewer feel a change in magnitude; hold the
  final value long enough to read.
- **Don't lie.** Truncated axes, areas scaled by radius, and cherry-picked time
  windows all mislead. Alberto Cairo's *How Charts Lie* is the guide.

### 3.7 Drawing software systems

- **Zoom levels.** Simon Brown's C4 model has four: context (your system and
  its users), containers (apps, databases), components, code. A good film zooms
  through them instead of cramming all four into one picture.
- **Concrete first, then abstract.** Show one real request going through, then
  generalise. Bret Victor's *Up and Down the Ladder of Abstraction* is the essay
  on this.
- **Time is a dimension.** A static architecture diagram can't show
  concurrency, ordering or waiting. That's exactly what motion adds: blocked
  threads stay still, a queue grows, a timeout ring closes.
- **No box-and-arrow wallpaper.** Kit's test: if you could swap the labels and
  the diagram would fit another product, choose a truer form (the actual UI,
  a real terminal, the real code diff, a physical metaphor).

---

## 4. Telling the story

### 4.1 Structures that work

- **And, But, Therefore** (Randy Olson): *"We have X, and Y. But Z goes wrong.
  Therefore we do W."* A three-beat backbone for a one-minute film.
- **Before → Replay → Receipt** (Kit's PR/bug arc): show the broken behaviour
  physically, rewind the same actors, replay it resolving, then zoom into the
  code diff as proof.
- **Context → Dual pipeline → Code receipt → Verdict** (Kit's comparison arc):
  the real problem, both designs side by side in motion, the code, the
  measured numbers.
- **Martini glass** (Segel and Heer): a guided, author-driven story first, then
  an open part where the viewer explores. A good model for presentations.

### 4.2 Show the failure first

People only care about a solution once they have *felt* the problem. In the
Tokio lesson: show the OS threads piling up and blocking before you show tasks.

### 4.3 Script before picture

Write the narration first and read it aloud. Plain sentences, real names and
numbers, no filler ("seamless", "robust", "here's the thing"). Then storyboard:
one rough sketch per beat with its source, path and sink. Only then animate.
Psychopomp enforces this order with narration-driven timing.

### 4.4 Pacing

- Leave 1.2–1.8 s of breathing room at the end of each section.
- Alternate dense and calm moments; contrast is what makes an impact feel big.
- One idea per beat. If a beat needs "and" to describe, it's two beats.

---

## 5. What to learn, in order

You don't need to learn drawing, After Effects, or 3D. You need trained eyes,
a vocabulary, and a tight loop between changing something and seeing it. Here
is a path, roughly a few weeks per stage at a relaxed pace.

### 5.1 Train your eyes (ongoing, start now)

- Collect references: save clips you like (Kit's films, 3Blue1Brown, Apple
  keynotes, Stripe and Linear product pages, The Pudding's visual essays).
- Study them slowly: step frame by frame, write down timing ("the box takes
  ~0.4 s, the text follows a beat later"). This is how animators learn.

### 5.2 Design basics (1–2 weeks)

- Contrast, repetition, alignment, proximity (Robin Williams' four principles).
- A type scale with two typefaces; a palette of neutrals plus one accent.
- *Refactoring UI* is the fastest route for a developer.

### 5.3 Animation fundamentals (2–3 weeks)

- The 12 principles (Alan Becker's series, then *The Illusion of Life*).
- Easing and springs (Josh Comeau's article, Apple's WWDC talk, Freya Holmér's
  Bézier video for the maths).
- Exercises in Psychopomp: modify `learn-spacing`; make one card bounce in
  well; make a packet arrival feel heavy, then light.

### 5.4 The small amount of maths that helps

- **Lerp**: `a + (b − a) · t`. Every animation is this with a curve applied to t.
- **Easing functions**: curves from 0 to 1 that reshape `t`.
- **Cubic Bézier curves**: what CSS easing and SVG paths are made of.
- **Damped springs**: position and velocity pulled toward a target with friction.
- **Vectors** for positions and directions; a little trigonometry for arcs.

`crates/psychopomp/src/math` and `motion.rs` implement all of these in readable
Rust. Freya Holmér's videos are the best visual explanations.

### 5.5 Visual explanation and data (2–3 weeks)

- *Storytelling with Data*, then *How Charts Lie*, then dip into Tufte.
- Exercise: take a chart from work and redo it with Knaflic's grey-plus-one-colour method.

### 5.6 Story and script (1–2 weeks)

- ABT; Kit's arcs in [STORY.md](../../.agents/skills/psychopomp/STORY.md).
- Exercise: write a 60-second script about one of your systems, read it aloud,
  time it.

### 5.7 Sound (a few days)

- Chion's synchresis; levels and LUFS; place three effects on contacts.

### 5.8 Make one real film (2–4 weeks)

Pick something you know deeply. Candidates from your own projects:

- **Threads to Tokio**: retell a section of the Effect Institute lesson on the
  Stage, with blocked threads going still and tasks hopping between workers.
- **forge**: an idea becoming a deployed app (repo, cluster, database, URL).
- **llar**: a Telegram message travelling through Temporal to Managed Agents
  and back.

Keep it to 60–90 seconds. Follow Kit's loop: facts, script, voice, choreography,
contact sheets, short clips, full render.

### 5.9 Learn other tools for comparison

- **Motion Canvas** (TypeScript, generators, live editor): the closest
  relative; great for learning because its editor shows the timeline.
- **Manim** (Python, 3Blue1Brown's engine): best for maths.
- **Remotion** (React to video): if you'd rather use web skills.
- **After Effects / Cavalry / Rive**: the professional GUI tools. Not needed,
  but motion-design tutorials use them, and the ideas transfer.

---

## 6. Resources

Ranked for one goal: explaining systems and data with motion, starting with
little design background. Work through Tier 1 in order; it is about 30–40 hours
in total. Links were checked in December 2026; books are listed with author and
year so you can find any edition.

### Tier 1: read or watch these for sure, in this order

1. **Cole Nussbaumer Knaflic, *Storytelling with Data* (2015).** Book. Deciding
   what to show, removing clutter, highlighting the one thing, and turning
   data into a story. If you read only one book, read this one.
2. **Kit's motion rules in this repo:**
   [explainer-motion](../../.agents/skills/explainer-motion/SKILL.md),
   [TECHNIQUES.md](../../.agents/skills/explainer-motion/TECHNIQUES.md) and
   [STORY.md](../../.agents/skills/psychopomp/STORY.md). Free, about an hour.
   The exact style you want to make, with numbers. Sections 1 and 2 of this
   guide explain them.
3. **Robin Williams, *The Non-Designer's Design Book*.** Book, short. Contrast,
   repetition, alignment and proximity: the four principles behind every clean
   frame. Written for people who think they can't design.
4. **Alan Becker, *12 Principles of Animation*** (YouTube series, about an hour).
   Every classic animation principle in a couple of minutes each.
5. **Springs:** Josh Comeau's
   [A Friendly Introduction to Spring Physics](https://www.joshwcomeau.com/animation/a-friendly-introduction-to-spring-physics/)
   and Apple's [Animate with springs (WWDC23)](https://developer.apple.com/videos/play/wwdc2023/10158/).
   Free, about an hour together. Springs are how Kit's work moves.
6. **Edward Tufte, *Visual Explanations* (1997).** Book. How to show cause,
   motion and process in images: the most explainer-relevant of Tufte's books.
7. **Scott McCloud, *Understanding Comics* (1993).** Book, a comic. How a
   sequence of images tells a story and how time becomes space: training for
   storyboarding.

### Tier 2: next, they will change how you work

8. **Bret Victor, [Up and Down the Ladder of Abstraction](https://worrydream.com/LadderOfAbstraction/)
   (2011).** Free interactive essay. Concrete example first, then generalise:
   the way to explain a system.
9. **Alberto Cairo, *How Charts Lie* (2019).** Book. Honest charts and how to
   read and avoid misleading ones.
10. **Randy Olson, *Houston, We Have a Narrative* (2015).** Book. The "And, But,
    Therefore" structure for scripts.
11. **Simon Brown, [the C4 model](https://c4model.com).** Free site. Zoom levels
    for software diagrams: context, containers, components, code.
12. **Mike Bostock, [Visualizing Algorithms](https://bost.ocks.org/mike/algorithms/)
    (2014) and [Object Constancy](https://bost.ocks.org/mike/constancy/) (2012).**
    Free essays. Animating processes, and keeping identity when data changes.
13. **Freya Holmér, *The Beauty of Bézier Curves*** ([YouTube](https://youtu.be/aVwxzDHniEw)).
    Free. The maths behind easing curves and paths, made visual.
14. **Claus Wilke, *Fundamentals of Data Visualization* (2019),
    [free online](https://clauswilke.com/dataviz/).** Keep it as a reference for
    choosing and fixing charts rather than reading it cover to cover.
15. **Hans Rosling, *The best stats you've ever seen* (TED, 2006).** Free. The
    classic example of animated data told as a story.
16. **Austin Shaw, *Design for Motion* (2nd ed., 2019).** Book. Motion-design
    craft: composition, type, storyboards, styleframes.
17. **Adam Wathan & Steve Schoger, *Refactoring UI*.** Book. Practical design
    tactics for developers: spacing, hierarchy, colour, depth.

### Tier 3: deeper, when a topic grabs you

- **Animation:** Frank Thomas & Ollie Johnston, *The Illusion of Life* (1981),
  where the 12 principles come from; Richard Williams, *The Animator's Survival
  Kit* (2001), timing and spacing taught by drawing; Val Head, *Designing
  Interface Animation* (2016).
- **Product motion:** Emil Kowalski, [animations.dev](https://animations.dev/learn)
  (paid course) and his free article
  [*Great animations*](https://emilkowal.ski/ui/great-animations).
- **Impact and "feel":** Martin Jonasson & Petri Purho, *Juice it or Lose it*
  ([GDC Vault](https://gdcvault.com/play/1016487/)), and Jan Willem Nijman,
  *The Art of Screenshake*. Game talks; explainers use the same tricks with
  more restraint.
- **Sound:** Michel Chion, *Audio-Vision: Sound on Screen* (2nd ed. 2019).
- **Data, in depth:** Tufte, *The Visual Display of Quantitative Information*
  (1983) and *Envisioning Information* (1990); Cairo, *The Functional Art*
  (2012) and *The Truthful Art* (2016); Tamara Munzner, *Visualization Analysis
  and Design* (2014).
- **Presenting and story:** Nancy Duarte, *DataStory* (2019) and *Resonate*
  (2010); Dan Roam, *The Back of the Napkin* (2008); Pixar in a Box, *The Art of
  Storytelling* (free on Khan Academy); Walter Murch, *In the Blink of an Eye*.
- **Type and colour:** Ellen Lupton, *Thinking with Type*; Josef Albers,
  *Interaction of Color*.
- **Craft tutorials:** School of Motion and Ben Marriott (mostly After Effects).
- **Papers:** Cleveland & McGill, *Graphical Perception* (1984); Heer &
  Robertson, *Animated Transitions in Statistical Data Graphics* (2007); Segel &
  Heer, *Narrative Visualization: Telling Stories with Data* (2010); Bret
  Victor, *Explorable Explanations* and the talk *Inventing on Principle* (2012).

### All the time: people and sites to study

Watch, then step through frame by frame and write down what you see.

- **Kit Langton**: Effect Institute (our fork) and the films in this repo.
- **3Blue1Brown** (Grant Sanderson) and **[Manim](https://docs.manim.community)**.
- **aarthificial** and **[Motion Canvas](https://motioncanvas.io)**.
- **[Bartosz Ciechanowski](https://ciechanow.ski)**: interactive explanations of
  mechanical and physical things; the gold standard.
- **[Red Blob Games](https://www.redblobgames.com)** (Amit Patel): interactive
  algorithm explanations.
- **[The Pudding](https://pudding.cool)**: visual essays with data.
- **[Nicky Case](https://ncase.me)**: playable explanations.
- **Tools:** [easings.net](https://easings.net) and
  [cubic-bezier.com](https://cubic-bezier.com) to see and tweak curves.

---

## 7. Running the lessons

### Where they are

| Lesson | Source (edit this) | What running it writes |
| --- | --- | --- |
| Timing and spacing | [`scenes/learn-spacing/src/main.rs`](../../scenes/learn-spacing/src/main.rs) | `target/learn-spacing.json` |
| Choreography | [`scenes/learn-choreography/src/main.rs`](../../scenes/learn-choreography/src/main.rs) | `target/learn-choreography.json` |
| Kit's hello example | [`scenes/hello/src/main.rs`](../../scenes/hello/src/main.rs) | `target/hello.json` |

Each lesson is a tiny Rust program. Running it doesn't draw anything; it writes
a Scene Plan (JSON). The `psychopomp` renderer or Studio then plays that plan.

### Set up once

You need Git, a Rust toolchain from [rustup.rs](https://rustup.rs), and a GPU.

- **macOS** (what Kit tests on): that's all for watching. For MP4 export, also
  `brew install ffmpeg`.
- **Linux:** also install the keyboard library and a Vulkan driver, for example
  `sudo apt install libxkbcommon-dev mesa-vulkan-drivers`, and FFmpeg for MP4.

```sh
git clone https://github.com/pvalletbo/psychopomp
cd psychopomp
git checkout learn-motion-graphics
```

The first build compiles a few hundred crates and takes a while. Later runs are fast.

### Watch a lesson in Studio

```sh
cargo run -p psychopomp-learn-spacing                                   # write the plan (under a second)
cargo run --release -p psychopomp-studio -- --plan target/learn-spacing.json
```

Studio opens a window with the animation and a scrubber:

| Key | Action |
| --- | --- |
| Space | Play / pause |
| R | Replay from the start |
| ← / → | Step one frame back / forward (this is how animators study motion) |
| S | Toggle motion blur |
| ⌘⇧K | Show the tuning knobs (macOS) |

The same works for `learn-choreography` and `hello`; change the names.

### The edit loop

1. Change something in the lesson's `main.rs`.
2. Run `cargo run -p psychopomp-learn-spacing` again to rewrite the plan.
3. Close Studio and open it again (it doesn't reload a changed plan by itself).

### Make a video or stills

```sh
cargo run --release -- plan render target/learn-choreography.json output/choreography.mp4 --theme neutral
cargo run --release -- plan onion target/learn-spacing.json 0.4:1.8:0.1 output/onion.png --theme neutral
cargo run --release -- plan strip target/learn-choreography.json 0.35,0.6,1.0,1.3,1.8,2.4,3.5,4.0 \
  output/strip.png --cols 4 --width 640 --shutter --theme neutral
```

`plan render` needs FFmpeg with `libx264`; `plan onion` and `plan strip` don't.
(`plan present` isn't for these lessons: it plays scenes that declare
presentation steps, like Kit's `interactive-showcase`.)

### Things to try, in order

1. In `learn-spacing`, change `MOVE_SECONDS` to 0.4 and 2.0. Which curves still
   feel good at each speed?
2. Give the bouncy spring 0.6 bounce. When does lively become silly?
3. In `learn-choreography`, replace `STAGGER` in the `stagger(...)` call with
   `millis(40)`, then `millis(400)`. Find the point where it stops reading as
   one group.
4. Add a reply that travels back from the API to the client once the
   database has answered: declare
   `StageElement::packet("good-reply", "good-wire-1").reversed()`, send it at
   `reply_after(answered)`, and `land` it on `good-client`.
5. Add a camera: `stage.camera()` has `establish`, `frame`, `follow` and
   `push_in`. Push in on the database when the query lands.
