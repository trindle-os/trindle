//! Starting a program on the other graphics card of a laptop that has two.

use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::OwnedValue;

const SERVICE: &str = "net.hadess.SwitcherooControl";
const PATH: &str = "/net/hadess/SwitcherooControl";

const MAX_GPUS: usize = 8;
const MAX_VARS: usize = 16;

#[derive(Debug, Clone, PartialEq)]
pub struct Gpu {
    pub default: bool,
    pub env: Vec<(String, String)>,
}

pub fn pairs(flat: &[String]) -> Vec<(String, String)> {
    flat.chunks_exact(2)
        .filter(|p| !p[0].is_empty() && p[0].chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && !p[0].starts_with(|c: char| c.is_ascii_digit()))
        .take(MAX_VARS)
        .map(|p| (p[0].clone(), p[1].clone()))
        .collect()
}

pub fn other_env(gpus: &[Gpu]) -> Option<Vec<(String, String)>> {
    let [a, b] = gpus else { return None };
    let other = match (a.default, b.default) {
        (true, false) => b,
        (false, true) => a,
        _ => return None,
    };
    Some(other.env.clone()).filter(|e| !e.is_empty())
}

fn strings(v: &OwnedValue) -> Vec<String> {
    v.try_clone().ok().and_then(|v| Vec::<String>::try_from(v).ok()).unwrap_or_default()
}

pub fn read(bus: &Connection) -> Vec<Gpu> {
    let Ok(p) = Proxy::new(bus, SERVICE, PATH, SERVICE) else { return Vec::new() };
    if !p.get_property::<bool>("HasDualGpu").unwrap_or(false) {
        return Vec::new();
    }
    let Ok(all) = p.get_property::<Vec<std::collections::HashMap<String, OwnedValue>>>("GPUs") else { return Vec::new() };
    all.into_iter().take(MAX_GPUS).map(|g| Gpu {
        default: g.get("Default").and_then(|v| bool::try_from(v).ok()).unwrap_or(false),
        env: g.get("Environment").map(|v| pairs(&strings(v))).unwrap_or_default(),
    }).collect()
}

pub fn on_this_computer() -> Option<Vec<(String, String)>> {
    other_env(&read(&Connection::system().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gpu(default: bool, env: &[&str]) -> Gpu {
        Gpu { default, env: pairs(&env.iter().map(|s| s.to_string()).collect::<Vec<_>>()) }
    }

    #[test]
    fn the_other_card_is_the_one_that_is_not_the_default() {
        let all = [gpu(true, &["CARD", "first"]), gpu(false, &["CARD", "second"])];
        assert_eq!(other_env(&all), Some(vec![("CARD".into(), "second".into())]));
        assert_eq!(other_env(&[all[1].clone(), all[0].clone()]), Some(vec![("CARD".into(), "second".into())]), "the order does not matter");
    }

    #[test]
    fn nothing_is_offered_without_exactly_two_cards_and_one_default() {
        let one = gpu(true, &["A", "1"]);
        assert_eq!(other_env(&[]), None);
        assert_eq!(other_env(std::slice::from_ref(&one)), None);
        assert_eq!(other_env(&[one.clone(), one.clone(), one.clone()]), None);
        assert_eq!(other_env(&[one.clone(), one.clone()]), None);
        assert_eq!(other_env(&[gpu(false, &["A", "1"]), gpu(false, &["B", "1"])]), None);
        assert_eq!(other_env(&[one, gpu(false, &[])]), None);
    }

    #[test]
    fn a_reply_with_odd_names_or_a_stray_word_gives_only_the_good_pairs() {
        let flat: Vec<String> = ["OK_1", "x", "", "y", "9BAD", "z", "A=B", "q", "LAST"].iter().map(|s| s.to_string()).collect();
        assert_eq!(pairs(&flat), vec![("OK_1".to_string(), "x".to_string())]);
        let many: Vec<String> = (0..100).flat_map(|i| [format!("V{i}"), "1".into()]).collect();
        assert_eq!(pairs(&many).len(), MAX_VARS);
    }

    #[test]
    fn no_vendor_variable_is_written_in_our_own_code() {
        let code = include_str!("other_gpu.rs").split("#[cfg(test)]").next().unwrap_or("");
        for name in ["DRI_PRIME", "__NV_PRIME", "__GLX_VENDOR", "VK_ICD"] {
            assert!(!code.contains(name), "{name} is hard-coded");
        }
    }
}
