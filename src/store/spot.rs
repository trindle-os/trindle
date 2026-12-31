//! Bringing the page to the card of Updates that was asked for, and lighting its edge.

use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::toolkit::motion;
use crate::toolkit::ui::Shown;
use super::{Do, Store, View};

pub(super) const SPOT: &str = "firmware";
pub(super) const SPOT_PLUGINS: &str = "plugins";
const SPOT_LIT: Duration = Duration::from_millis(2500);
const SPOT_KEPT: Duration = Duration::from_secs(5);

impl Store {
    fn spot_wanted(&self) -> Option<bool> {
        if self.view != View::Updates || self.detail.is_some() || (self.spot_target() == SPOT && self.firmware.is_empty()) {
            return None;
        }
        if matches!(self.spot.asked.as_deref(), Some(SPOT | SPOT_PLUGINS)) {
            return Some(true);
        }
        self.spot.kept.filter(|t| *t > Instant::now()).map(|_| false)
    }

    pub(super) fn plugin_spot(&self) -> Option<String> {
        let id = self.spot.plugin.as_deref()?;
        (self.view == View::Plugins && self.detail.is_none() && super::plugin_page::has(&self.plugins, id)).then(|| format!("plugin:{id}"))
    }

    pub(super) fn plugin_lit(&mut self) {
        if let Some(id) = self.spot.plugin.take() {
            *self.plugins.glows.entry(id).or_insert(0) += 1;
        }
    }

    fn spot_target(&self) -> &'static str {
        match self.spot.asked.as_deref() {
            Some(SPOT_PLUGINS) => SPOT_PLUGINS,
            Some(SPOT) => SPOT,
            _ => self.spot.last,
        }
    }

    fn spot_lit(&mut self) {
        self.spot.last = self.spot_target();
        self.spot.asked = None;
        self.spot.kept = Some(Instant::now() + SPOT_KEPT);
        let (asks, back) = (self.asks.clone(), self.asks.clone());
        let lp = self.events.clone();
        motion::fade(&self.events, move |t| { asks.send(Do::Lit(t)); }, || {});
        self.events.after(SPOT_LIT, move || {
            motion::fade(&lp, move |t| { back.send(Do::Lit(1.0 - t)); }, || {});
        });
    }
}

pub(super) fn bring_into_view(shown: &Rc<Shown<Store>>) {
    let plugin = shown.with(Store::plugin_spot);
    let (light, key) = match &plugin {
        Some(key) => (true, key.clone()),
        None => {
            let Some(light) = shown.with(Store::spot_wanted) else { return };
            (light, shown.with(Store::spot_target).to_string())
        }
    };
    let Some((area, from, aim)) = shown.aim_at(&key, 8.0) else { return };
    if light {
        shown.change(if plugin.is_some() { Store::plugin_lit } else { Store::spot_lit });
    }
    if (aim - from).abs() < 1.0 {
        shown.scroll_area(&area, aim);
        return;
    }
    let w = Rc::downgrade(shown);
    let events = shown.with(|s| s.events.clone());
    motion::slide(&events, move |k| if let Some(shown) = w.upgrade() {
        shown.scroll_area(&area, from + (aim - from) * k);
    }, || {});
}
