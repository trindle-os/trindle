//! Audio devices, volume and defaults, via pw-dump and wpctl.

use crate::toolkit::colour::paint as brush;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

use tiny_skia::{LineCap, PathBuilder, PixmapMut, Stroke, Transform};

use crate::common::audio::{self as devices, Choice, Devices, Kind, Offer};
use crate::common::run::{capture, have};
use crate::settings::ui::{dropdown, group, headline, line, missing, no_more, on, own_or_why, page, ran, Kit, Msg, Page, Raw};
use crate::toolkit::colour::Colour;
use crate::toolkit::theme;
use crate::toolkit::widget::{button, drawing, slider, switch, Length, Node};
use crate::toolkit::t;

const PICK: &str = "audio-device";
const TEST: &str = "audio-test";
const ASKED: &str = "audio-pipewire";
const HDMI: &str = "audio-hdmi";
/// How many times the page looks again for the output a card was set to give.
const LOOKS_FOR_NEW_OUTPUT: u32 = 6;
/// How long it waits between those looks.
const NEW_OUTPUT_WAIT: Duration = Duration::from_millis(400);
/// When the outputs are read again after a screen is plugged in or out.
const SCREEN_SOUND_LOOKS: [Duration; 2] = [Duration::from_millis(1500), Duration::from_millis(4000)];

/// A short two-note chime, written once to the scratch folder.
fn test_sound() -> std::io::Result<PathBuf> {
    sound_in(&crate::common::files::scratch())
}

fn sound_in(dir: &std::path::Path) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    let path = dir.join("trindle-test-sound.wav");
    if path.is_file() {
        return Ok(path);
    }
    let rate: u32 = crate::common::sounds::RATE;
    let total = (rate as f64 * 0.9) as u32;
    let mut frames: Vec<u8> = Vec::with_capacity(total as usize * 4);
    for i in 0..total {
        let t = i as f64 / rate as f64;
        let mut v = 0.0;
        for (freq, start, length) in [(660.0, 0.0, 0.4), (880.0, 0.3, 0.6)] {
            if start <= t && t < start + length {
                let env = (-5.0 * (t - start)).exp() * ((t - start) * 200.0).min(1.0);
                v += 0.35 * env * (2.0 * std::f64::consts::PI * freq * (t - start)).sin();
            }
        }
        let s = (v.clamp(-1.0, 1.0) * 32000.0) as i16;
        frames.extend_from_slice(&s.to_le_bytes());
        frames.extend_from_slice(&s.to_le_bytes());
    }
    // 16-bit stereo WAV header.
    let mut wav = Vec::with_capacity(44 + frames.len());
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + frames.len() as u32).to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&rate.to_le_bytes());
    wav.extend_from_slice(&(rate * 4).to_le_bytes());
    wav.extend_from_slice(&4u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&(frames.len() as u32).to_le_bytes());
    wav.extend_from_slice(&frames);
    crate::common::files::write_whole(&path, &wav)?;
    Ok(path)
}

/// Live mic level from pw-record: peak of each 50 ms chunk. Nothing is stored.
struct Meter {
    child: Child,
    level: Arc<AtomicU32>,
}

impl Meter {
    // 50 ms at 16 kHz, 16-bit mono.
    const CHUNK: usize = 1600;

    fn start(target: i64) -> Option<Meter> {
        let mut child = Command::new("pw-record")
            .args(["--target", &target.to_string(), "--rate", "16000", "--channels", "1", "--format", "s16", "-"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let mut out = child.stdout.take()?;
        let level = Arc::new(AtomicU32::new(0));
        let shared = level.clone();
        std::thread::spawn(move || {
            let mut chunk = [0u8; Meter::CHUNK];
            let mut now = 0.0f64;
            while out.read_exact(&mut chunk).is_ok() {
                let peak = chunk.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]).unsigned_abs()).max().unwrap_or(0) as f64 / 32768.0;
                // sqrt so quiet speech registers without loud speech pinning the bar.
                let target = peak.sqrt();
                now = if target > now { target } else { now * 0.8 + target * 0.2 };
                shared.store((now as f32).to_bits(), Ordering::Relaxed);
            }
        });
        Some(Meter { child, level })
    }

    fn level(&self) -> f32 {
        f32::from_bits(self.level.load(Ordering::Relaxed))
    }

    fn stop(mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// What the Mute line says: for the microphones, that the ring's
/// microphone button has them all off, as unmuting here then does nothing.
fn mute_note(output: bool) -> &'static str {
    if !output && crate::common::in_use::microphone_off() {
        crate::common::in_use::microphone_off_note()
    } else {
        ""
    }
}

/// A device's name with what it is beside it, so "Sony WH-1000XM4 (Bluetooth)".
fn with_kind(label: &str, kind: Kind) -> String {
    let word = match kind {
        Kind::Bluetooth => t!("settings-audio-kind-bluetooth"),
        Kind::Hdmi => t!("settings-audio-kind-hdmi"),
        Kind::Usb => t!("settings-audio-kind-usb"),
        Kind::Headphones => t!("settings-audio-kind-headphones"),
        Kind::Speakers => t!("settings-audio-kind-speakers"),
        Kind::Other => return label.to_string(),
    };
    if label.to_lowercase().contains(&word.to_lowercase()) {
        return label.to_string();
    }
    t!("settings-audio-with-kind", name = label, kind = word).to_string()
}

/// One card: the speakers or the microphones.
#[derive(Default)]
struct Section {
    title: &'static str,
    target: &'static str,
    /// Every device, as (id, label).
    nodes: Vec<(i64, String)>,
    /// The one in use, when there is one.
    current: Option<i64>,
    /// Its name, for the sentence at the top.
    device: String,
    pct: f32,
    muted: bool,
    /// Once wpctl has said the volume, changes are sent to it.
    ready: bool,
    /// Whether the ring and the sentence show the level yet.
    told: bool,
    /// A drag sends many values; only the last one matters.
    round: u32,
    /// The volume and the mute last known to be in effect: what the slider
    /// and the switch go back to when a change is refused.
    real: (f32, bool),
    /// What the one in use is.
    kind: Kind,
    /// The speakers to offer in place of a Bluetooth output in use.
    speakers: Option<(i64, String)>,
    /// Connected Bluetooth devices with no sound output, in words.
    silent: String,
    /// Outputs a sound card can give once set to another use.
    offers: Vec<Offer>,
    /// Where the HDMI switch sends sound, on and off; None for both when
    /// there is no HDMI at all, and the switch is not shown.
    hdmi: Option<(Option<Choice>, Option<Choice>)>,
    /// The name of the HDMI output, under the switch.
    screen: String,
}

impl Section {
    /// What the Output card offers beside the list of outputs there now:
    /// the speakers in place of Bluetooth, outputs a card can give, and the
    /// HDMI switch with the screen's name.
    fn offered(&mut self, found: &Devices) {
        self.speakers = found.speakers().filter(|_| self.kind == Kind::Bluetooth).map(|n| (n.id, with_kind(&n.label, n.kind)));
        self.silent = crate::common::words_list::names(&found.bluetooth_silent);
        self.offers = found.offers.clone();
        self.hdmi = found.has_hdmi().then(|| (found.switch_to(true), found.switch_to(false)));
        self.screen = found.outputs.iter().find(|n| n.kind == Kind::Hdmi).map(|n| n.label.clone())
            .or_else(|| found.offers.iter().find(|o| o.kind == Kind::Hdmi).map(|o| o.label.clone()))
            .unwrap_or_default();
    }

    /// A change was refused: the slider and the switch show what is really
    /// in effect again.
    fn put_back(&mut self) {
        (self.pct, self.muted) = self.real;
    }
}

/// The key of a card's volume line, and of its mute line.
fn volume_key(at: usize) -> String {
    format!("audio-volume-{at}")
}

fn mute_key(at: usize) -> String {
    format!("audio-mute-{at}")
}

fn no_volume() -> &'static str {
    t!("settings-audio-no-volume")
}
fn no_mute() -> &'static str {
    t!("settings-audio-no-mute")
}
fn no_unmute() -> &'static str {
    t!("settings-audio-no-unmute")
}

enum State {
    Waiting,
    Missing,
    Failed,
    Found { no_output: bool },
}

pub struct Audio {
    state: State,
    sections: Vec<Section>,
    meter: Option<Meter>,
    /// Bumped on each load, so answers to an older one are let go.
    loads: u32,
    /// A card was set to give this output (its card and kind): once it is
    /// there it is chosen, with this many more looks before giving up, and
    /// the line that asked says how it went.
    wanted: Option<(Offer, u32, String)>,
    /// Bumped on each choice, so a card's answer to an older one awaits nothing.
    choices: u32,
}

impl Default for Audio {
    fn default() -> Self {
        Audio { state: State::Waiting, sections: Vec::new(), meter: None, loads: 0, wanted: None, choices: 0 }
    }
}

impl Audio {
    fn stop_meter(&mut self) {
        if let Some(m) = self.meter.take() {
            m.stop();
        }
    }

    fn load(&mut self, kit: &mut Kit) {
        self.loads += 1;
        if !have("pw-dump") || !have("wpctl") {
            self.stop_meter();
            self.sections.clear();
            self.state = State::Missing;
            return;
        }
        let at = self.loads;
        devices::list(kit.then::<Audio, Result<Devices, String>>(move |me, k, found| {
            if me.loads == at {
                me.got(k, found);
            }
        }));
    }

    fn got(&mut self, kit: &mut Kit, found: Result<Devices, String>) {
        self.stop_meter();
        self.sections.clear();
        let found = match found {
            Ok(found) => found,
            Err(err) => {
                // An output still awaited is let go, never chosen by a much later look.
                if let Some((_, _, key)) = self.wanted.take() {
                    kit.say(&key, t!("settings-audio-not-chosen"), false, false);
                }
                kit.say(ASKED, &own_or_why(&err, &[t!("common-audio-no-answer")], t!("settings-audio-not-read")), false, false);
                self.state = State::Failed;
                return;
            }
        };
        self.choose_wanted(kit, &found);
        self.state = State::Found { no_output: found.current_output().is_none() && found.offers.is_empty() };
        self.section(kit, "Output", &found.outputs, found.current_output(), "@DEFAULT_AUDIO_SINK@");
        if let Some(out) = self.sections.last_mut() {
            out.offered(&found);
        }
        self.section(kit, "Input", &found.inputs, found.current_input(), "@DEFAULT_AUDIO_SOURCE@");
    }

    fn section(&mut self, kit: &mut Kit, title: &'static str, nodes: &[devices::Node], current: Option<&devices::Node>,
               target: &'static str) {
        let at = self.sections.len();
        let output = title == "Output";
        let tagged = |n: &devices::Node| if output { with_kind(&n.label, n.kind) } else { n.label.clone() };
        self.sections.push(Section {
            title,
            target,
            nodes: nodes.iter().map(|n| (n.id, tagged(n))).collect(),
            current: current.map(|c| c.id),
            device: current.map(tagged).unwrap_or_default(),
            kind: current.filter(|_| output).map_or(Kind::Other, |c| c.kind),
            ..Section::default()
        });
        let Some(current) = current else { return };
        // Only while the page is open: a late answer must not start it.
        if title == "Input" && kit.current == "audio" {
            self.meter = Meter::start(current.id);
        }
        self.read_level(kit, at, target);
    }

    /// Asks what a card's volume really is and whether it is muted: as the
    /// card opens, and again when a change was refused, so the slider and
    /// the switch go back to what is in effect.
    fn read_level(&mut self, kit: &mut Kit, at: usize, target: &'static str) {
        let loads = self.loads;
        let done = kit.then::<Audio, (bool, String)>(move |me, _, (ok, out)| {
            if me.loads != loads {
                return;
            }
            let Some(s) = me.sections.get_mut(at) else { return };
            let level = out
                .split_once("Volume:")
                .and_then(|(_, rest)| rest.split_whitespace().next())
                .and_then(|v| v.parse::<f64>().ok());
            if let (true, Some(level)) = (ok, level) {
                s.pct = (level * 100.0).round() as f32;
                s.muted = out.contains("MUTED");
                s.real = (s.pct, s.muted);
            }
            s.told = true;
            s.ready = true;
        });
        capture(&["wpctl", "get-volume", target], None, move |ok, out, _| done((ok, out)));
    }

    /// The device list's choice: an output there now, then those a card can give.
    fn pick(&mut self, kit: &mut Kit, at: usize, choice: usize) {
        let Some(s) = self.sections.get(at) else { return };
        let picked = match s.nodes.get(choice) {
            Some(n) => Choice::Sink(n.0),
            None => match s.offers.get(choice - s.nodes.len()) {
                Some(o) => Choice::Card(o.clone()),
                None => return,
            },
        };
        self.choose(kit, format!("{PICK}-{at}"), picked);
    }

    /// The HDMI switch: sound to the screen's HDMI, or back to the speakers.
    fn hdmi(&mut self, kit: &mut Kit, at: usize, on: bool) {
        self.wanted = None;
        self.choices += 1;
        let Some((to, back)) = self.sections.get(at).and_then(|s| s.hdmi.clone()) else { return };
        match if on { to } else { back } {
            Some(choice) => self.choose(kit, HDMI.to_string(), choice),
            None => {
                kit.say(HDMI, t!("settings-audio-not-chosen"), false, false);
            }
        }
    }

    /// Plays sound through `choice`; a card is set to its new use first, and
    /// the output it then gives is chosen once PipeWire has made it.
    fn choose(&mut self, kit: &mut Kit, key: String, choice: Choice) {
        // A newer choice: an output still awaited is no longer wanted.
        self.wanted = None;
        self.choices += 1;
        let this = self.choices;
        let card = match choice {
            Choice::Sink(id) => {
                devices::set_default(id, kit.then::<Audio, Option<String>>(move |_, k, failed| {
                    k.settle(&key, failed.map_or(Ok(()), |e| Err(Raw(e))), t!("settings-audio-not-chosen"));
                    k.after::<Audio>(Duration::from_millis(250), |me, k| me.load(k));
                }));
                return;
            }
            Choice::Card(o) => o,
        };
        let (device, profile) = (card.device, card.profile);
        devices::set_profile(device, profile, kit.then::<Audio, Option<String>>(move |me, k, failed| me.card_set(k, this, card, key, failed)));
    }

    /// The card's answer to choice number `this`: its new output is awaited,
    /// unless it refused or something else has been chosen since, which wins.
    fn card_set(&mut self, kit: &mut Kit, this: u32, card: Offer, key: String, failed: Option<String>) {
        if let Some(e) = failed {
            kit.settle(&key, Err::<(), _>(Raw(e)), t!("settings-audio-not-chosen"));
            return;
        }
        if self.choices != this {
            return;
        }
        self.wanted = Some((card, LOOKS_FOR_NEW_OUTPUT, key));
        kit.after::<Audio>(NEW_OUTPUT_WAIT, |me, k| me.load(k));
    }

    /// While a card's new output is awaited: chooses it once there, or looks
    /// again a little later, and says so when it never comes.
    fn choose_wanted(&mut self, kit: &mut Kit, found: &Devices) {
        let Some((card, left, key)) = self.wanted.take() else { return };
        if let Some(n) = found.made(&card) {
            self.choose(kit, key, Choice::Sink(n.id));
            return;
        }
        if left == 0 {
            kit.say(&key, t!("settings-audio-not-chosen"), false, false);
            return;
        }
        self.wanted = Some((card, left - 1, key));
        kit.after::<Audio>(NEW_OUTPUT_WAIT, |me, k| me.load(k));
    }

    fn volume(&mut self, kit: &mut Kit, at: usize, value: f32) {
        let Some(s) = self.sections.get_mut(at) else { return };
        s.pct = value.round();
        if !s.ready {
            return;
        }
        s.told = true;
        s.round += 1;
        let round = s.round;
        kit.after::<Audio>(Duration::from_millis(60), move |me, k| {
            let Some(s) = me.sections.get(at) else { return };
            if s.round == round {
                let level = format!("{:.2}", s.pct / 100.0);
                let pct = s.pct;
                let back = me.changed(k, at, &volume_key(at), no_volume(), move |s| s.real.0 = pct);
                capture(&["wpctl", "set-volume", s.target, &level], None, move |ok, _, err| back(ran(ok, &err)));
            }
        });
    }

    fn mute(&mut self, kit: &mut Kit, at: usize, on: bool) {
        let Some(s) = self.sections.get_mut(at) else { return };
        s.muted = on;
        s.told = true;
        if s.ready {
            let target = s.target;
            let back = self.changed(kit, at, &mute_key(at), if on { no_mute() } else { no_unmute() }, move |s| s.real.1 = on);
            capture(&["wpctl", "set-mute", target, if on { "1" } else { "0" }], None, move |ok, _, err| back(ran(ok, &err)));
        }
    }

    /// What to hand a change to the volume or the mute: a refusal is said
    /// in red under its line, and the card is read again so the slider and
    /// the switch show what is really in effect.
    fn changed(&self, kit: &Kit, at: usize, key: &str, could_not: &'static str,
               took: impl FnOnce(&mut Section) + 'static) -> impl FnOnce(Result<(), Raw>) + 'static {
        let loads = self.loads;
        kit.settles_quietly::<Audio, (), Raw>(key, could_not, move |me, _, done| {
            if me.loads != loads {
                return;
            }
            let Some(s) = me.sections.get_mut(at) else { return };
            match done {
                Some(()) => took(s),
                None => s.put_back(),
            }
        })
    }

    fn play(&mut self, kit: &mut Kit, device: i64) {
        let Some(sound) = kit.settle_quietly(TEST, test_sound(), t!("settings-audio-test-failed")) else { return };
        let done = kit.settles::<Audio, (), Raw>(TEST, t!("settings-audio-test-failed"), no_more);
        capture(&["pw-play", "--media-role", crate::common::sounds::ROLE, "--target", &device.to_string(), &sound.to_string_lossy()], None, move |ok, _, e| done(ran(ok, &e)));
    }

    /// The sentence at the top, as things now stand.
    fn said(&self) -> String {
        match self.state {
            State::Missing => return t!("settings-audio-top-missing").into(),
            State::Failed => return t!("settings-audio-top-failed").into(),
            State::Found { no_output: true } => return t!("settings-audio-top-no-output").into(),
            _ => {}
        }
        let output = self.sections.iter().find(|s| s.title == "Output" && s.current.is_some() && s.told);
        let Some(s) = output else { return t!("settings-audio-top-listening").into() };
        let pct = s.pct.round();
        if s.muted {
            t!("settings-audio-top-muted", device = &s.device)
        } else if pct == 0.0 {
            t!("settings-audio-top-down", device = &s.device)
        } else {
            t!("settings-audio-top-playing", device = &s.device, percent = pct)
        }
    }

    fn section_card(&self, kit: &Kit, at: usize, s: &Section) -> Node<Msg> {
        let output = s.title == "Output";
        let (name, icon) = if output {
            (t!("settings-audio-out-title"), "audio-speakers-symbolic")
        } else {
            (t!("settings-audio-in-title"), "audio-input-microphone-symbolic")
        };
        let card = group(name).icon(if output && s.kind != Kind::Other { s.kind.icon() } else { icon });
        let key = format!("{PICK}-{at}");
        let mut labels: Vec<String> = s.nodes.iter().map(|n| n.1.clone()).collect();
        labels.extend(s.offers.iter().map(|o| with_kind(&o.label, o.kind)));
        let device_row = |chosen: Option<usize>| line(t!("settings-audio-device")).key(key.clone())
            .control(dropdown(&key, labels.clone(), chosen, if output { t!("settings-audio-out-device-name") } else { t!("settings-audio-in-device-name") }, move |i| {
                on::<Audio>(move |me, k| me.pick(k, at, i))
            })).node(kit);
        let hdmi_row = || s.hdmi.as_ref().map(|_| line(t!("settings-audio-hdmi")).sub(&s.screen).icon(Kind::Hdmi.icon()).key(HDMI)
            .control(switch(s.kind == Kind::Hdmi && s.current.is_some(), t!("settings-audio-hdmi-name"), move |b| on::<Audio>(move |me, k| me.hdmi(k, at, b))))
            .node(kit));
        if s.current.is_none() && !s.offers.is_empty() {
            return card.rows([Some(device_row(None)), hdmi_row()].into_iter().flatten().collect()).node(kit);
        }
        let Some(current) = s.current else {
            return card.rows(vec![line(if output { t!("settings-audio-out-none") } else { t!("settings-audio-in-none") })
                .sub(if output { t!("settings-audio-out-plug") } else { t!("settings-audio-in-plug") })
                .node(kit)]).node(kit);
        };
        let chosen = s.nodes.iter().position(|n| n.0 == current);
        let mut rows = vec![
            device_row(chosen),
            line(t!("settings-audio-volume")).sub(crate::common::words_list::percent(s.pct.round() as i64)).key(volume_key(at)).control(slider(s.pct, 0.0, 100.0, 1.0, if output { t!("settings-audio-out-volume-name") } else { t!("settings-audio-in-volume-name") }, move |v| {
                on::<Audio>(move |me, k| me.volume(k, at, v))
            }).width(Length::Fixed(220.0))).node(kit),
            line(t!("settings-audio-mute")).sub(mute_note(output)).key(mute_key(at))
                .control(switch(s.muted, if output { t!("settings-audio-out-mute-name") } else { t!("settings-audio-in-mute-name") }, move |b| on::<Audio>(move |me, k| me.mute(k, at, b))))
                .node(kit),
        ];
        if output {
            if let Some(row) = hdmi_row() {
                rows.insert(1, row);
            }
            if let Some((id, label)) = s.speakers.clone() {
                rows.insert(0, line(t!("settings-audio-bt-now")).icon(Kind::Bluetooth.icon())
                    .control(button(Kind::Speakers.icon(), t!("settings-audio-use-speakers", device = &label))
                        .on_press(on::<Audio>(move |me, k| {
                            if let Some(i) = me.sections.get(at).and_then(|s| s.nodes.iter().position(|n| n.0 == id)) {
                                me.pick(k, at, i)
                            }
                        }))).node(kit));
            }
            if !s.silent.is_empty() {
                rows.push(line(t!("settings-audio-bt-silent", names = &s.silent)).sub(t!("settings-audio-bt-silent-about"))
                    .icon(Kind::Bluetooth.icon()).node(kit));
            }
            rows.push(line(t!("settings-audio-test")).key(TEST)
                .control(button(crate::common::icons::TEST_SOUND_ICON, t!("settings-audio-test-button"))
                    .on_press(on::<Audio>(move |me, k| me.play(k, current))))
                .node(kit));
            card.rows(rows).node(kit)
        } else {
            let level = self.meter.as_ref().map(Meter::level).unwrap_or(0.0);
            rows.push(line(t!("settings-audio-level"))
                .control(level_bar(level)).node(kit));
            card.rows(rows).node(kit)
        }
    }
}

/// The microphone's level as a bar, 0 to 1.
fn level_bar<M>(level: f32) -> Node<M> {
    drawing((260.0, 10.0), "", move |canvas, pen| {
        let (w, h) = (canvas.width() as f32, canvas.height() as f32);
        let end = h / 2.0;
        let stroke = |canvas: &mut PixmapMut, to: f32, colour: Colour| {
            let mut pb = PathBuilder::new();
            pb.move_to(end, h / 2.0);
            pb.line_to(to.max(end + 0.01), h / 2.0);
            if let Some(path) = pb.finish() {
                canvas.stroke_path(&path, &brush(colour), &Stroke { width: h, line_cap: LineCap::Round, ..Stroke::default() },
                                   Transform::identity(), None);
            }
        };
        stroke(canvas, w - end, theme::alpha(pen.theme.fg, 0.10));
        if level > 0.005 {
            stroke(canvas, end + (w - 2.0 * end) * level.clamp(0.0, 1.0), theme::calm());
        }
    })
}

impl Page for Audio {
    fn id(&self) -> &'static str {
        "audio"
    }
    fn title(&self) -> &'static str {
        t!("settings-audio-title")
    }
    fn icon(&self) -> &'static str {
        "audio-volume-high-symbolic"
    }
    fn keywords(&self) -> &'static str {
        t!("settings-audio-keywords")
    }

    fn shown(&mut self, kit: &mut Kit) {
        self.load(kit);
    }

    /// A screen's sound reaches PipeWire a moment after the screen itself, so it is looked for again.
    fn screens_changed(&mut self, kit: &mut Kit) {
        self.load(kit);
        for wait in SCREEN_SOUND_LOOKS {
            kit.after::<Audio>(wait, |me, k| {
                if k.current == me.id() {
                    me.load(k);
                }
            });
        }
    }

    fn hidden(&mut self, _kit: &mut Kit) {
        self.loads += 1;
        self.stop_meter();
    }

    /// The mic bar follows the voice while the meter runs.
    fn moving(&self) -> bool {
        self.meter.is_some()
    }

    fn view(&self, kit: &Kit) -> Node<Msg> {
        let words = self.said();
        let mut items = vec![headline(words)];
        match self.state {
            State::Missing => items.push(missing(kit, "PipeWire", "pipewire-audio")),
            State::Failed => items.push(group(t!("settings-audio-failed-title")).icon("audio-speakers-symbolic")
                .rows(vec![line(t!("settings-audio-failed-heading"))
                    .sub(t!("settings-audio-failed-about")).key(ASKED).node(kit)])
                .node(kit)),
            State::Waiting => {}
            // The speakers first, as their volume is changed most; then
            // the microphone.
            _ => items.extend(self.sections.iter().enumerate().map(|(at, s)| self.section_card(kit, at, s))),
        }
        crate::settings::ui::add_no_driver(kit, &mut items, crate::common::no_driver::Class::Sound);
        page(kit, self.title(), self.help(), items)
    }
}

#[cfg(test)]
impl Audio {
    /// The page with made-up speakers and a microphone, for the pictures
    /// the layout is judged by: nothing is asked of the computer.
    pub(crate) fn made_up() -> Audio {
        let section = |title: &'static str, device: &str, pct: f32| Section {
            title, target: "", nodes: vec![(1, device.to_string()), (2, "HDMI".to_string())], current: Some(1),
            device: device.to_string(), pct, ready: true, told: true, real: (pct, false), ..Section::default()
        };
        Audio { state: State::Found { no_output: false },
                sections: vec![section("Output", "Speakers", 62.0), section("Input", "Microphone", 80.0)],
                meter: None, loads: 0, wanted: None, choices: 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::ui::Do;
    use crate::settings::Settings;
    use crate::toolkit::event::Loop;
    use crate::toolkit::theme::Theme;
    use crate::toolkit::ui::{App as _, Ui};

    /// A screen plugged in while Settings is open shows on the page at once,
    /// with no change of page (reported 29 November 2026: a TV plugged in by
    /// HDMI showed only after another page was opened and this one again).
    /// Only the page shown reads again; the others read when they are shown.
    #[test]
    fn a_screen_plugged_in_is_read_again_by_the_page_shown_alone() {
        let events = Loop::new();
        let asks = events.post(|_: Do| {});
        let kit = Kit::new(events, asks, None, None);
        let pages: Vec<Box<dyn crate::settings::ui::Page>> = vec![Box::new(Audio::default()), Box::new(Audio::default())];
        let mut s = Settings { kit, pages, current: 1, search: String::new(), wide: 1180.0, tall: 0.0 };
        s.handle(Do::Screens);
        let loads = |s: &mut Settings, at: usize| s.pages[at].as_any_mut().downcast_mut::<Audio>().unwrap().loads;
        assert_eq!((loads(&mut s, 0), loads(&mut s, 1)), (0, 1));
        let window = include_str!("../window.rs");
        assert!(window.contains("display.on_screens(move ||") && window.contains("told.send(Do::Screens)"), "the window hears screens come and go");
        for (page, src) in [("display", include_str!("display.rs")), ("ring", include_str!("ring.rs")), ("audio", include_str!("audio.rs"))] {
            assert!(src.contains("fn screens_changed(&mut self, kit: &mut Kit)"), "{page} reads its screens again");
        }
    }

    /// When the sound devices can't be read the page says so in its own
    /// words, never in the sound server's.
    #[test]
    fn devices_that_cannot_be_read_are_said_in_plain_words() {
        let events = Loop::new();
        let asks = events.post(|_: Do| {});
        let mut kit = Kit::new(events, asks, None, None);
        let mut page = Audio::default();
        page.got(&mut kit, Err("pw-dump: failed to connect: Host is down".into()));
        assert_eq!(kit.said(ASKED).map(|(w, _)| w.to_string()).as_deref(), Some(t!("settings-audio-not-read")));
        page.got(&mut kit, Err(t!("common-audio-no-answer").into()));
        assert_eq!(kit.said(ASKED).map(|(w, _)| w.to_string()).as_deref(), Some(t!("common-audio-no-answer")));
    }

    /// A test sound that cannot be written is a failure to say, not a path to a file that is not there.
    #[test]
    fn a_test_sound_that_cannot_be_written_is_an_error() {
        let dir = std::env::temp_dir().join(format!("trindle-test-sound-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let blocked = dir.join("a-file");
        std::fs::write(&blocked, "not a folder").unwrap();
        assert!(sound_in(&blocked).is_err(), "a path was handed back with no sound written");
        let made = sound_in(&dir).unwrap();
        assert!(std::fs::read(&made).unwrap().starts_with(b"RIFF"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    fn section(title: &'static str, device: &str, pct: f32) -> Section {
        Section { title, target: "", nodes: vec![(1, device.to_string()), (2, "HDMI".to_string())], current: Some(1),
                  device: device.to_string(), pct, ready: true, told: true, real: (pct, false), ..Section::default() }
    }

    /// A picture of the page with made-up speakers and microphone, as the
    /// offscreen harness has no sound: run with `--ignored`, TRINDLE_SHOTS
    /// the folder and TRINDLE_SHOT_SIZE such as 1280x800.
    #[test]
    #[ignore = "writes pictures to TRINDLE_SHOTS and asserts nothing; run it by hand with --ignored"]
    fn shoot_with_made_up_devices() {
        let out = std::path::PathBuf::from(std::env::var("TRINDLE_SHOTS").unwrap_or_else(|_| "target/style-check".into()));
        let size = std::env::var("TRINDLE_SHOT_SIZE").unwrap_or_else(|_| "1280x800".into());
        let (w, h) = size.split_once('x').and_then(|(a, b)| Some((a.parse::<f32>().ok()?, b.parse::<f32>().ok()?))).unwrap_or((1280.0, 800.0));
        let events = Loop::new();
        let asks = events.post(|_: Do| {});
        let mut a = Audio { state: State::Found { no_output: false },
                            sections: vec![section("Output", "Speakers", 62.0), section("Input", "Microphone", 80.0)],
                            meter: None, loads: 0, wanted: None, choices: 0 };
        a.sections[0].hdmi = Some((None, None));
        a.sections[0].screen = "Fire TV".into();
        let mut kit = Kit::new(events.clone(), asks, None, None);
        kit.current = "audio".into();
        let s = Settings { kit, pages: vec![Box::new(a)], current: 0, search: String::new(), wide: 1180.0, tall: h };
        let mut ui = Ui::new(s.view(), Theme::new(false, "#fbc711"));
        let mut pix = tiny_skia::Pixmap::new(w as u32, h as u32).unwrap();
        ui.paint(&mut pix.as_mut(), 1.0);
        std::fs::create_dir_all(&out).unwrap();
        pix.save_png(out.join(format!("audio-{size}.png"))).unwrap();
    }

    /// The sentence at the top says Bluetooth when Bluetooth plays the sound.
    #[test]
    fn the_sentence_names_bluetooth_and_a_plain_output_says_its_kind() {
        let dump = crate::common::audio::parse_dump(r#"[
          { "id": 30, "type": "PipeWire:Interface:Metadata", "props": { "metadata.name": "default" },
            "metadata": [ { "key": "default.audio.sink", "value": { "name": "bluez_output.AA.1" } } ] },
          { "id": 42, "type": "PipeWire:Interface:Node", "info": { "props": { "media.class": "Audio/Sink",
            "node.name": "alsa_output.pci.analog-stereo", "node.description": "Built-in", "device.bus": "pci" } } },
          { "id": 43, "type": "PipeWire:Interface:Node", "info": { "props": { "media.class": "Audio/Sink",
            "node.name": "bluez_output.AA.1", "device.api": "bluez5", "node.description": "Sony headphones" } } }
        ]"#).unwrap();
        let found = crate::common::audio::parse_nodes(&dump);
        let current = found.current_output().unwrap();
        assert_eq!(with_kind(&current.label, current.kind), "Sony headphones (Bluetooth)");
        assert_eq!(found.speakers().map(|n| with_kind(&n.label, n.kind)).as_deref(), Some("Built-in (speakers)"));
        assert_eq!(with_kind("HDMI", Kind::Hdmi), "HDMI", "a name that holds the kind is not doubled");
        assert_eq!(with_kind("Odd box", Kind::Other), "Odd box");
        let mut a = Audio::made_up();
        a.sections[0].device = with_kind(&current.label, current.kind);
        assert_eq!(a.said(), "Sound is playing through Sony headphones (Bluetooth) at 62%.");
    }

    /// The HDMI switch shows only when there is HDMI, carries the screen's
    /// name, goes to a card change for a TV left off and back to the
    /// speakers; with nowhere to go it says so in red and runs nothing.
    #[test]
    fn the_hdmi_switch_shows_only_with_hdmi_and_says_the_screens_name() {
        use crate::common::audio::{parse_dump, parse_nodes};
        let tv = parse_dump(r#"[
          { "id": 48, "type": "PipeWire:Interface:Device",
            "info": { "props": { "media.class": "Audio/Device", "device.description": "Radeon HD Audio", "api.alsa.card": 0 },
                      "params": { "EnumProfile": [ { "index": 1, "available": "yes", "priority": 5900 } ], "Profile": [ { "index": 0 } ],
                                  "EnumRoute": [ { "name": "hdmi-output-0", "description": "HDMI / DisplayPort", "direction": "Output", "available": "yes", "profiles": [1] } ] } } },
          { "id": 56, "type": "PipeWire:Interface:Node", "info": { "props": { "media.class": "Audio/Sink",
            "node.name": "alsa_output.pci.analog-stereo", "node.description": "Built-in", "device.bus": "pci", "device.id": 49 } } }
        ]"#).unwrap();
        let mut found = parse_nodes(&tv);
        found.name_screens(|_| Some("Fire TV".to_string()));
        let mut out = Section { title: "Output", kind: Kind::Speakers, ..Section::default() };
        out.offered(&found);
        assert_eq!(out.screen, "Fire TV");
        let (to, back) = out.hdmi.clone().expect("a switch with a TV there");
        assert!(matches!(to, Some(Choice::Card(o)) if o.device == 48 && o.profile == 1));
        assert_eq!(back, Some(Choice::Sink(56)));
        assert_eq!(out.offers.iter().map(|o| with_kind(&o.label, o.kind)).collect::<Vec<_>>(), vec!["Fire TV (HDMI)"]);
        let mut none = Section { title: "Output", ..Section::default() };
        none.offered(&parse_nodes(&parse_dump(r#"[ { "id": 56, "type": "PipeWire:Interface:Node", "info": { "props": {
            "media.class": "Audio/Sink", "node.name": "alsa_output.pci.analog-stereo" } } } ]"#).unwrap()));
        assert!(none.hdmi.is_none(), "no HDMI, no switch");
        use crate::settings::ui::stand::Stand;
        let mut a = Audio::made_up();
        a.sections[0].hdmi = Some((None, None));
        let mut s = Stand::new(Box::new(a));
        s.page::<Audio, _>(|a, k| a.hdmi(k, 0, true));
        assert_eq!(s.red(HDMI).as_deref(), Some(t!("settings-audio-not-chosen")));
        // A card set to give HDMI that never does: after the last look the
        // line that asked says so, and the page stops waiting.
        let key = format!("{PICK}-0");
        let tv = Offer { device: 48, profile: 1, kind: Kind::Hdmi, label: "Fire TV".into(), card: None, gives: Some("hdmi-stereo".into()) };
        s.page::<Audio, _>(|a, k| {
            a.wanted = Some((tv.clone(), 0, key.clone()));
            a.choose_wanted(k, &Devices::default());
        });
        assert_eq!(s.red(&key).as_deref(), Some(t!("settings-audio-not-chosen")));
        assert!(s.page::<Audio, _>(|a, _| a.wanted.is_none()));
        // A look that fails lets the awaited output go and says so, so no
        // later look moves the sound by itself.
        let other = format!("{PICK}-1");
        s.page::<Audio, _>(|a, k| {
            a.wanted = Some((tv.clone(), 3, other.clone()));
            a.got(k, Err("no answer".into()));
        });
        assert_eq!(s.red(&other).as_deref(), Some(t!("settings-audio-not-chosen")));
        assert!(s.page::<Audio, _>(|a, _| a.wanted.is_none()));
        // A newer choice lets it go too: the switch pressed off while the TV
        // is awaited (here with nowhere to go, so no command runs).
        s.page::<Audio, _>(|a, k| {
            a.wanted = Some((tv.clone(), 3, key.clone()));
            a.hdmi(k, 0, false);
        });
        assert!(s.page::<Audio, _>(|a, _| a.wanted.is_none()));
        assert!(code_before_tests().contains("// A newer choice: an output still awaited is no longer wanted.\n        self.wanted = None;\n        self.choices += 1;"));
        // The card answers a choice made before the switch was pressed: it
        // awaits nothing. Its answer to the latest choice is awaited.
        s.page::<Audio, _>(|a, k| {
            let old = a.choices - 1;
            a.card_set(k, old, tv.clone(), key.clone(), None);
            assert!(a.wanted.is_none(), "a newer choice was overtaken by an older card's answer");
            let now = a.choices;
            a.card_set(k, now, tv.clone(), key.clone(), None);
            assert!(a.wanted.is_some());
        });
    }

    fn code_before_tests() -> &'static str {
        include_str!("audio.rs").split("#[cfg(test)]").next().unwrap_or_default()
    }

    /// A volume or a mute the sound system refused goes back to what is in
    /// effect and says why in red under its own line. The answers are
    /// stand-ins handed to the page's own callback: no command is run.
    #[test]
    fn a_refused_volume_or_mute_goes_back_and_says_why() {
        use crate::settings::ui::stand::Stand;
        let mut s = Stand::new(Box::new(Audio::made_up()));
        let now = |s: &mut Stand| s.page::<Audio, _>(|a, _| (a.sections[0].pct, a.sections[0].muted));
        // Mute is switched and refused.
        let answer = s.page::<Audio, _>(|a, k| {
            a.sections[0].muted = true;
            a.changed(k, 0, &mute_key(0), no_mute(), |s| s.real.1 = true)
        });
        assert_eq!(now(&mut s), (62.0, true), "it looks muted while the answer is awaited");
        answer(ran(false, "Could not connect to PipeWire"));
        s.turn();
        assert_eq!(now(&mut s), (62.0, false), "a switch that failed does not stay looking switched");
        assert_eq!(s.red(&mute_key(0)).as_deref(), Some(no_mute()));
        // The slider is dragged to 10 and refused: back to 62.
        let answer = s.page::<Audio, _>(|a, k| {
            a.sections[0].pct = 10.0;
            a.changed(k, 0, &volume_key(0), no_volume(), |s| s.real.0 = 10.0)
        });
        answer(ran(false, ""));
        s.turn();
        assert_eq!(now(&mut s), (62.0, false));
        assert_eq!(s.red(&volume_key(0)).as_deref(), Some(no_volume()));
        // Dragged again and taken: it stays, the red words go, and that is
        // now what a later refusal goes back to.
        let answer = s.page::<Audio, _>(|a, k| {
            a.sections[0].pct = 30.0;
            a.changed(k, 0, &volume_key(0), no_volume(), |s| s.real.0 = 30.0)
        });
        answer(ran(true, ""));
        s.turn();
        assert_eq!(now(&mut s), (30.0, false));
        assert_eq!(s.red(&volume_key(0)), None);
        assert_eq!(s.page::<Audio, _>(|a, _| a.sections[0].real), (30.0, false));
        for words in [no_volume(), no_mute(), no_unmute()] {
            assert!(!words.to_lowercase().contains("wpctl") && !words.contains("exit"), "{words}");
        }
    }
}
