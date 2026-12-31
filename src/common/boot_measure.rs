//! The firmware's record of this start (the TCG event log), read to foretell the chip's values for the next start when only a start-up image changed.

use sha2::{Digest, Sha256};

pub const LOG: &str = "/sys/kernel/security/tpm0/binary_bios_measurements";
pub const PCR_DIR: &str = "/sys/class/tpm/tpm0/pcr-sha256";
const SHA256: u16 = 0x000b;
const NO_ACTION: u32 = 3;
const EV_IPL: u32 = 0x0d;
const EV_EVENT_TAG: u32 = 0x06;
const INITRD_TAG: u32 = 0x8f3b_22ec;
const LOAD_OPTIONS_TAG: u32 = 0x8f3b_22ed;
pub const MOST_LOG: usize = 16 << 20;
const MOST_EVENT: usize = 1 << 20;

#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub pcr: u32,
    pub kind: u32,
    pub sha256: Option<[u8; 32]>,
    pub data: Vec<u8>,
}

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.at.checked_add(n).filter(|&e| e <= self.data.len())?;
        let part = &self.data[self.at..end];
        self.at = end;
        Some(part)
    }
    fn u16(&mut self) -> Option<u16> {
        self.take(2).map(|b| u16::from_le_bytes([b[0], b[1]]))
    }
    fn u32(&mut self) -> Option<u32> {
        self.take(4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
}

pub fn parse(data: &[u8]) -> Option<Vec<Event>> {
    if data.len() > MOST_LOG {
        return None;
    }
    let mut r = Reader { data, at: 0 };
    r.u32()?;
    r.u32()?;
    r.take(20)?;
    let size = r.u32()? as usize;
    let spec = r.take(size.min(MOST_EVENT + 1)).filter(|s| s.len() == size)?;
    let sizes = digest_sizes(spec)?;
    let mut events = Vec::new();
    while r.at < data.len() {
        let pcr = r.u32()?;
        let kind = r.u32()?;
        let count = r.u32()?;
        if count as usize > sizes.len() {
            return None;
        }
        let mut sha256 = None;
        for _ in 0..count {
            let alg = r.u16()?;
            let len = sizes.iter().find(|(a, _)| *a == alg)?.1;
            let digest = r.take(len as usize)?;
            if alg == SHA256 {
                sha256 = Some(digest.try_into().ok()?);
            }
        }
        let size = r.u32()? as usize;
        if size > MOST_EVENT {
            return None;
        }
        let data = r.take(size)?.to_vec();
        events.push(Event { pcr, kind, sha256, data });
    }
    Some(events)
}

fn digest_sizes(spec: &[u8]) -> Option<Vec<(u16, u16)>> {
    let mut r = Reader { data: spec, at: 0 };
    if r.take(16)? != b"Spec ID Event03\0" {
        return None;
    }
    r.take(4 + 1 + 1 + 1 + 1)?;
    let n = r.u32()?;
    if n == 0 || n > 8 {
        return None;
    }
    (0..n).map(|_| Some((r.u16()?, r.u16()?))).collect()
}

pub fn replay(events: &[Event], pcr: u32) -> Option<[u8; 32]> {
    let mut value = [0u8; 32];
    for e in events.iter().filter(|e| e.pcr == pcr && e.kind != NO_ACTION) {
        let mut sha = Sha256::new();
        sha.update(value);
        sha.update(e.sha256?);
        value = sha.finalize().into();
    }
    Some(value)
}

pub fn foretell(events: &[Event], pcr: u32, old: &[u8; 32], new: &[u8; 32]) -> Option<[u8; 32]> {
    let at: Vec<usize> = events.iter().enumerate().filter(|(_, e)| e.pcr == pcr && e.sha256.as_ref() == Some(old)).map(|(i, _)| i).collect();
    if at.is_empty() || at.len() > 2 {
        return None;
    }
    let mut next = events.to_vec();
    for i in at {
        next[i].sha256 = Some(*new);
    }
    replay(&next, pcr)
}

pub fn said(events: &[Event]) -> Option<Vec<String>> {
    events.iter().filter(|e| e.pcr == 8 && e.kind != NO_ACTION).map(|e| {
        let text = std::str::from_utf8(e.data.strip_suffix(b"\0").unwrap_or(&e.data)).ok()?;
        let words = SAID.iter().find_map(|p| text.strip_prefix(p))?;
        (e.kind == EV_IPL && e.sha256? == <[u8; 32]>::from(Sha256::digest(words))).then(|| text.to_string())
    }).collect()
}

pub const COMMAND: &str = "grub_cmd: ";
pub const KERNEL_LINE: &str = "kernel_cmdline: ";
const SAID: [&str; 3] = [COMMAND, KERNEL_LINE, "module_cmdline: "];

#[derive(Clone, Debug, PartialEq)]
pub enum Read {
    File(String, [u8; 32]),
    Image([u8; 32]),
    Line,
}

pub fn said_before(events: &[Event]) -> Vec<usize> {
    let mut said = 0;
    let mut out = Vec::new();
    for e in events.iter().filter(|e| e.kind != NO_ACTION) {
        match e.pcr {
            8 => said += 1,
            9 => out.push(said),
            _ => {}
        }
    }
    out
}

pub fn reads(events: &[Event]) -> Option<Vec<Read>> {
    events.iter().filter(|e| e.pcr == 9 && e.kind != NO_ACTION).map(|e| {
        let tag = e.data.get(..4).map(|t| u32::from_le_bytes([t[0], t[1], t[2], t[3]]));
        match (e.kind, tag) {
            (EV_EVENT_TAG, Some(LOAD_OPTIONS_TAG)) => Some(Read::Line),
            (EV_EVENT_TAG, Some(INITRD_TAG)) => Some(Read::Image(e.sha256?)),
            (EV_IPL, _) => {
                let path = std::str::from_utf8(e.data.strip_suffix(b"\0").unwrap_or(&e.data)).ok()?;
                (!path.is_empty() && !path.contains('\0')).then_some(Read::File(path.to_string(), e.sha256?))
            }
            _ => None,
        }
    }).collect()
}

const EV_SEPARATOR: u32 = 4;
const EV_EFI_VARIABLE_DRIVER_CONFIG: u32 = 0x8000_0001;
const EV_EFI_BOOT_SERVICES_APPLICATION: u32 = 0x8000_0003;
const EV_EFI_BOOT_SERVICES_DRIVER: u32 = 0x8000_0004;
const EV_EFI_RUNTIME_SERVICES_DRIVER: u32 = 0x8000_0005;
const EV_EFI_ACTION: u32 = 0x8000_0007;
const EV_EFI_VARIABLE_AUTHORITY: u32 = 0x8000_00e0;

pub fn started(events: &[Event]) -> Option<Vec<(String, [u8; 32])>> {
    let four: Vec<&Event> = events.iter().filter(|e| e.pcr == 4 && e.kind != NO_ACTION).collect();
    let after = four.iter().position(|e| e.kind == EV_SEPARATOR)? + 1;
    four[after..].iter().filter(|e| e.kind != EV_EFI_ACTION).map(|e| {
        (e.kind == EV_EFI_BOOT_SERVICES_APPLICATION).then_some(())?;
        Some((file_path(loaded_from(&e.data)?)?, e.sha256?))
    }).collect()
}

pub fn before_handover(events: &[Event]) -> Option<Vec<[u8; 32]>> {
    let four: Vec<&Event> = events.iter().filter(|e| e.pcr == 4 && e.kind != NO_ACTION).collect();
    let at = four.iter().position(|e| e.kind == EV_SEPARATOR)?;
    four[..at].iter().filter(|e| matches!(e.kind, EV_EFI_BOOT_SERVICES_APPLICATION | EV_EFI_BOOT_SERVICES_DRIVER)).map(|e| e.sha256).collect()
}

fn loaded_from(data: &[u8]) -> Option<&[u8]> {
    let mut r = Reader { data, at: 24 };
    let length = u64::from_le_bytes(r.take(8)?.try_into().ok()?) as usize;
    r.take(length)
}

pub fn firmwares_own(events: &[Event]) -> bool {
    let mut handed_over = false;
    events.iter().filter(|e| e.kind != NO_ACTION).all(|e| match (e.pcr, e.kind) {
        (2, EV_EFI_BOOT_SERVICES_DRIVER | EV_EFI_RUNTIME_SERVICES_DRIVER) => loaded_from(&e.data).is_some_and(own_place),
        (4, EV_SEPARATOR) => {
            handed_over = true;
            true
        }
        (4, EV_EFI_BOOT_SERVICES_APPLICATION | EV_EFI_BOOT_SERVICES_DRIVER) if !handed_over => loaded_from(&e.data).is_some_and(own_place),
        _ => true,
    })
}

pub fn own_place(mut path: &[u8]) -> bool {
    while path.len() >= 4 {
        let (kind, sub, length) = (path[0], path[1], u16::from_le_bytes([path[2], path[3]]) as usize);
        if length < 4 || length > path.len() {
            return false;
        }
        match (kind, sub) {
            (0x7f, _) => return true,
            (1 | 2, _) | (4, 6..=8) => {}
            _ => return false,
        }
        path = &path[length..];
    }
    path.is_empty()
}

pub fn file_path(mut path: &[u8]) -> Option<String> {
    let mut file = String::new();
    while path.len() >= 4 {
        let (kind, sub, length) = (path[0], path[1], u16::from_le_bytes([path[2], path[3]]) as usize);
        if length < 4 || length > path.len() {
            return None;
        }
        if kind == 0x7f {
            break;
        }
        if (kind, sub) == (4, 4) {
            file = utf16(&path[4..length])?.replace('\\', "/");
        }
        path = &path[length..];
    }
    Some(file)
}

fn utf16(bytes: &[u8]) -> Option<String> {
    let units: Vec<u16> = bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|u| *u != 0).collect();
    String::from_utf16(&units).ok()
}

#[derive(Clone, Debug, PartialEq)]
pub struct SecureBoot {
    pub on: bool,
    pub settings: Vec<(String, [u8; 32])>,
    pub authorities: Vec<[u8; 32]>,
}

pub fn secure_boot(events: &[Event]) -> Option<SecureBoot> {
    let mut on = None;
    let mut settings = Vec::new();
    let (mut authorities, mut handed_over) = (Vec::new(), false);
    for e in events.iter().filter(|e| e.pcr == 7 && e.kind != NO_ACTION) {
        match e.kind {
            EV_SEPARATOR => handed_over = true,
            EV_EFI_VARIABLE_AUTHORITY if handed_over => {}
            EV_EFI_VARIABLE_AUTHORITY => authorities.push(e.sha256?),
            EV_EFI_VARIABLE_DRIVER_CONFIG => {
                let (name, value) = variable(&e.data)?;
                if name == "SecureBoot" {
                    on = Some(value == [1]);
                }
                if name != "dbx" {
                    settings.push((name, e.sha256?));
                }
            }
            _ => return None,
        }
    }
    authorities.sort_unstable();
    authorities.dedup();
    Some(SecureBoot { on: on?, settings, authorities })
}

fn variable(data: &[u8]) -> Option<(String, &[u8])> {
    let mut r = Reader { data, at: 16 };
    let name = u64::from_le_bytes(r.take(8)?.try_into().ok()?).checked_mul(2)? as usize;
    let value = u64::from_le_bytes(r.take(8)?.try_into().ok()?) as usize;
    let name = utf16(r.take(name)?)?;
    Some((name, r.take(value)?))
}

pub fn authenticode(pe: &[u8]) -> Option<[u8; 32]> {
    let at = |o: usize, n: usize| pe.get(o..o.checked_add(n)?);
    let u16_at = |o: usize| at(o, 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize);
    let u32_at = |o: usize| at(o, 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize);
    let pe_at = u32_at(0x3c)?;
    (at(0, 2)? == b"MZ" && at(pe_at, 4)? == b"PE\0\0").then_some(())?;
    let (sections, optional) = (u16_at(pe_at + 6)?, pe_at + 24);
    let directories = match u16_at(optional)? {
        0x10b => optional + 96,
        0x20b => optional + 112,
        _ => return None,
    };
    let (checksum, signatures) = (optional + 64, directories + 4 * 8);
    let (headers, (signed_at, signed)) = (u32_at(optional + 60)?, (u32_at(signatures)?, u32_at(signatures + 4)?));
    (u32_at(directories - 4)? > 4 && signatures + 8 <= headers && headers <= pe.len()).then_some(())?;
    let mut sha = Sha256::new();
    sha.update(at(0, checksum)?);
    sha.update(at(checksum + 4, signatures - checksum - 4)?);
    sha.update(at(signatures + 8, headers - signatures - 8)?);
    let table = optional + u16_at(pe_at + 20)?;
    let mut raw: Vec<(usize, usize)> = (0..sections).map(|i| Some((u32_at(table + 40 * i + 20)?, u32_at(table + 40 * i + 16)?)))
        .collect::<Option<Vec<_>>>()?.into_iter().filter(|(_, size)| *size > 0).collect();
    raw.sort();
    let mut hashed = headers;
    for (start, size) in raw {
        sha.update(at(start, size)?);
        hashed = hashed.checked_add(size)?;
    }
    let end = if signed > 0 { (signed_at == pe.len().checked_sub(signed)?).then_some(signed_at)? } else { pe.len() };
    if end > hashed {
        sha.update(at(hashed, end - hashed)?);
    }
    Some(sha.finalize().into())
}

pub fn read_pcr(dir: &std::path::Path, pcr: u32) -> Option<[u8; 32]> {
    let text = std::fs::read_to_string(dir.join(pcr.to_string())).ok()?;
    let text = text.trim();
    if text.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, b) in out.iter_mut().enumerate() {
        *b = u8::from_str_radix(text.get(i * 2..i * 2 + 2)?, 16).ok()?;
    }
    Some(out)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn log(events: &[(u32, u32, [u8; 32])]) -> Vec<u8> {
        log_with(&events.iter().map(|(p, k, d)| (*p, *k, *d, b"abc".to_vec())).collect::<Vec<_>>())
    }

    pub fn log_with(events: &[(u32, u32, [u8; 32], Vec<u8>)]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut spec = b"Spec ID Event03\0".to_vec();
        spec.extend([0, 0, 0, 0, 0, 2, 0, 2]);
        spec.extend(2u32.to_le_bytes());
        spec.extend([0x04, 0, 20, 0, 0x0b, 0, 32, 0, 0]);
        out.extend(0u32.to_le_bytes());
        out.extend(NO_ACTION.to_le_bytes());
        out.extend([0u8; 20]);
        out.extend((spec.len() as u32).to_le_bytes());
        out.extend(spec);
        for (pcr, kind, d, data) in events {
            out.extend(pcr.to_le_bytes());
            out.extend(kind.to_le_bytes());
            out.extend(2u32.to_le_bytes());
            out.extend(4u16.to_le_bytes());
            out.extend([7u8; 20]);
            out.extend(SHA256.to_le_bytes());
            out.extend(d);
            out.extend((data.len() as u32).to_le_bytes());
            out.extend(data);
        }
        out
    }

    fn extend(value: [u8; 32], d: [u8; 32]) -> [u8; 32] {
        Sha256::new().chain_update(value).chain_update(d).finalize().into()
    }

    #[test]
    fn the_log_is_read_and_replayed_and_a_new_image_foretold() {
        let (menu, kernel, image, new) = ([1u8; 32], [2u8; 32], [3u8; 32], [4u8; 32]);
        let data = log(&[(9, 13, menu), (9, 13, kernel), (8, 13, [9u8; 32]), (9, 13, image), (9, NO_ACTION, [5u8; 32])]);
        let events = parse(&data).unwrap();
        assert_eq!(events.len(), 5);
        let now = extend(extend(extend([0; 32], menu), kernel), image);
        assert_eq!(replay(&events, 9), Some(now));
        assert_eq!(foretell(&events, 9, &image, &new), Some(extend(extend(extend([0; 32], menu), kernel), new)));
        assert_eq!(foretell(&events, 9, &[6u8; 32], &new), None, "a file not measured is not foretold");
        let twice = parse(&log(&[(9, 13, menu), (9, 13, image), (9, 13, kernel), (9, 13, image)])).unwrap();
        assert_eq!(foretell(&twice, 9, &image, &new), Some(extend(extend(extend(extend([0; 32], menu), new), kernel), new)), "both measurements are of the new image");
        let thrice = parse(&log(&[(9, 13, image), (9, 13, image), (9, 13, image)])).unwrap();
        assert_eq!(foretell(&thrice, 9, &image, &new), None, "nor one measured three times");
    }

    #[test]
    fn a_damaged_log_is_refused_whole() {
        let data = log(&[(9, 13, [1u8; 32])]);
        for cut in 1..data.len() {
            if cut != data.len() - (4 + 4 + 4 + 2 + 20 + 2 + 32 + 4 + 3) {
                assert_eq!(parse(&data[..cut]), None, "cut at {cut}");
            }
        }
        let mut wrong = data.clone();
        wrong[32] = b'X';
        assert_eq!(parse(&wrong), None);
    }

    #[test]
    fn the_chips_own_values_are_read_from_the_kernel() {
        let dir = crate::common::files::private_temp("pcrs").unwrap();
        std::fs::write(dir.join("9"), format!("{}\n", "0A".repeat(32))).unwrap();
        std::fs::write(dir.join("8"), "short\n").unwrap();
        assert_eq!(read_pcr(&dir, 9), Some([10u8; 32]));
        assert_eq!(read_pcr(&dir, 8), None);
        assert_eq!(read_pcr(&dir, 7), None);
    }
}
