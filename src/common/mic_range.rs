//! Some USB microphones report a capture range of a fraction of a decibel, so PipeWire believes the card's lowest step is all but full, leaves the hardware there and they record silence.

use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::AsRawFd;

pub const PART: &str = "trindle-mic-range";

const FEWEST_STEPS: i64 = 16;
const LEAST_SPAN: i64 = 100;
const CONTROLS_MOST: u32 = 1024;
const GAP_MOST: u32 = 16;
const CARDS_MOST: u32 = 32;
const CHANNELS_MOST: u32 = 128;

const MIXER: i32 = 2;
const LEVEL: i32 = 2;
const TLV_READABLE: u32 = 1 << 4;
const DB_SCALE: u32 = 1;
const DB_MINMAX: u32 = 4;
const DB_MINMAX_MUTE: u32 = 5;

#[repr(C)]
#[derive(Clone, Copy)]
struct ElemId {
    numid: u32,
    iface: i32,
    device: u32,
    subdevice: u32,
    name: [u8; 44],
    index: u32,
}

#[repr(C)]
struct ElemInfo {
    id: ElemId,
    kind: i32,
    access: u32,
    count: u32,
    owner: i32,
    value: [libc::c_long; 16],
    reserved: [u8; 64],
}

#[repr(C)]
struct ElemValue {
    id: ElemId,
    indirect: u32,
    value: [libc::c_long; 128],
    reserved: [u8; 128],
}

#[repr(C)]
struct Tlv {
    numid: u32,
    length: u32,
    words: [u32; 64],
}

const fn call(nr: u64, size: usize) -> u64 {
    (3 << 30) | ((size as u64) << 16) | ((b'U' as u64) << 8) | nr
}

const ELEM_INFO: u64 = call(0x11, std::mem::size_of::<ElemInfo>());
const ELEM_WRITE: u64 = call(0x13, std::mem::size_of::<ElemValue>());
const TLV_READ: u64 = call(0x1a, 8);

#[derive(Clone, Debug)]
pub struct Control {
    pub numid: u32,
    pub iface: i32,
    pub kind: i32,
    pub access: u32,
    pub channels: u32,
    pub name: String,
    pub min: i64,
    pub max: i64,
    pub step: i64,
}

pub trait Card {
    fn control(&self, numid: u32) -> Option<Control>;
    fn decibels(&self, numid: u32) -> Option<Vec<u32>>;
    fn write(&mut self, control: &Control, value: i64) -> io::Result<()>;
}

fn span(control: &Control, words: &[u32]) -> Option<i64> {
    let (kind, low, high) = (*words.first()?, *words.get(2)? as i32, *words.get(3)?);
    match kind {
        DB_MINMAX | DB_MINMAX_MUTE => Some(i64::from(high as i32) - i64::from(low)),
        DB_SCALE => Some(i64::from(high & 0xffff).saturating_mul(steps(control))),
        _ => None,
    }
}

fn steps(control: &Control) -> i64 {
    control.max.saturating_sub(control.min) / control.step.max(1)
}

fn implausible(card: &impl Card, control: &Control) -> bool {
    control.iface == MIXER
        && control.kind == LEVEL
        && control.name.ends_with("Capture Volume")
        && control.access & TLV_READABLE != 0
        && steps(control) >= FEWEST_STEPS
        && card.decibels(control.numid).and_then(|w| span(control, &w)).is_some_and(|s| s > 0 && s < LEAST_SPAN)
}

fn controls(card: &impl Card) -> Vec<Control> {
    let (mut found, mut gap) = (Vec::new(), 0);
    for numid in 1..=CONTROLS_MOST {
        match card.control(numid) {
            Some(c) => {
                found.push(c);
                gap = 0;
            }
            None => gap += 1,
        }
        if gap == GAP_MOST {
            break;
        }
    }
    found
}

pub fn hold(card: &mut impl Card) -> io::Result<bool> {
    let quiet: Vec<Control> = controls(card).into_iter().filter(|c| implausible(card, c)).collect();
    for control in &quiet {
        card.write(control, control.max - control.step.max(1))?;
        card.write(control, control.max)?;
    }
    Ok(!quiet.is_empty())
}

struct Device(File);

impl Device {
    fn ask<T>(&self, request: u64, arg: &mut T) -> io::Result<()> {
        // SAFETY: every request above is paired with the struct of the size in its number (TLV_READ: the struct
        // holds more than the length it states), which lives through the call.
        let r = unsafe { libc::ioctl(self.0.as_raw_fd(), request as libc::Ioctl, arg as *mut T) };
        if r < 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
    }
}

impl Card for Device {
    fn control(&self, numid: u32) -> Option<Control> {
        // SAFETY: plain numbers; all zero is a valid start.
        let mut info: ElemInfo = unsafe { std::mem::zeroed() };
        info.id.numid = numid;
        self.ask(ELEM_INFO, &mut info).ok()?;
        let end = info.id.name.iter().position(|b| *b == 0).unwrap_or(info.id.name.len());
        let [min, max, step] = [info.value[0], info.value[1], info.value[2]].map(i64::from);
        Some(Control {
            numid, iface: info.id.iface, kind: info.kind, access: info.access, channels: info.count,
            name: String::from_utf8_lossy(&info.id.name[..end]).into_owned(), min, max, step,
        })
    }

    fn decibels(&self, numid: u32) -> Option<Vec<u32>> {
        let mut tlv = Tlv { numid, length: 64 * 4, words: [0; 64] };
        self.ask(TLV_READ, &mut tlv).ok()?;
        Some(tlv.words.to_vec())
    }

    fn write(&mut self, control: &Control, value: i64) -> io::Result<()> {
        // SAFETY: plain numbers; all zero is a valid start.
        let mut set: ElemValue = unsafe { std::mem::zeroed() };
        set.id.numid = control.numid;
        set.value.iter_mut().take(control.channels.min(CHANNELS_MOST) as usize).for_each(|v| *v = value as libc::c_long);
        self.ask(ELEM_WRITE, &mut set)
    }
}

pub fn main(args: &[String]) -> i32 {
    let Some(card) = args.get(1).and_then(|n| n.parse::<u32>().ok()).filter(|n| *n < CARDS_MOST) else { return 2 };
    let held = OpenOptions::new().read(true).write(true).open(format!("/dev/snd/controlC{card}")).and_then(|f| hold(&mut Device(f)));
    match held {
        Ok(true) => 0,
        Ok(false) => 1,
        Err(e) => {
            eprintln!("{PART}: card {card}: {e}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SWITCH: i32 = 1;

    #[derive(Default)]
    struct Fake {
        controls: Vec<(Control, Vec<u32>)>,
        written: Vec<(u32, i64)>,
        holds: std::collections::HashMap<u32, i64>,
        sent: std::collections::HashMap<u32, i64>,
        refuses: Option<i64>,
    }

    impl Card for Fake {
        fn control(&self, numid: u32) -> Option<Control> {
            self.controls.iter().find(|(c, _)| c.numid == numid).map(|(c, _)| c.clone())
        }

        fn decibels(&self, numid: u32) -> Option<Vec<u32>> {
            self.controls.iter().find(|(c, _)| c.numid == numid).map(|(_, w)| w.clone())
        }

        fn write(&mut self, control: &Control, value: i64) -> io::Result<()> {
            if self.refuses == Some(value) {
                return Err(io::Error::other("refused"));
            }
            self.written.push((control.numid, value));
            if self.holds.insert(control.numid, value) != Some(value) {
                self.sent.insert(control.numid, value);
            }
            Ok(())
        }
    }

    fn level(numid: u32, name: &str, max: i64, words: [u32; 4]) -> (Control, Vec<u32>) {
        let c = Control { numid, iface: MIXER, kind: LEVEL, access: TLV_READABLE, channels: 1, name: name.into(), min: 0, max, step: 1 };
        (c, words.to_vec())
    }

    fn switch(numid: u32, name: &str) -> (Control, Vec<u32>) {
        let (c, w) = level(numid, name, 1, [0; 4]);
        (Control { kind: SWITCH, access: 0, ..c }, w)
    }

    fn card(controls: Vec<(Control, Vec<u32>)>) -> Fake {
        Fake { controls, ..Fake::default() }
    }

    #[test]
    fn a_capture_level_of_a_hundred_steps_over_a_third_of_a_decibel_is_held_at_full() {
        for words in [[DB_MINMAX, 8, 0, 39], [DB_MINMAX_MUTE, 8, 0, 39]] {
            let mut c = card(vec![level(5, "Mic Capture Volume", 100, words)]);
            assert!(hold(&mut c).unwrap());
            assert_eq!(c.written, [(5, 99), (5, 100)]);
        }
    }

    #[test]
    fn a_level_the_kernel_says_is_full_is_sent_all_the_same() {
        let quiet = [DB_MINMAX, 8, 0, 39];
        let mut c = card(vec![level(3, "Mic Capture Volume", 100, quiet), level(4, "Mic Capture Volume", 100, quiet)]);
        c.holds = [(3, 0), (4, 100)].into();
        assert!(hold(&mut c).unwrap());
        assert_eq!(c.sent, [(3, 100), (4, 100)].into());
    }

    #[test]
    fn a_switch_that_is_off_stays_off_and_no_playback_control_is_written() {
        let quiet = [DB_MINMAX, 8, 0, 39];
        let real = [DB_MINMAX, 8, (-3000_i32) as u32, 0];
        let mut c = card(vec![
            level(1, "Mic Capture Volume", 100, quiet), switch(2, "Mic Capture Switch"), level(3, "Headphone Playback Volume", 30, real),
            switch(4, "Headphone Playback Switch"), level(5, "Mic Playback Volume", 30, quiet), level(6, "PCM Playback Volume", 255, quiet),
            switch(7, "PCM Playback Switch"),
        ]);
        assert!(hold(&mut c).unwrap());
        assert_eq!(c.written, [(1, 99), (1, 100)]);
    }

    #[test]
    fn an_ordinary_microphone_is_left_exactly_as_it_is() {
        let back = (-3000_i32) as u32;
        for (max, words) in [
            (100, [DB_MINMAX, 8, back, 0]),
            (4096, [DB_MINMAX, 8, (-1600_i32) as u32, 0]),
            (30, [DB_SCALE, 8, back, 100]),
            (8, [DB_MINMAX, 8, 0, 39]),
            (100, [DB_MINMAX, 8, 0, 0]),
            (100, [2, 8, 0, 39]),
        ] {
            let mut c = card(vec![switch(1, "Mic Capture Switch"), level(2, "Mic Capture Volume", max, words), level(3, "Speaker Playback Volume", 30, words), switch(4, "Speaker Playback Switch")]);
            assert!(!hold(&mut c).unwrap(), "{max} {words:?}");
            assert!(c.written.is_empty(), "{max} {words:?}: {:?}", c.written);
        }
    }

    #[test]
    fn a_card_whose_level_cannot_be_held_is_not_marked() {
        for refused in [99, 100] {
            let mut c = card(vec![level(1, "Mic Capture Volume", 100, [DB_MINMAX, 8, 0, 39])]);
            c.refuses = Some(refused);
            assert!(hold(&mut c).is_err(), "{refused}");
        }
    }

    #[test]
    fn the_calls_are_the_kernel_s_own_and_only_a_card_number_is_taken() {
        assert_eq!((ELEM_INFO, ELEM_WRITE, TLV_READ), (0xc110_5511, 0xc4c8_5513, 0xc008_551a));
        for bad in [None, Some("x"), Some("-1"), Some("32"), Some("../x")] {
            let args: Vec<String> = std::iter::once(PART).chain(bad).map(String::from).collect();
            assert_eq!(main(&args), 2, "{bad:?}");
        }
    }
}
