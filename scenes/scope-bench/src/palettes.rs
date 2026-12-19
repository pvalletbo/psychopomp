//! Ten looks for the same shot. Each assigns inks by role: brightness
//! carries depth (the room dim, the props bright, the trace hottest), and the
//! characters take their own inks so they read as actors, not scenery. Each
//! look also sets the frame's post-processing: how much bloom, from what
//! brightness, and how much CRT (scanlines, curvature).

#[derive(Clone, Copy)]
pub struct Palette {
    pub name: &'static str,
    /// Backdrop light: a radial glow from `[0]` behind the scope to `[1]` at the edges.
    pub sky: [&'static str; 2],
    /// The fill that makes objects solid (occluding what is behind them).
    pub bg: &'static str,
    pub room: &'static str,
    pub room_opacity: f32,
    pub props: &'static str,
    pub graticule: &'static str,
    pub trace: &'static str,
    pub beam: &'static str,
    pub tubby: &'static str,
    pub heart: &'static str,
    pub ohm: &'static str,
    pub text: &'static str,
    pub bloom: f32,
    pub threshold: f32,
    pub scanlines: f32,
    pub curvature: f32,
    pub vignette: f32,
    pub grain: f32,
}

const CRT: Palette = Palette {
    name: "",
    sky: ["#0B2416", "#000000"],
    bg: "#000000",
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
    bloom: 0.9,
    threshold: 0.3,
    scanlines: 0.35,
    curvature: 0.08,
    vignette: 0.5,
    grain: 0.02,
};

pub const PALETTES: [Palette; 10] = [
    // 1. The moodboard's green, refined: amber signal, cyan heart, mint cast.
    Palette {
        name: "phosphor",
        ..CRT
    },
    // 2. An amber CRT: warm room, green signal.
    Palette {
        name: "amber",
        sky: ["#24140A", "#000000"],
        room: "#B86E1C",
        props: "#FFB347",
        graticule: "#7A4A12",
        trace: "#7CFF9E",
        beam: "#E9FFEE",
        tubby: "#FFE2B0",
        heart: "#6CF0FF",
        ohm: "#FFD08A",
        text: "#FFE2B0",
        ..CRT
    },
    // 3. Radar night: a blue room, a green scope trace, warm characters.
    Palette {
        name: "radar",
        sky: ["#0A1A33", "#000000"],
        room: "#3D7BC2",
        props: "#5CC8FF",
        graticule: "#1F4D7A",
        trace: "#7CFFB0",
        beam: "#E6FFF2",
        tubby: "#FFD27A",
        heart: "#FF6B5E",
        ohm: "#FF9E7A",
        text: "#CDEBFF",
        ..CRT
    },
    // 4. Signal station: teal room, aqua props, amber trace, cartoon cast.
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
        ..CRT
    },
    // 5. Ice: one cold white-cyan for everything, a single red heartbeat.
    Palette {
        name: "ice",
        sky: ["#0C1A22", "#000000"],
        room: "#7FA9BF",
        room_opacity: 0.35,
        props: "#CFF4FF",
        graticule: "#3F6B80",
        trace: "#FF4D5E",
        beam: "#FFD9DD",
        tubby: "#FFFFFF",
        heart: "#FF4D5E",
        ohm: "#CFF4FF",
        text: "#E6FAFF",
        scanlines: 0.25,
        ..CRT
    },
    // 6. Sunset: magenta room, orange props, cyan signal, a yellow cast.
    Palette {
        name: "sunset",
        sky: ["#2A0B24", "#000000"],
        room: "#C2407F",
        room_opacity: 0.4,
        props: "#FF8A4C",
        graticule: "#7A2E4C",
        trace: "#4CF0FF",
        beam: "#E8FDFF",
        tubby: "#FFE066",
        heart: "#FF4FA0",
        ohm: "#FFB0D0",
        text: "#FFE3D1",
        ..CRT
    },
    // 7. Synthwave: deep purple, hot pink props, cyan trace, heavy glow and a curved tube.
    Palette {
        name: "synthwave",
        sky: ["#2B0A4A", "#05000D"],
        room: "#8A4DFF",
        room_opacity: 0.5,
        props: "#FF4FD8",
        graticule: "#5A2A8A",
        trace: "#3DF5FF",
        beam: "#E6FFFF",
        tubby: "#FFE066",
        heart: "#3DF5FF",
        ohm: "#7CFFB2",
        text: "#FFD6F5",
        bloom: 1.3,
        threshold: 0.2,
        scanlines: 0.45,
        curvature: 0.14,
        ..CRT
    },
    // 8. Blueprint: drafting-paper blue, white lines, a yellow signal; no CRT, little glow.
    Palette {
        name: "blueprint",
        sky: ["#1D4C80", "#0D2A4A"],
        bg: "#163C66",
        room: "#BFD8F2",
        room_opacity: 0.4,
        props: "#F2F7FF",
        graticule: "#6F9BC8",
        trace: "#FFE066",
        beam: "#FFFFFF",
        tubby: "#FFFFFF",
        heart: "#FFE066",
        ohm: "#F2F7FF",
        text: "#F2F7FF",
        bloom: 0.25,
        threshold: 0.8,
        scanlines: 0.0,
        curvature: 0.0,
        vignette: 0.3,
        grain: 0.015,
    },
    // 9. Paper: completely different. Ink on cream like a notebook sketch,
    //    red signal, blue and orange cast; no glow, no CRT.
    Palette {
        name: "paper",
        sky: ["#F7F1E3", "#E9DFC9"],
        bg: "#F4EDDD",
        room: "#6B6255",
        room_opacity: 0.45,
        props: "#2A2620",
        graticule: "#B5AA94",
        trace: "#D63A2F",
        beam: "#8A1C14",
        tubby: "#2F5FD0",
        heart: "#E08A1E",
        ohm: "#D9661A",
        text: "#2A2620",
        bloom: 0.0,
        threshold: 1.0,
        scanlines: 0.0,
        curvature: 0.0,
        vignette: 0.15,
        grain: 0.03,
    },
    // 10. Mono: completely different the other way. Crisp white lines on
    //     pure black, one red accent, no tube effects: modern and minimal.
    Palette {
        name: "mono",
        sky: ["#0A0A0A", "#000000"],
        room: "#FFFFFF",
        room_opacity: 0.25,
        props: "#F2F2F2",
        graticule: "#555555",
        trace: "#FF3B30",
        beam: "#FFFFFF",
        tubby: "#FFFFFF",
        heart: "#FF3B30",
        ohm: "#FFFFFF",
        text: "#FFFFFF",
        bloom: 0.35,
        threshold: 0.7,
        scanlines: 0.0,
        curvature: 0.0,
        vignette: 0.2,
        grain: 0.0,
        ..CRT
    },
];

impl Palette {
    pub fn named(name: &str) -> Palette {
        PALETTES
            .into_iter()
            .find(|p| p.name == name)
            .unwrap_or_else(|| panic!("unknown palette '{name}'"))
    }

    /// The ink for an art element, by id.
    pub fn ink(&self, id: &str) -> &'static str {
        match id {
            "bench" => self.room,
            "graticule" => self.graticule,
            "trace" | "capsule-out" => self.trace,
            "beam" | "capsule-back" => self.beam,
            "wire-back" => self.graticule,
            "tubby-heart" => self.heart,
            _ if id.starts_with("tubby") => self.tubby,
            _ if id.starts_with("ohm") => self.ohm,
            _ => self.props,
        }
    }
}
