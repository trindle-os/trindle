//! The Security chip card.

use std::path::Path;

use trindle_shared::chip_pin::after::{Kind, State, CHANGED, FIRMWARE, HEADER, OLDER_LEFT, PASSWORD_NEXT, SAID, SECURE_BOOT, SECURE_BOOT_FIRMWARE, SECURE_BOOT_OFF, STATE, UNUSUAL};
use trindle_shared::chip_pin::after::password_next;
use trindle_shared::chip_pin::rule::{self, Unfit};
use trindle_shared::chip_pin::{pin_shaped, way::new_pin_shaped};
use trindle_shared::luks_chip::{refused_disk, root_note, REFUSED};
use zeroize::Zeroizing;

use super::Hardware;
use crate::common::no_tick::confirm_look;
use crate::settings::ui::{admin_step, admin_step_output, admin_step_secret, group, line, on, Kit, Msg};
use crate::toolkit::t;
use crate::toolkit::widget::{button, column, label, row, secret_entry, word_button, Node, SecretText};

pub(super) const KEY: &str = "hardware:chip";
const FORGOT_KEY: &str = "hardware:chip:forgot";
const CODE_KEY: &str = "hardware:chip:code";
const OLDER_KEY: &str = "hardware:chip:older";
const REPAIR_KEY: &str = "hardware:chip:repair";

#[derive(Default)]
pub(super) struct Card {
    state: Option<State>,
    refused: bool,
    changed: bool,
    unusual: bool,
    firmware: bool,
    secure_boot: bool,
    secure_boot_off: bool,
    password_next: bool,
    header: bool,
    older_left: bool,
    asking: bool,
    sure: bool,
    password: Zeroizing<String>,
    pin: Zeroizing<String>,
    pin_two: Zeroizing<String>,
    forgotten_pin: Zeroizing<String>,
    new_password: Zeroizing<String>,
    new_two: Zeroizing<String>,
    code: Option<(Zeroizing<String>, Zeroizing<String>)>,
    unfit: Option<Unfit>,
}

impl Card {
    pub(super) fn read(&mut self) {
        self.read_from([Path::new(STATE), Path::new(REFUSED), Path::new(SAID), Path::new(PASSWORD_NEXT)], 0);
        self.unfit = rule::unfit(Path::new("/sys/firmware/efi"));
    }

    fn read_from(&mut self, [state, refused, said, next]: [&Path; 4], owner: u32) {
        self.state = State::read(state, owner);
        self.refused = self.state.as_ref().is_some_and(|s| refused_disk(refused, owner).as_deref() == Some(s.uuid.as_str()));
        let said = root_note(said, owner);
        self.changed = said.as_deref().is_some_and(|t| t.trim() == CHANGED);
        self.unusual = said.as_deref().is_some_and(|t| t.trim() == UNUSUAL);
        self.firmware = said.as_deref().is_some_and(|t| t.trim() == FIRMWARE);
        self.secure_boot = said.as_deref().is_some_and(|t| [SECURE_BOOT, SECURE_BOOT_FIRMWARE].contains(&t.trim()));
        self.firmware |= said.as_deref().is_some_and(|t| t.trim() == SECURE_BOOT_FIRMWARE);
        self.secure_boot_off = said.as_deref().is_some_and(|t| t.trim() == SECURE_BOOT_OFF);
        self.password_next = password_next(next, owner);
        self.header = said.as_deref().is_some_and(|t| t.trim() == HEADER);
        self.older_left = said.as_deref().is_some_and(|t| t.trim() == OLDER_LEFT);
    }

    pub(super) fn wipe(&mut self) {
        let state = self.state.take();
        let (refused, changed, unusual, firmware, header, older_left, unfit) = (self.refused, self.changed, self.unusual, self.firmware, self.header, self.older_left, self.unfit);
        let (secure_boot, secure_boot_off, password_next) = (self.secure_boot, self.secure_boot_off, self.password_next);
        *self = Card { state, refused, changed, unusual, firmware, secure_boot, secure_boot_off, password_next, header, older_left, unfit, ..Card::default() };
    }

    fn needs_sure(&self) -> bool {
        self.firmware || self.secure_boot
    }

    fn confirm_word(&self) -> &'static str {
        match (self.firmware, self.secure_boot) {
            (true, true) => t!("settings-hardware-chip-both-confirm"),
            (false, true) => t!("settings-hardware-chip-secure-boot-confirm"),
            _ => t!("settings-hardware-chip-firmware-confirm"),
        }
    }

    fn pin(&self) -> bool {
        self.state.as_ref().is_some_and(|s| s.kind.pin())
    }

    fn new_pin(&self) -> bool {
        self.state.as_ref().is_some_and(|s| s.kind == Kind::LostPin || s.kind == Kind::OldPin && s.dead)
    }

    fn gone(&self) -> bool {
        self.state.as_ref().is_some_and(|s| s.kind.lost() || s.kind.old() && s.dead)
    }
}

type Answer = Result<Zeroizing<String>, &'static str>;

impl Hardware {
    pub(crate) fn move_answer(&mut self) -> Answer {
        let c = &mut self.chip;
        if c.password.is_empty() {
            return Err(t!("settings-hardware-chip-type"));
        }
        if !c.new_pin() {
            return Ok(std::mem::take(&mut c.password));
        }
        if !new_pin_shaped(&c.pin) {
            return Err(t!("admin-chip-pin"));
        }
        if c.pin != c.pin_two {
            return Err(t!("settings-hardware-chip-pin-mismatch"));
        }
        Ok(Zeroizing::new(format!("{}\n{}", *c.password, *c.pin)))
    }

    pub(crate) fn forgotten_answer(&mut self) -> Answer {
        let c = &mut self.chip;
        if c.new_password.is_empty() {
            return Err(t!("settings-hardware-chip-type-new"));
        }
        if c.new_password != c.new_two {
            return Err(t!("settings-hardware-chip-password-mismatch"));
        }
        if !c.pin() {
            return Ok(std::mem::take(&mut c.new_password));
        }
        if !pin_shaped(&c.forgotten_pin) {
            return Err(t!("admin-chip-wrong-pin"));
        }
        Ok(Zeroizing::new(format!("{}\n{}", *c.forgotten_pin, *c.new_password)))
    }

    pub(crate) fn again_answer(&mut self) -> Result<Option<Zeroizing<String>>, &'static str> {
        let c = &mut self.chip;
        if c.password.is_empty() {
            return Err(t!("settings-hardware-chip-type"));
        }
        if c.needs_sure() && !c.sure {
            c.sure = true;
            return Ok(None);
        }
        Ok(Some(std::mem::take(&mut c.password)))
    }

    fn uuid(&self) -> Option<String> {
        self.chip.state.as_ref().map(|s| s.uuid.clone())
    }

    fn move_now(&mut self, kit: &mut Kit) {
        let Some(uuid) = self.uuid() else { return };
        if self.chip.secure_boot && !self.chip.sure && !self.chip.password.is_empty() {
            self.chip.sure = true;
            return;
        }
        let answer = match self.move_answer() {
            Ok(a) => a,
            Err(why) => return kit.say(KEY, why, false, false),
        };
        self.chip.wipe();
        admin_step_secret::<Hardware>(kit, KEY, &["chip-move", &uuid], answer, t!("settings-hardware-chip-waiting"),
                                      "", |me, _, _| me.chip.read());
    }

    fn forgotten_now(&mut self, kit: &mut Kit) {
        let Some(uuid) = self.uuid() else { return };
        let answer = match self.forgotten_answer() {
            Ok(a) => a,
            Err(why) => return kit.say(FORGOT_KEY, why, false, false),
        };
        self.chip.wipe();
        admin_step_secret::<Hardware>(kit, FORGOT_KEY, &["chip-new-password", &uuid], answer, t!("settings-hardware-chip-waiting"),
                                      t!("settings-hardware-chip-password-set"), |me, _, _| me.chip.read());
    }

    fn again_now(&mut self, kit: &mut Kit) {
        let Some(uuid) = self.uuid() else { return };
        let password = match self.again_answer() {
            Ok(Some(p)) => p,
            Ok(None) => return,
            Err(why) => return kit.say(KEY, why, false, false),
        };
        self.chip.asking = false;
        self.chip.sure = false;
        admin_step_secret::<Hardware>(kit, KEY, &["chip-reseal", &uuid], password, t!("settings-hardware-chip-waiting"),
                                      t!("settings-hardware-chip-done"), |me, _, worked| {
            if worked {
                me.chip.refused = false;
                me.chip.changed = false;
                me.chip.unusual = false;
                me.chip.firmware = false;
                me.chip.secure_boot = false;
                me.chip.secure_boot_off = false;
            }
        });
    }

    fn repair_now(&mut self, kit: &mut Kit, key: &'static str) {
        admin_step::<Hardware>(kit, key, &["chip-repair"], t!("settings-hardware-chip-waiting"), t!("settings-hardware-chip-repaired"), |me, _, worked| {
            if worked {
                me.chip.read();
            }
        });
    }

    fn repair_button(key: &'static str) -> Node<Msg> {
        word_button(t!("settings-hardware-chip-repair")).on_press(on::<Hardware>(move |me, k| me.repair_now(k, key)))
    }

    fn show_code_now(&mut self, kit: &mut Kit) {
        let Some(uuid) = self.uuid() else { return };
        admin_step_output::<Hardware>(kit, CODE_KEY, &["chip-code", &uuid], t!("settings-hardware-chip-waiting"), |me, _, out| {
            me.chip.code = out.and_then(|link| {
                let secret = link.split(['?', '&']).find_map(|p| p.strip_prefix("secret="))?.to_string();
                Some((Zeroizing::new(link.trim().to_string()), Zeroizing::new(secret)))
            });
            me.chip.read();
        });
    }

    fn typed(&self, value: &str, tip: &'static str, key: &'static str, set: fn(&mut Card, SecretText), go: Msg) -> Node<Msg> {
        secret_entry(value, tip, move |t| on::<Hardware>(move |me, _| set(&mut me.chip, t.clone()))).key(key).on_submit(go)
    }

    fn move_rows(&self, kit: &Kit) -> Vec<Node<Msg>> {
        let c = &self.chip;
        let go = || on::<Hardware>(|me, k| me.move_now(k));
        let lost = c.gone();
        let again = c.refused || lost;
        let password = self.typed(&c.password, t!("settings-hardware-chip-password"), "hardware:chip:password", |c, t| c.password = Zeroizing::new(t.to_string()), go());
        let word = match (c.sure, again) {
            (true, _) => c.confirm_word(),
            (false, true) => t!("settings-hardware-chip-again"),
            (false, false) => t!("settings-hardware-chip-move"),
        };
        let move_button = confirm_look(word_button(word), c.sure).on_press(go());
        let boxes = if c.new_pin() {
            let pin = self.typed(&c.pin, t!("settings-hardware-chip-pin"), "hardware:chip:pin", |c, t| c.pin = Zeroizing::new(t.to_string()), go());
            let two = self.typed(&c.pin_two, t!("settings-hardware-chip-pin-again"), "hardware:chip:pin-two", |c, t| c.pin_two = Zeroizing::new(t.to_string()), go());
            column(vec![row(vec![password]).gap(8.0), row(vec![pin, two, move_button]).gap(8.0)]).gap(8.0)
        } else {
            row(vec![password, move_button]).gap(8.0)
        };
        let dead = c.state.as_ref().is_some_and(|s| s.dead);
        let words = match (c.header, lost, dead) {
            (true, _, _) => t!("settings-hardware-chip-header"),
            (false, true, true) => t!("settings-hardware-chip-dead"),
            (false, true, false) => t!("settings-hardware-chip-lost"),
            (false, false, _) if c.password_next => t!("settings-hardware-chip-password-next"),
            (false, false, _) => t!("settings-hardware-chip-move-line"),
        };
        let waiting = !c.header && !lost && !c.password_next;
        let first = if waiting { line(words).sub(t!("settings-hardware-chip-move-after")) } else { line(words) }.key(KEY).below(boxes).node(kit);
        if lost {
            return vec![first];
        }
        vec![first, self.forgotten_row(kit)]
    }

    fn forgotten_row(&self, kit: &Kit) -> Node<Msg> {
        let c = &self.chip;
        let forgot = || on::<Hardware>(|me, k| me.forgotten_now(k));
        let mut fields = Vec::new();
        if c.pin() {
            fields.push(self.typed(&c.forgotten_pin, t!("settings-hardware-chip-old-pin"), "hardware:chip:old-pin", |c, t| c.forgotten_pin = Zeroizing::new(t.to_string()), forgot()));
        }
        fields.push(self.typed(&c.new_password, t!("settings-hardware-chip-new-password"), "hardware:chip:new", |c, t| c.new_password = Zeroizing::new(t.to_string()), forgot()));
        fields.push(self.typed(&c.new_two, t!("settings-hardware-chip-repeat"), "hardware:chip:new-two", |c, t| c.new_two = Zeroizing::new(t.to_string()), forgot()));
        fields.push(word_button(t!("settings-hardware-chip-set-password")).on_press(forgot()));
        line(t!("settings-hardware-chip-forgotten")).key(FORGOT_KEY).below(row(fields).gap(8.0)).node(kit)
    }

    fn unfit_rows(&self, kit: &Kit, unfit: Unfit, state: &State) -> Vec<Node<Msg>> {
        let reason = match unfit {
            Unfit::Bios => t!("settings-hardware-chip-bios"),
            Unfit::Small => t!("settings-hardware-chip-32"),
        };
        let mut rows = vec![line(reason).key(KEY).node(kit)];
        if state.kind.old() && !state.dead {
            rows.push(self.forgotten_row(kit));
        }
        rows
    }

    fn again_row(&self, kit: &Kit) -> Node<Msg> {
        let c = &self.chip;
        if c.secure_boot_off {
            return line(t!("settings-hardware-chip-secure-boot-off")).key(KEY).node(kit);
        }
        let why = match (c.firmware, c.secure_boot, c.refused, c.unusual) {
            (true, true, _, _) => t!("settings-hardware-chip-both"),
            (false, true, _, _) => t!("settings-hardware-chip-secure-boot"),
            (true, false, _, _) => t!("settings-hardware-chip-firmware"),
            (false, false, _, _) if c.changed => t!("settings-hardware-chip-changed"),
            (false, false, _, true) => t!("settings-hardware-chip-unusual"),
            (false, false, true, false) => t!("settings-hardware-chip-refused"),
            (false, false, false, false) => t!("settings-hardware-chip-changed"),
        };
        let row_ = line(why).key(KEY);
        if !c.asking {
            let again = word_button(t!("settings-hardware-chip-again")).on_press(on::<Hardware>(|me, _| me.chip.asking = true));
            let controls = if c.changed || c.unusual { row(vec![Self::repair_button(KEY), again]).gap(8.0) } else { again };
            return row_.control(controls).node(kit);
        }
        let go = || on::<Hardware>(|me, k| me.again_now(k));
        let boxes = vec![
            self.typed(&c.password, t!("settings-hardware-chip-password"), "hardware:chip:password", |c, t| c.password = Zeroizing::new(t.to_string()), go()),
            confirm_look(word_button(if c.sure { c.confirm_word() } else { t!("settings-hardware-chip-again") }), c.sure).on_press(go()),
            button(crate::common::icons::CLOSE_ICON, t!("settings-hardware-chip-cancel")).on_press(on::<Hardware>(|me, _| me.chip.wipe())),
        ];
        row_.below(row(boxes).gap(8.0)).node(kit)
    }

    fn code_row(&self, kit: &Kit) -> Node<Msg> {
        let head = line(t!("settings-hardware-chip-code")).key(CODE_KEY);
        match &self.chip.code {
            None => head.control(word_button(t!("settings-hardware-chip-code-show")).on_press(on::<Hardware>(|me, k| me.show_code_now(k)))).node(kit),
            Some((link, secret)) => {
                let spaced = secret.as_bytes().chunks(4).map(|c| String::from_utf8_lossy(c).into_owned()).collect::<Vec<_>>().join(" ");
                let mut shown = Vec::new();
                shown.extend(super::qr::view(link));
                shown.push(label(spaced));
                head.control(button(crate::common::icons::CLOSE_ICON, t!("settings-hardware-chip-cancel")).on_press(on::<Hardware>(|me, _| me.chip.code = None)))
                    .below(column(shown).gap(8.0)).node(kit)
            }
        }
    }

    pub(super) fn chip_card(&self, kit: &Kit) -> Option<Node<Msg>> {
        let state = self.chip.state.as_ref()?;
        let mut rows = if let Some(unfit) = self.chip.unfit.filter(|_| !state.moved) {
            self.unfit_rows(kit, unfit, state)
        } else if state.moved {
            vec![line(if state.kind.lost() { t!("settings-hardware-chip-done") } else { t!("settings-hardware-chip-moved") }).key(KEY).node(kit)]
        } else if state.kind.old() || state.kind.lost() {
            let mut rows = self.move_rows(kit);
            if self.chip.secure_boot_off {
                rows.push(line(t!("settings-hardware-chip-secure-boot-off")).key(REPAIR_KEY).node(kit));
            } else if self.chip.secure_boot {
                rows.push(line(t!("settings-hardware-chip-secure-boot")).key(REPAIR_KEY).node(kit));
            } else if self.chip.changed || self.chip.unusual {
                let why = if self.chip.changed { t!("settings-hardware-chip-changed") } else { t!("settings-hardware-chip-unusual") };
                rows.push(line(why).key(REPAIR_KEY).control(Self::repair_button(REPAIR_KEY)).node(kit));
            }
            rows
        } else if self.chip.refused || self.chip.changed || self.chip.unusual || self.chip.firmware || self.chip.secure_boot || self.chip.secure_boot_off {
            vec![self.again_row(kit)]
        } else if self.chip.password_next {
            vec![line(t!("settings-hardware-chip-password-next")).key(KEY).node(kit)]
        } else {
            Vec::new()
        };
        if self.chip.older_left && !state.kind.old() {
            rows.push(line(t!("settings-hardware-chip-older-left")).key(OLDER_KEY).node(kit));
        }
        if state.kind == Kind::NewPin {
            rows.push(self.code_row(kit));
        }
        (!rows.is_empty()).then(|| group(t!("settings-hardware-chip")).icon("security-high-symbolic").span(8, 12).rows(rows).node(kit))
    }

    #[cfg(test)]
    pub(crate) fn chip_read(mut self, notes: [&Path; 4], owner: u32) -> Hardware {
        self.chip.read_from(notes, owner);
        self
    }

    #[cfg(test)]
    pub(crate) fn chip_state(mut self, kind: Kind, moved: bool) -> Hardware {
        self.chip.state = Some(State { uuid: "0b5f6a7e-1c2d-4e3f-8a9b-0c1d2e3f4a5b".into(), kind, code: false, moved, dead: false });
        self
    }

    #[cfg(test)]
    pub(crate) fn chip_dead(mut self) -> Hardware {
        if let Some(s) = self.chip.state.as_mut() {
            s.dead = true;
        }
        self
    }

    #[cfg(test)]
    pub(crate) fn chip_unfit(mut self, unfit: Unfit) -> Hardware {
        self.chip.unfit = Some(unfit);
        self
    }

    #[cfg(test)]
    pub(crate) fn chip_refused(mut self) -> Hardware {
        self.chip.refused = true;
        self
    }

    #[cfg(test)]
    pub(crate) fn chip_older_left(mut self) -> Hardware {
        self.chip.older_left = true;
        self
    }

    #[cfg(test)]
    pub(crate) fn chip_header(mut self) -> Hardware {
        self.chip.header = true;
        self
    }

    #[cfg(test)]
    pub(crate) fn chip_changed(mut self) -> Hardware {
        self.chip.changed = true;
        self
    }

    #[cfg(test)]
    pub(crate) fn chip_unusual(mut self) -> Hardware {
        self.chip.unusual = true;
        self
    }

    #[cfg(test)]
    pub(crate) fn chip_secure_boot(mut self, off: bool) -> Hardware {
        if off { self.chip.secure_boot_off = true } else { self.chip.secure_boot = true }
        self
    }

    #[cfg(test)]
    pub(crate) fn chip_password_next(mut self) -> Hardware {
        self.chip.password_next = true;
        self
    }

    #[cfg(test)]
    pub(crate) fn chip_firmware(mut self) -> Hardware {
        self.chip.firmware = true;
        self
    }

    #[cfg(test)]
    pub(crate) fn chip_asking(mut self) -> Hardware {
        self.chip.asking = true;
        self
    }

    #[cfg(test)]
    pub(crate) fn chip_typed(mut self, password: &str, pin: &str, pin_two: &str) -> Hardware {
        (self.chip.password, self.chip.pin, self.chip.pin_two) = (Zeroizing::new(password.into()), Zeroizing::new(pin.into()), Zeroizing::new(pin_two.into()));
        self
    }

    #[cfg(test)]
    pub(crate) fn chip_forgotten(mut self, pin: &str, new: &str, two: &str) -> Hardware {
        (self.chip.forgotten_pin, self.chip.new_password, self.chip.new_two) = (Zeroizing::new(pin.into()), Zeroizing::new(new.into()), Zeroizing::new(two.into()));
        self
    }

    #[cfg(test)]
    pub(crate) fn chip_code(mut self, secret: &[u8]) -> Hardware {
        use trindle_shared::phone_code;
        self.chip.code = Some((Zeroizing::new(phone_code::link(secret, "john-laptop")), Zeroizing::new(phone_code::base32(secret))));
        self
    }

    #[cfg(test)]
    pub(crate) fn chip_holds_secrets(&self) -> bool {
        let c = &self.chip;
        c.code.is_some() || [&c.password, &c.pin, &c.pin_two, &c.forgotten_pin, &c.new_password, &c.new_two].iter().any(|s| !s.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UUID: &str = "0b5f6a7e-1c2d-4e3f-8a9b-0c1d2e3f4a5b";
    const OTHER: &str = "11111111-2222-4333-8444-555555555555";

    #[test]
    fn the_card_reads_a_refusal_only_for_the_noted_disk_and_a_change_only_by_its_word() {
        let dir = std::env::temp_dir().join(format!("trindle-chip-card-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let [state, refused, said, next] = ["state", "refused", "said", "next"].map(|n| dir.join(n));
        // SAFETY: reads this process's own user id; cannot fail.
        let me = unsafe { libc::geteuid() };
        std::fs::write(&state, State { uuid: UUID.into(), kind: Kind::New, code: false, moved: false, dead: false }.text()).unwrap();
        let mut card = Card::default();
        let read = |card: &mut Card| card.read_from([&state, &refused, &said, &next], me);
        std::fs::write(&refused, format!("{OTHER}\n")).unwrap();
        std::fs::write(&said, "another-word\n").unwrap();
        read(&mut card);
        assert!(!card.refused && !card.changed, "another disk, another reason");
        std::fs::write(&refused, format!("{UUID}\n")).unwrap();
        std::fs::write(&said, "changed\n").unwrap();
        read(&mut card);
        assert!(card.refused && card.changed && !card.unusual && !card.header && !card.firmware);
        std::fs::write(&said, "unusual\n").unwrap();
        read(&mut card);
        assert!(card.unusual && !card.changed, "the files are the recorded ones: never said to have changed");
        std::fs::write(&said, "firmware\n").unwrap();
        read(&mut card);
        assert!(card.firmware && !card.changed);
        std::fs::write(&said, "secure-boot\n").unwrap();
        read(&mut card);
        assert!(card.secure_boot && !card.secure_boot_off && !card.changed && !card.unusual);
        std::fs::write(&said, "secure-boot-off\n").unwrap();
        read(&mut card);
        assert!(card.secure_boot_off && !card.secure_boot);
        std::fs::write(&next, "yes\n").unwrap();
        read(&mut card);
        assert!(card.password_next && card.secure_boot_off, "beside a word that says something is wrong");
        std::fs::remove_file(&next).unwrap();
        std::fs::write(&said, "header\n").unwrap();
        read(&mut card);
        assert!(card.header && !card.changed && !card.older_left);
        std::fs::write(&said, "older-left\n").unwrap();
        read(&mut card);
        assert!(card.older_left && !card.header);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
