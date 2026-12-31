//! A connector whose link failed training (DisplayPort, USB-C docks, long cables).

use std::collections::HashMap;

use drm::control::{connector, Device as ControlDevice};

pub const MOST_RETRIES: u32 = 8;

const BAD: u64 = 1;

pub fn is_bad(device: &impl ControlDevice, connector: connector::Handle) -> bool {
    let Ok(props) = device.get_properties(connector) else { return false };
    props.into_iter().any(|(handle, value)| {
        device.get_property(handle).is_ok_and(|info| info.name().to_str() == Ok("link-status")) && value == BAD
    })
}

#[derive(Debug, Default)]
pub struct Retries(HashMap<connector::Handle, u32>);

impl Retries {
    pub fn due(&mut self, links: impl IntoIterator<Item = (connector::Handle, bool)>) -> bool {
        let mut due = false;
        let mut seen = HashMap::new();
        for (handle, bad) in links {
            let tried = self.0.get(&handle).copied().unwrap_or(0);
            if bad && tried < MOST_RETRIES {
                due = true;
                seen.insert(handle, tried + 1);
            } else if bad {
                seen.insert(handle, tried);
            }
        }
        self.0 = seen;
        due
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn handle(n: u32) -> connector::Handle {
        connector::Handle::from(std::num::NonZeroU32::new(n).unwrap())
    }

    #[test]
    fn a_bad_link_is_set_up_again_and_a_good_one_is_left() {
        let mut retries = Retries::default();
        assert!(!retries.due([(handle(1), false), (handle(2), false)]));
        assert!(retries.due([(handle(1), false), (handle(2), true)]));
    }

    #[test]
    fn a_link_that_never_trains_is_given_up_after_the_limit() {
        let mut retries = Retries::default();
        for _ in 0..MOST_RETRIES {
            assert!(retries.due([(handle(1), true)]));
        }
        assert!(!retries.due([(handle(1), true)]));
        assert!(!retries.due([(handle(1), true)]));
    }

    #[test]
    fn a_link_that_trains_or_is_unplugged_starts_its_count_afresh() {
        let mut retries = Retries::default();
        for _ in 0..MOST_RETRIES {
            retries.due([(handle(1), true)]);
        }
        assert!(!retries.due([(handle(1), true)]));
        assert!(!retries.due([(handle(1), false)]));
        assert!(retries.due([(handle(1), true)]));
        for _ in 0..MOST_RETRIES {
            retries.due([(handle(1), true)]);
        }
        assert!(!retries.due([(handle(1), true)]));
        assert!(!retries.due([]));
        assert!(retries.due([(handle(1), true)]));
    }
}
