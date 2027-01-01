//! Equalizer presets and the little that is kept on disk. Presets live in this app,
//! not on the headphones: the headphones only hold the one curve they are playing.

use std::fs;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub struct Preset {
    pub name: String,
    pub note: String,
    /// Tenths of a dB per band.
    pub gains: Vec<i8>,
    pub builtin: bool,
    /// The heading it is listed under.
    pub group: &'static str,
}

/// The heading for presets the user saved.
pub const YOURS: &str = "yours";

/// Curves for the five-band equalizer, written for this app: group, name, note, and
/// the gain of each band in tenths of a dB, lowest band first.
///
/// They are written for what the bands were measured to do (`bands.rs`), not for the
/// frequencies the headphones report: a low shelf below about 120 Hz, a bell at 215 Hz,
/// a wide bell at 1.1 kHz, a bell at 4.2 kHz that gives two thirds of what is set on
/// it, and a high shelf above about 5.9 kHz. The tests at the foot of this file hold
/// each curve to what its note promises, on those bands.
///
/// The shapes are measured; the taste is not. These are starting points by ear and by
/// reasoning. They assume what reviews agree on about these headphones, a bass-forward
/// stock tuning, so they add less bass than a curve for a neutral headphone would.
const BUILTIN: [(&str, &str, &str, [i8; 5]); 34] = [
    ("tone", "Flat", "no change", [0, 0, 0, 0, 0]),
    ("tone", "Warm", "fuller lows, soft top", [30, 15, 0, -15, -15]),
    // The shelf does the work; a little at 215 Hz carries the weight into the low mids.
    ("tone", "Bass", "low-end weight", [50, 10, 0, 0, 0]),
    // The wide middle band and the 4.2 kHz bell together lift 700 Hz to 4 kHz, where
    // voices are understood; the shelf stays at zero so sibilance is not raised.
    ("tone", "Vocal", "voices forward", [-20, 0, 25, 20, 0]),
    ("tone", "Bright", "more treble detail", [0, 0, 0, 20, 20]),
    ("tone", "Loudness", "gentle V shape", [40, 10, -10, 25, 25]),
    ("tone", "Night", "less bass, clear voices", [-30, 0, 15, 10, 0]),
    // Layered, reverb-heavy and quiet-to-loud: depth for pads and sub-bass, the low
    // mids thinned so the wash stays clear, soft vocals left alone, a lifted top.
    ("music", "Post-rock", "dream pop, ambient", [15, -15, 0, 15, 15]),
    // Sub-bass carries the track and the voice has to stay in front of it: weight at
    // the bottom, mud out, a little presence for consonants and hi-hats.
    ("music", "Rap", "deep sub, clear voice", [35, -10, 5, 15, 10]),
    // Tape-era records are light below the kick and live in the mids: body and
    // warmth added, guitars and voices brought forward, the top left alone.
    ("music", "Classic rock", "warm, guitars forward", [20, 10, 15, 10, 0]),
    // Dense, loud modern masters: punch kept tight, the crowded low mids pulled
    // back, bite for distorted guitars from the 4.2 kHz bell.
    ("music", "Alt rock", "tight lows, bite", [25, -15, 5, 30, 10]),
    // An orchestra wants the headphone out of the way: the stock bass lift taken
    // down, the mids untouched, strings and the air of the hall brought up gently.
    ("music", "Classical", "less bass, clear strings", [-20, -10, 0, 15, 15]),
    // Polished, loud and voice-led: the low mids trimmed so the voice sits clear of
    // the bass, presence and a little sparkle on top. The stock bass is left to work.
    ("music", "Pop", "polished voice, sparkle", [15, -10, 15, 15, 20]),
    // Smooth rather than punchy: a round low end and body in the low mids, the voice
    // forward and nothing added at the top, where it would only turn hard.
    ("music", "R&B", "smooth lows, silky voice", [35, 10, 10, -5, 0]),
    // Double kicks and palm-muted riffs: the low mids pulled well back so the kick
    // stays a click and not a boom, the most bite from the 4.2 kHz bell of any
    // music curve, a little top for cymbals.
    ("music", "Metal", "tight kicks, riff bite", [20, -25, -5, 40, 15]),
    // Recorded in a room, with an upright bass that lives above the sub: the shelf
    // down a little, the low mids and the wide middle up for wood and brass, air for
    // ride cymbals.
    ("music", "Jazz", "upright bass, horns", [-10, 15, 10, 5, 15]),
    // Folk, country and singer-songwriter: the body of the guitar and the voice up
    // front, the stock bass lift taken down a little, a touch of string detail.
    ("music", "Acoustic", "folk, country, guitars", [-10, 5, 15, 15, 10]),
    // The bass line is the melody: weight at the bottom and in the low mids, the
    // middle eased back, the top relaxed.
    ("music", "Reggae", "bass lines, laid back", [35, 15, -10, -5, 5]),
    // Study beats are meant to be soft: warm and full below, the top rolled off so
    // vinyl crackle and hats never tire the ear.
    ("music", "Lo-fi", "dusty, warm, soft top", [20, 15, 5, -15, -30]),
    // The dance floor. What these share: the kick and the sub carry the track, so the
    // shelf comes up, though less than on a neutral headphone; the 215 Hz bell is the
    // one that decides whether the kick is tight or boomy, and the top shelf carries
    // hats, risers and the air of a pad. They differ in how far each goes.
    //
    // Big-room and festival tracks: a big shelf and a bright top, with the low mids
    // cleared so the drop hits clean.
    ("electronic", "EDM", "big drops, bright leads", [40, -10, -5, 15, 20]),
    // A rounder kick than techno and an open, swinging top: the low mids kept, a lift
    // for hats and shakers.
    ("electronic", "House", "warm kick, open hats", [30, 5, -5, 10, 15]),
    // A hard, driving kick: the strongest cut at 215 Hz so it stays tight at speed,
    // bite in the upper mids for percussion and acid lines.
    ("electronic", "Techno", "driving kick, tight lows", [40, -20, -5, 20, 10]),
    // Supersaw leads and long pads: the middle up for the lead, the most air of the
    // group, the sub kept moderate so the breakdowns stay open.
    ("electronic", "Trance", "soaring leads, airy pads", [25, -10, 10, 10, 25]),
    // Fast breaks over a rolling sub: deep weight, the middle eased back so the
    // reese bass and the breaks do not crowd each other, snap at the top.
    ("electronic", "Drum & bass", "rolling sub, crisp breaks", [45, -5, -10, 20, 15]),
    // Sub drops are the point: the deepest shelf of any curve here, and the middle
    // eased so the drop has room. The top is barely touched.
    ("electronic", "Dubstep", "the deepest sub", [55, 0, -15, 10, 5]),
    // Analog-style synths and gated drums: warm bass and low mids, the middle dipped,
    // a glossy top.
    ("electronic", "Synthwave", "warm bass, glossy top", [25, 10, -5, 5, 20]),
    // The games. What they share: rumble masks the quiet sounds that give a position
    // away, and these headphones add bass of their own, so the shelf at the bottom
    // comes down; steps, reloads and the cues that say where a sound is live from about
    // 1 to 5 kHz, so the middle band and the 4.2 kHz bell come up. That bell gives two
    // thirds of what is set, which is why its numbers are the largest here. The shelf
    // at the top stays low: it would raise hiss and the crack of every shot, not steps.
    // How far each curve goes depends on the game's mix.
    //
    // For any shooter without a curve of its own.
    ("games", "Footsteps", "any shooter, thin lows", [-40, -15, 25, 40, 5]),
    // Sound is the game, and it uses the whole range: steps thud on wood and splash in
    // water, crows, chains and glass give a position away, and how far off a shot was
    // is told by its boom and its echo. The gentlest curve here: a little rumble out,
    // the low mids kept, the middle up, and no treble shelf, because the guns are loud.
    ("games", "Hunt: Showdown", "traps, steps, far shots", [-20, 5, 20, 15, 0]),
    // Steps are heavy and sit lower than in most shooters, and a shot is placed by
    // its crack and its thump together: the low mids are kept and lifted a little,
    // the middle comes up the most, vehicles and the bombing lose some rumble.
    ("games", "PUBG", "steps, shot direction", [-25, 10, 30, 20, 0]),
    // The busiest mix of the four: explosions, streaks and aircraft bury quiet steps.
    // The strongest cut below, low mids included, and the most lift where steps are.
    ("games", "Call of Duty", "steps over explosions", [-45, -20, 20, 50, 10]),
    // Buildings come down all match long. Between the last two: the rumble of
    // destruction down, steps, gadgets and their beeps up.
    ("games", "The Finals", "cues over destruction", [-35, -10, 25, 35, 5]),
    // Films, shows and video. Dialogue is the thing most often lost: it lives in the
    // wide middle band and the 4.2 kHz bell, so both come up, and the 215 Hz bell
    // comes down because boomy rooms and cheap microphones put their mud there.
    //
    // A film mix is wide: dialogue lifted, the effects and the score keep their weight.
    ("video", "Movie", "dialogue, big effects", [25, -10, 20, 10, 0]),
    // Streamed series are mixed for television speakers and often mumbled: the most
    // dialogue lift of the three, the low end eased so the score does not bury it.
    ("video", "Series", "mumbled lines clearer", [-10, -10, 25, 20, 0]),
    // Speech from all sorts of microphones: voices up, room boom down, and the top
    // trimmed a little so hiss and harsh esses on cheap microphones are softer.
    ("video", "YouTube", "voices clear, less hiss", [-15, -5, 20, 10, -10]),
];

pub fn builtin_presets() -> Vec<Preset> {
    BUILTIN.iter().map(|(group, name, note, gains)| Preset { name: (*name).into(), note: (*note).into(), gains: gains.to_vec(), builtin: true, group }).collect()
}

/// Where this app keeps its files: `~/.config/mo4` on Linux, beside the exe on Windows.
pub fn config_dir() -> Option<PathBuf> {
    if cfg!(windows) {
        return std::env::current_exe().ok()?.parent().map(PathBuf::from);
    }
    let base = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|p| p.is_absolute()).or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".config")))?;
    Some(base.join("mo4"))
}

pub fn parse_presets(text: &str) -> Vec<Preset> {
    text.lines()
        .filter_map(|line| {
            let (name, values) = line.split_once('=')?;
            let name = name.trim();
            if name.is_empty() || name.starts_with('#') {
                return None;
            }
            let gains: Option<Vec<i8>> = values.split(',').map(|v| parse_db(v.trim())).collect();
            Some(Preset { name: name.into(), note: "saved by you".into(), gains: gains.filter(|g| !g.is_empty())?, builtin: false, group: YOURS })
        })
        .collect()
}

pub fn format_presets(presets: &[Preset]) -> String {
    let mut out = String::from("# MO4 equalizer presets: name = gain per band in dB\n");
    for p in presets.iter().filter(|p| !p.builtin) {
        let gains: Vec<String> = p.gains.iter().map(|g| format!("{:.1}", f32::from(*g) / 10.0)).collect();
        out.push_str(&format!("{} = {}\n", p.name, gains.join(", ")));
    }
    out
}

/// A gain in dB as text ("-3.5", "+2") to tenths of a dB.
pub fn parse_db(s: &str) -> Option<i8> {
    let v: f32 = s.trim_start_matches('+').parse().ok()?;
    let tenths = (v * 10.0).round();
    (-128.0..=127.0).contains(&tenths).then_some(tenths as i8)
}

/// Built-in presets followed by the user's own. An error means the user's file is there
/// but could not be read, so nothing may be written over it.
pub fn read_presets() -> Result<Vec<Preset>, String> {
    let mut all = builtin_presets();
    let text = match config_dir().map(|d| fs::read_to_string(d.join("presets.txt"))) {
        Some(Ok(text)) => text,
        Some(Err(e)) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.to_string()),
        _ => String::new(),
    };
    for p in parse_presets(&text) {
        if !all.iter().any(|b| b.name.eq_ignore_ascii_case(&p.name)) {
            all.push(p);
        }
    }
    Ok(all)
}

/// The same, with only the built-in ones if the file cannot be read.
pub fn load_presets() -> Vec<Preset> {
    read_presets().unwrap_or_else(|_| builtin_presets())
}

pub fn save_presets(presets: &[Preset]) -> Result<(), String> {
    let dir = config_dir().ok_or("No place to keep presets")?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    fs::write(dir.join("presets.txt"), format_presets(presets)).map_err(|e| e.to_string())
}

/// Which plate the window was last given, as its name: kept beside the presets.
pub fn load_look() -> Option<String> {
    fs::read_to_string(config_dir()?.join("look.txt")).ok()
}

pub fn save_look(name: &str) -> Result<(), String> {
    let dir = config_dir().ok_or("no place to keep it")?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    fs::write(dir.join("look.txt"), format!("{name}\n")).map_err(|e| e.to_string())
}

/// How strongly presets are applied, in percent: the choices, weakest first. The curves
/// themselves stay as written; 100 is a curve as its table has it.
pub const STRENGTHS: [u16; 7] = [50, 75, 100, 125, 150, 175, 200];
pub const FULL_STRENGTH: u16 = 100;

/// "150" or "150%", if it is one of the choices.
pub fn parse_strength(s: &str) -> Option<u16> {
    let s = s.trim();
    s.strip_suffix('%').unwrap_or(s).parse().ok().filter(|v| STRENGTHS.contains(v))
}

/// The strength last chosen, kept beside the presets; 100 when there is none.
pub fn load_strength() -> u16 {
    config_dir().and_then(|d| fs::read_to_string(d.join("strength.txt")).ok()).and_then(|s| parse_strength(&s)).unwrap_or(FULL_STRENGTH)
}

pub fn save_strength(percent: u16) -> Result<(), String> {
    let dir = config_dir().ok_or("no place to keep it")?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    fs::write(dir.join("strength.txt"), format!("{percent}\n")).map_err(|e| e.to_string())
}

/// The most a curve can be multiplied by before one of its bands leaves the range the
/// headphones take. Infinite for a flat curve.
fn headroom(gains: &[i8], min: i8, max: i8) -> f32 {
    gains.iter().filter(|g| **g != 0).map(|g| f32::from(if *g > 0 { max } else { min }) / f32::from(*g)).fold(f32::INFINITY, f32::min).max(0.0)
}

/// A curve at a strength. It grows as a whole until its largest band is at the edge of
/// the range and then stops: cutting off only that band would change the curve's shape.
pub fn scaled(gains: &[i8], percent: u16, min: i8, max: i8) -> Vec<i8> {
    let by = (f32::from(percent) / 100.0).min(headroom(gains, min, max));
    gains.iter().map(|g| (f32::from(*g) * by).round() as i8).collect()
}

/// The percentage a curve stops at, if the strength asks for more than it has room for.
pub fn held_at(gains: &[i8], percent: u16, min: i8, max: i8) -> Option<u16> {
    let most = headroom(gains, min, max) * 100.0;
    (f32::from(percent) > most).then_some(most as u16)
}

pub fn find_preset<'a>(presets: &'a [Preset], name: &str) -> Option<&'a Preset> {
    presets.iter().find(|p| p.name.eq_ignore_ascii_case(name))
}

/// The wall clock as HH:MM:SS, local time.
pub fn clock() -> String {
    #[cfg(target_os = "linux")]
    {
        let mut tm: libc::tm = unsafe { std::mem::zeroed() };
        let now = unsafe { libc::time(std::ptr::null_mut()) };
        unsafe { libc::localtime_r(&now, &mut tm) };
        format!("{:02}:{:02}:{:02}", tm.tm_hour, tm.tm_min, tm.tm_sec)
    }
    #[cfg(windows)]
    {
        let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
        format!("{:02}:{:02}:{:02}", t.wHour, t.wMinute, t.wSecond)
    }
    #[cfg(not(any(target_os = "linux", windows)))]
    {
        let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() % 86_400);
        format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_round_trip() {
        let mut all = builtin_presets();
        all.push(Preset { name: "Mine".into(), note: "saved by you".into(), gains: vec![15, -35, 0, 60, -60], builtin: false, group: YOURS });
        let text = format_presets(&all);
        assert!(!text.contains("Flat"));
        assert_eq!(parse_presets(&text), vec![all.last().unwrap().clone()]);
    }

    #[test]
    fn parses_gains() {
        assert_eq!(parse_db("+2"), Some(20));
        assert_eq!(parse_db("-3.5"), Some(-35));
        assert_eq!(parse_db("0.04"), Some(0));
        assert_eq!(parse_db("loud"), None);
        assert_eq!(parse_db("40"), None);
    }

    #[test]
    fn strength_scales_a_curve_and_keeps_its_shape() {
        let rap = [35, -10, 5, 15, 10];
        assert_eq!(scaled(&rap, 100, -60, 60), rap);
        assert_eq!(scaled(&rap, 150, -60, 60), [53, -15, 8, 23, 15]);
        assert_eq!(scaled(&rap, 50, -60, 60), [18, -5, 3, 8, 5]);
        // Twice 3.5 dB is past the range, so every band stops growing together.
        assert_eq!(scaled(&rap, 200, -60, 60), [60, -17, 9, 26, 17]);
        assert_eq!(held_at(&rap, 200, -60, 60), Some(171));
        assert_eq!(held_at(&rap, 150, -60, 60), None);
        // A cut can be the band that runs out first.
        assert_eq!(scaled(&[10, -40], 200, -60, 60), [15, -60]);
        assert_eq!(scaled(&[0; 5], 200, -60, 60), [0; 5]);
        assert_eq!(held_at(&[0; 5], 200, -60, 60), None);
    }

    /// The window finds the preset in use by its scaled curve, so no two may meet.
    #[test]
    fn builtin_presets_are_distinct_and_in_range_at_every_strength() {
        let all = builtin_presets();
        for percent in STRENGTHS {
            let curves: Vec<_> = all.iter().map(|p| scaled(&p.gains, percent, -60, 60)).collect();
            for (i, a) in curves.iter().enumerate() {
                assert!(a.iter().all(|g| (-60..=60).contains(g)), "{} at {percent}%", all[i].name);
                for (j, b) in curves.iter().enumerate().skip(i + 1) {
                    assert_ne!(a, b, "{} and {} at {percent}%", all[i].name, all[j].name);
                }
            }
        }
    }

    #[test]
    fn parses_strengths() {
        assert_eq!(parse_strength("150"), Some(150));
        assert_eq!(parse_strength(" 75%\n"), Some(75));
        assert_eq!(parse_strength("110"), None);
        assert_eq!(parse_strength("loud"), None);
        assert!(STRENGTHS.contains(&FULL_STRENGTH));
    }

    #[test]
    fn builtin_curves_stay_inside_six_db() {
        for p in builtin_presets() {
            assert!(p.gains.iter().all(|g| (-60..=60).contains(g)), "{}", p.name);
        }
    }

    /// What each curve does on the bands as they were measured, in dB at a frequency.
    fn at(name: &str, hz: f32) -> f32 {
        let all = builtin_presets();
        heard(&find_preset(&all, name).unwrap_or_else(|| panic!("{name}")).gains, hz)
    }

    fn heard(gains: &[i8], hz: f32) -> f32 {
        let db: Vec<f32> = gains.iter().map(|g| f32::from(*g) / 10.0).collect();
        crate::bands::response(&crate::bands::MOMENTUM_4, &db, hz)
    }

    /// No curve stacks its bands into more than the equalizer's own 6 dB anywhere.
    #[test]
    fn builtin_curves_stay_inside_six_db_as_heard() {
        for p in builtin_presets() {
            for step in 0..=54 {
                let hz = 30.0 * 2f32.powf(step as f32 / 6.0);
                let db = heard(&p.gains, hz);
                assert!(db.abs() <= 6.0, "{} is {db:+.1} dB at {hz:.0} Hz", p.name);
            }
        }
    }

    #[test]
    fn tone_curves_do_what_their_notes_say() {
        assert!(at("bass", 50.0) > 4.0 && at("bass", 1000.0).abs() < 0.5);
        assert!(at("warm", 60.0) > 2.0 && at("warm", 8000.0) < -1.0);
        assert!(at("bright", 10000.0) > 1.5 && at("bright", 300.0).abs() < 0.3);
        // Voices: up where speech is understood, not at the top where it hisses.
        assert!(at("vocal", 1500.0) > 2.0 && at("vocal", 12000.0) < 0.5 && at("vocal", 60.0) < -1.0);
        assert!(at("night", 60.0) < -2.0 && at("night", 1500.0) > 1.0);
        // A V: both ends up, the middle down.
        assert!(at("loudness", 50.0) > 3.0 && at("loudness", 12000.0) > 2.0 && at("loudness", 1000.0) < 0.0);
        assert!(at("classic rock", 12000.0).abs() < 0.5, "the top is left alone");
    }

    /// The game curves: rumble down, the range of steps and reloads up, and more there
    /// than at the very top, where a lift would only raise hiss.
    #[test]
    fn game_curves_lift_cues_and_not_hiss() {
        for game in ["footsteps", "hunt: showdown", "pubg", "call of duty", "the finals"] {
            assert!(at(game, 60.0) < -1.5, "{game}: rumble");
            for hz in [1000.0, 2000.0, 4000.0] {
                assert!(at(game, hz) > 1.5, "{game}: {hz} Hz");
            }
            assert!(at(game, 12000.0) < at(game, 3000.0) - 1.0, "{game}: the top");
            assert!(at(game, 12000.0) < 1.5, "{game}: hiss");
        }
        // The order the notes give: Hunt the gentlest, Call of Duty the strongest.
        let reach = |game| at(game, 4000.0) - at(game, 60.0);
        assert!(reach("hunt: showdown") < reach("pubg") && reach("pubg") < reach("the finals"));
        assert!(reach("the finals") < reach("footsteps") && reach("footsteps") < reach("call of duty"));
    }

    /// The rest of the music curves, held to their notes.
    #[test]
    fn genre_curves_do_what_their_notes_say() {
        assert!(at("pop", 1000.0) > 1.0 && at("pop", 12000.0) > 1.5 && at("pop", 215.0) < 0.0);
        assert!(at("r&b", 60.0) > 3.0 && at("r&b", 12000.0).abs() < 0.5, "smooth: nothing added on top");
        assert!(at("metal", 215.0) < -1.5 && at("metal", 4000.0) > 2.0, "tight kick, riff bite");
        assert!(at("jazz", 215.0) > 1.0 && at("jazz", 50.0) < 0.0, "upright bass above the sub");
        assert!(at("acoustic", 1000.0) > 1.0 && at("acoustic", 60.0) < 0.0);
        assert!(at("reggae", 60.0) > 3.0 && at("reggae", 1000.0) < 0.0);
        assert!(at("lo-fi", 60.0) > 1.5 && at("lo-fi", 12000.0) < -2.0, "warm, soft top");
    }

    /// The dance curves: the sub carries the track, and each is held to what sets it
    /// apart within the group.
    #[test]
    fn electronic_curves_keep_the_kick_and_their_order() {
        let group = ["edm", "house", "techno", "trance", "drum & bass", "dubstep", "synthwave"];
        for name in group {
            assert!(at(name, 60.0) > 2.0, "{name}: sub");
            assert!(at(name, 60.0) > at(name, 1000.0) + 1.0, "{name}: the kick over the middle");
            assert_eq!(find_preset(&builtin_presets(), name).map(|p| p.group), Some("electronic"), "{name}");
        }
        let most = |f: &dyn Fn(&str) -> f32, winner: &str| {
            for name in group.iter().filter(|n| **n != winner) {
                assert!(f(winner) > f(name), "{winner} against {name}");
            }
        };
        most(&|n| at(n, 50.0), "dubstep");
        most(&|n| at(n, 12000.0), "trance");
        most(&|n| -at(n, 215.0), "techno");
        assert!(at("house", 215.0) > 0.0, "house keeps the low mids");
    }

    /// The video curves: dialogue up, the mud at 215 Hz down.
    #[test]
    fn video_curves_lift_dialogue() {
        for name in ["movie", "series", "youtube"] {
            assert!(at(name, 1000.0) > 1.5 && at(name, 2000.0) > 1.5, "{name}: dialogue");
            assert!(at(name, 215.0) < 0.0, "{name}: mud");
            assert_eq!(find_preset(&builtin_presets(), name).map(|p| p.group), Some("video"), "{name}");
        }
        assert!(at("movie", 60.0) > 1.5, "a film keeps its effects");
        assert!(at("series", 1000.0) > at("movie", 1000.0) && at("series", 1000.0) > at("youtube", 1000.0));
        assert!(at("youtube", 12000.0) < -0.5, "less hiss");
    }

    #[test]
    fn builtin_presets_are_distinct_and_findable() {
        let all = builtin_presets();
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                assert_ne!(a.name.to_lowercase(), b.name.to_lowercase());
                assert_ne!(a.gains, b.gains, "{} and {} are the same curve", a.name, b.name);
            }
        }
        assert_eq!(find_preset(&all, "classic rock").map(|p| p.group), Some("music"));
        assert!(find_preset(&all, "post-rock").is_some());
        for game in ["Hunt: Showdown", "pubg", "call of duty", "the finals", "footsteps"] {
            assert_eq!(find_preset(&all, game).map(|p| p.group), Some("games"), "{game}");
        }
    }
}
