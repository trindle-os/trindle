//! The Hardware page's card that installs Broadcom's Wi-Fi driver from the copy on this computer.

use zeroize::Zeroizing;

use super::Hardware;
use crate::common::key_enrolment::{self, Lead};
use crate::settings::ui::{group, help_link, line, on, own_or_why, Kit, Msg};
use crate::store::updates::admin_watching_fed;
use crate::toolkit::t;
use crate::toolkit::widget::{note, secret_entry, row, word_button, Length, Node};

pub(super) const KEY: &str = "hardware:wifi-driver";

fn own() -> [&'static str; 6] {
    [t!("admin-wl-missing"), t!("admin-wl-list-bad"), t!("admin-wl-other-kernel"), t!("admin-wl-not-built"),
     t!("admin-wl-stick-secure-boot"), t!("admin-wl-key-password")]
}

fn password_for(secure: bool, typed: &mut Zeroizing<String>) -> Option<Zeroizing<String>> {
    let password = std::mem::take(typed);
    secure.then_some(password)
}

impl Hardware {
    fn install_wl(&mut self, kit: &mut Kit) {
        if kit.working(KEY) {
            return;
        }
        if self.secure && !key_enrolment::fits_blue_screen(&self.wl_password) {
            kit.say(KEY, t!("admin-wl-key-password"), false, false);
            return;
        }
        let password = password_for(self.secure, &mut self.wl_password);
        let secure = self.secure;
        kit.hush(KEY);
        kit.start(KEY, t!("settings-hardware-wl-working"));
        let heard = kit.heard_if::<Hardware>(|_, k, l| k.dial(KEY).is_some_and(|d| d.hear(l)));
        let done = kit.then::<Hardware, Result<(), String>>(move |me, k, res| match res {
            Ok(()) if secure => {
                k.finish(KEY, true, t!("settings-hardware-wl-restart"));
                me.wl_waiting = true;
            }
            Ok(()) => {
                k.finish(KEY, true, t!("settings-hardware-wl-done"));
                me.read(k);
            }
            Err(e) => {
                k.finish(KEY, false, "");
                k.say(KEY, &own_or_why(&e, &own(), t!("settings-hardware-wl-not-done")), false, true);
            }
        });
        admin_watching_fed(&["wifi-driver-install"], password, heard, done);
    }

    fn key_rows(&self, kit: &Kit) -> Vec<Node<Msg>> {
        let n = key_enrolment::before_restart(Lead::AddOnDriver);
        let mut rows = vec![line(n.why).control(help_link(t!("common-no-driver-more"), key_enrolment::HELP)).node(kit)];
        rows.extend(n.steps.iter().enumerate().map(|(i, s)| line(t!("settings-hardware-wl-step", n = i + 1, step = *s)).node(kit)));
        rows
    }

    fn wl_control(&self, kit: &Kit) -> Node<Msg> {
        if let Some(d) = kit.dials.get(KEY).filter(|d| d.running()) {
            return row(vec![d.node(), note(d.words()).tone(d.tone())]).gap(8.0).width(Length::Shrink);
        }
        let go = || on::<Hardware>(|me, k| me.install_wl(k));
        if !self.secure {
            return word_button(t!("settings-hardware-wl-install")).on_press(go());
        }
        row(vec![
            secret_entry(&self.wl_password, t!("settings-hardware-wl-password"),
                  |t| on::<Hardware>(move |me, _| me.wl_password = Zeroizing::new(t.to_string())))
                .key("hardware:wifi-driver:password").on_submit(go()),
            word_button(t!("settings-hardware-wl-install")).on_press(go()),
        ]).gap(8.0)
    }

    pub(super) fn wl_card(&self, kit: &Kit) -> Option<Node<Msg>> {
        if !self.inventory.as_ref()?.wl_ready {
            return None;
        }
        let first = line(t!("settings-hardware-wl-line")).key(KEY);
        let rows = if self.secure && self.stick {
            vec![first.sub(t!("admin-wl-stick-secure-boot")).node(kit)]
        } else if self.wl_waiting {
            let mut rows = vec![first.sub(t!("settings-hardware-wl-restart")).node(kit)];
            rows.extend(self.key_rows(kit));
            rows
        } else if self.secure {
            let mut rows = vec![first.control(self.wl_control(kit)).node(kit)];
            rows.extend(self.key_rows(kit));
            rows
        } else {
            vec![first.control(self.wl_control(kit)).node(kit)]
        };
        Some(group(t!("settings-hardware-wl")).icon("network-wireless-symbolic").rows(rows).node(kit))
    }
}

#[cfg(test)]
impl Hardware {
    pub(crate) fn with_secure_boot(mut self, stick: bool) -> Hardware {
        self.secure = true;
        self.stick = stick;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_typed_password_leaves_the_page_at_the_press() {
        for secure in [true, false] {
            let mut typed = Zeroizing::new("blue screen".to_string());
            let given = password_for(secure, &mut typed);
            assert!(typed.is_empty(), "kept with Secure Boot {secure}");
            assert_eq!(given.is_some(), secure);
        }
    }
}
