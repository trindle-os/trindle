//! The installer's pages and the parts they are built from.

use super::{LEAST_LISTS, SHORT_WINDOW, ABOUT_YOU, BESIDE_WIDTH, DISK_PASSWORD, DONE, Installer, KEYBOARD, LANGUAGE, MARK, MARKS, MARK_GAP, Msg, READY, RUNNING, SWAP_WIDTH, TIME, TONGUE, tour};
use super::plan::{self, Disk, Lock, Where};
use crate::toolkit::colour::Colour;
use crate::toolkit::t;
use crate::toolkit::theme;
use crate::toolkit::tiles::{standard_ring_with, tile_head};
use crate::toolkit::widget::{button, card, column, drawing, entry, form_label, heading, headline, icon_circle, item, label, lead,
                             list, main_action, note, page_title, quiet_action, row, scroll, secret_entry, SecretText, slider, space, switch, Length, Node, Pen, Tone};
use tiny_skia::{Paint, PixmapMut, Transform};

pub(super) fn matching<'a>(items: &'a [(String, String)], find: &str) -> Vec<&'a (String, String)> {
    let find = find.trim().to_lowercase();
    let long = |n: &str| crate::common::live_language::long_place(n).is_some_and(|place| place.to_lowercase().contains(&find));
    items.iter().filter(|(_, n)| n.to_lowercase().contains(&find) || long(n)).collect()
}

pub(super) fn half_way(part: &plan::Part) -> u64 {
    (((part.floor() + part.size) / 2).min(part.most_kept()) / plan::GIB) * plan::GIB
}

impl Installer {

    pub(super) fn heading(&self, words: String, help: &str) -> Node<Msg> {
        let mut items = vec![page_title(words)];
        if !help.is_empty() {
            items.push(headline(help));
        }
        column(items).gap(4.0)
    }

    pub(super) fn layout(&self, words: String, items: Vec<Node<Msg>>) -> Node<Msg> {
        column(vec![self.heading(words, ""), column(items).gap(theme::bento().gap).height(Length::Fill)]).gap(12.0)
    }

    fn radio(&self, words: &str, chosen: bool, pick: Option<Msg>) -> Node<Msg> {
        let icon = if chosen { "radio-checked-symbolic" } else { "radio-symbolic" };
        let mut b = button(icon, words).on(chosen);
        match pick {
            Some(m) => b = b.on_press(m),
            None => b = b.off(true),
        }
        row(vec![b, label(words).width(Length::Fill)]).gap(12.0)
    }

    fn labelled(&self, name: &str, what: Node<Msg>) -> Node<Msg> {
        column(vec![form_label(name), what]).gap(4.0).width(Length::Fill)
    }

    pub(super) fn password(&self, text: &str, name: &str, key: &str, change: fn(SecretText) -> Msg) -> Node<Msg> {
        secret_entry(text, "", change).spoken(name).key(key)
    }

    pub(super) fn field(&self, at: usize, icon: &str, name: &str, items: &[(String, String)], chosen: &str) -> Node<Msg> {
        let shown = matching(items, &self.find[at]);
        let place = shown.iter().position(|(k, _)| k == chosen);
        let picked = items.iter().find(|(k, _)| k == chosen).map_or(t!("installer-select"), |(_, n)| n.as_str());
        let rows = shown.iter().map(|(_, n)| item(n.as_str())).collect();
        let head = row(vec![
            icon_circle(icon),
            column(vec![heading(name), note(picked).cut()]).gap(2.0).width(Length::Fill),
        ]).gap(12.0);
        card(column(vec![
            head,
            entry(self.find[at].clone(), name, move |t| Msg::Find(at, t)).key(format!("find-{at}")),
            scroll(format!("scroll-{at}"), list(rows, place, move |i| Msg::Pick(at, i)).called(name).key(format!("list-{at}"))),
        ]).gap(8.0)).width(Length::Fill).height(Length::Fill)
    }

    fn start_page(&self) -> Node<Msg> {
        let m = &self.machine;
        let p = &self.plan;
        let keyboard = format!("{}\t{}", p.layout, p.variant);
        let keyboard = if p.layout.is_empty() { "" } else { keyboard.as_str() };
        column(vec![
            self.heading(t!("installer-welcome-title", name = &self.name), ""),
            row(vec![
                heading(t!("installer-beta-title")),
                label(t!("installer-beta-line")).width(Length::Fill),
                quiet_action(crate::common::icons::SEND_ICON, t!("installer-beta-send")).on_press(Msg::Feedback),
            ]).gap(theme::sheet().gap),
            row(vec![
                self.field(LANGUAGE, "preferences-desktop-locale-symbolic", t!("installer-language"), &m.locales, &p.locale),
                self.field(TONGUE, "preferences-desktop-locale-symbolic", t!("installer-trindle-language"), &m.tongues, &p.trindle_language),
                self.field(KEYBOARD, "input-keyboard-symbolic", t!("installer-keyboard"), &m.keyboards, keyboard),
                self.field(TIME, "preferences-system-time-symbolic", t!("installer-time"), &m.zones, &p.timezone),
            ]).gap(theme::bento().gap).height(if self.tall < SHORT_WINDOW { Length::Fixed(LEAST_LISTS) } else { Length::Fill }),
        ]).gap(12.0)
    }

    fn disks_page(&self) -> Node<Msg> {
        let head = self.heading(t!("installer-disks-title", name = &self.name), t!("installer-disks-help"));
        if self.machine.disks.is_empty() {
            let mut page = vec![head];
            page.extend(self.refused_here(""));
            page.push(note(t!("installer-disks-hidden")));
            return column(page).gap(12.0);
        }
        let mut cards = Vec::new();
        for disk in &self.machine.disks {
            let erasing = matches!(&self.plan.target, Some(Where::Erase { disk: d }) if *d == disk.dev);
            let mut items = vec![
                tile_head("drive-harddisk-symbolic", disk.what(), Vec::new()),
                note(disk.holds()),
                self.radio(t!("installer-disks-whole"), erasing, Some(Msg::Erase(disk.dev.clone()))),
            ];
            let shared = disk.parts.iter().filter(|p| p.shrinkable());
            if self.machine.small_firmware && shared.clone().next().is_some() {
                items.push(note(t!("installer-whole-disk-only")));
            }
            for part in shared.filter(|_| !self.machine.small_firmware) {
                let sharing = matches!(&self.plan.target, Some(Where::Beside { part: d, .. }) if *d == part.dev);
                let words = t!("installer-disks-share", what = part.what());
                let leave = self.leave.get(&part.dev).copied().unwrap_or_else(|| half_way(part));
                let dev = part.dev.clone();
                items.push(column(vec![
                    self.radio(&words, sharing, Some(Msg::Beside(part.dev.clone()))),
                    slider(leave as f32, part.floor() as f32, part.most_kept() as f32, (plan::GIB / 2) as f32, words.as_str(),
                           move |v| Msg::Leave(dev.clone(), v)).key(format!("leave-{}", part.dev)),
                    note(t!("installer-disks-split", kept = plan::size(leave), mine = plan::size(part.size.saturating_sub(leave)))),
                ]).gap(8.0));
            }
            if let Some(why) = self.refused_here(&disk.dev) {
                items.push(why);
            }
            cards.push(card(column(items).gap(12.0)));
        }
        let gap = theme::bento().gap;
        let swap = column(vec![self.swap_card(), space()]).width(Length::Fixed(SWAP_WIDTH)).height(Length::Fill);
        let mut page = vec![head];
        if !self.machine.disks.iter().any(|d| self.refusal.as_ref().is_some_and(|(dev, _)| *dev == d.dev)) {
            page.extend(self.refused_here(""));
        }
        page.push(row(vec![scroll("disks", column(cards).gap(gap)), swap]).gap(gap).height(Length::Fill));
        column(page).gap(12.0)
    }

    fn refused_here(&self, dev: &str) -> Option<Node<Msg>> {
        let (_, why) = self.refusal.as_ref().filter(|(at, _)| dev.is_empty() || at == dev)?;
        Some(lead(why.as_str()).tone(Tone::Problem).width(Length::Fill))
    }

    fn swap_card(&self) -> Node<Msg> {
        let (choices, size) = self.swap_now();
        let fits = !choices.is_empty();
        let memory = self.machine.memory;
        let words = if !fits {
            t!("installer-swap-too-small")
        } else if size < memory {
            t!("installer-swap-no-hibernate")
        } else if self.machine.secure_boot {
            t!("installer-swap-secure-boot")
        } else {
            ""
        };
        let mut parts = vec![
            row(vec![tile_head("system-hibernate-symbolic", t!("installer-swap-title", gb = size), Vec::new()),
                     switch(self.plan.swap && fits, t!("installer-swap-switch"), Msg::Swap).key("swap").off(!fits)]).gap(12.0),
        ];
        if fits && self.plan.swap {
            let names = choices.iter().map(|g| if *g == memory { t!("installer-swap-size-hibernate", gb = *g) } else { t!("installer-swap-size", gb = *g) }).collect();
            let at = choices.iter().position(|g| *g == size);
            parts.push(crate::toolkit::widget::dropdown(names, at, t!("installer-swap-size-tip"), move |i| Msg::SwapSize(choices[i])).key("swap-size"));
        }
        if !words.is_empty() {
            parts.push(note(words));
        }
        card(column(parts).gap(12.0))
    }

    fn question(&self, icon: &str, asked: &str, answers: [(&str, bool, Msg, &str); 2]) -> Node<Msg> {
        let mut parts = vec![icon_circle(icon), heading(asked).width(Length::Fill)];
        parts.extend(answers.into_iter().map(|(word, chosen, pick, key)| {
            quiet_action(if chosen { "radio-checked-symbolic" } else { "radio-symbolic" }, word).on(chosen).on_press(pick).key(key)
                .spoken(t!("installer-answer-said", question = asked, answer = word))
        }));
        card(row(parts).gap(theme::bento().gap))
    }

    fn questions(&self) -> Node<Msg> {
        row(vec![
            self.question("user-desktop-symbolic", t!("settings-ring-where-title"), [
                (t!("settings-ring-where-ring"), self.bar == Some(false), Msg::Bar(false), "ring"),
                (t!("settings-ring-where-bar"), self.bar == Some(true), Msg::Bar(true), "bar"),
            ]),
            self.question(crate::common::icons::INSTALL_ICON, t!("installer-flatpak"), [
                (t!("installer-flatpak-yes"), self.flatpak == Some(true), Msg::Flatpak(true), "flatpak-yes"),
                (t!("installer-flatpak-no"), self.flatpak == Some(false), Msg::Flatpak(false), "flatpak-no"),
            ]),
        ]).gap(theme::bento().gap)
    }

    pub(super) fn pair(&self, main: Node<Msg>, beside: Node<Msg>) -> Node<Msg> {
        row(vec![main.height(Length::Fill), beside.width(Length::Fixed(BESIDE_WIDTH)).height(Length::Fill)])
            .gap(theme::bento().gap).height(Length::Fill)
    }

    pub(super) fn privacy(&self) -> Node<Msg> {
        let off = self.machine.chip_off();
        let chip = off.is_none();
        let lock = self.plan.lock;
        let words = match (lock, chip) {
            (Lock::None, true) => t!("installer-privacy-chip-none"),
            (Lock::None, false) => t!("installer-privacy-no-chip-none"),
            (Lock::ChipPin, true) => t!("installer-privacy-chip-pin"),
            (_, true) => t!("installer-privacy-chip"),
            (_, false) => t!("installer-privacy-no-chip"),
        };
        let mut choices = vec![
            tile_head("system-lock-screen-symbolic", t!("installer-privacy-locked"), Vec::new()),
            self.radio(t!("installer-privacy-none"), lock == Lock::None, Some(Msg::Lock(Lock::None))),
            self.radio(t!("installer-privacy-password"), lock == Lock::Password,
                       Some(Msg::Lock(Lock::Password))),
        ];
        for (way, words) in [(Lock::ChipPin, t!("installer-privacy-chip-pin-choice")), (Lock::Chip, t!("installer-privacy-chip-choice"))] {
            choices.push(self.radio(words, lock == way, chip.then_some(Msg::Lock(way))));
        }
        if let Some(reason) = off {
            choices.push(note(reason));
        }
        let choices = card(column(choices).gap(12.0));
        let about = card(column(vec![
            tile_head("dialog-information-symbolic", t!("installer-privacy-about"), Vec::new()),
            note(words),
        ]).gap(12.0));
        self.layout(t!("installer-privacy-title").into(), vec![self.pair(choices, about)])
    }

    pub(super) fn disk_password(&self) -> Node<Msg> {
        let suggest = button("media-playlist-shuffle-symbolic", t!("installer-disk-suggest")).on_press(Msg::Suggest);
        let boxes = vec![
            self.labelled(t!("installer-disk-password"), self.password(&self.disk_one, t!("installer-disk-password"), "disk-one", Msg::DiskOne)
                .shown(self.suggested)),
            self.labelled(t!("installer-same-again"), self.password(&self.disk_two, t!("installer-same-again"), "disk-two", Msg::DiskTwo)
                .shown(self.suggested)),
        ];
        let mut items = vec![tile_head("dialog-password-symbolic", t!("installer-disk-password"), vec![suggest])];
        let pin = self.plan.lock == Lock::ChipPin;
        if pin { items.push(row(boxes).gap(12.0)) } else { items.extend(boxes) }
        let (score, guess) = plan::password_strength(&self.disk_one);
        let accent = self.accent;
        let meter = drawing((MARKS as f32 * MARK.0 + (MARKS - 1) as f32 * MARK_GAP, theme_entry()),
                            t!("installer-strength"), move |canvas, pen| marks(canvas, pen, score as usize, accent));
        items.push(row(vec![form_label(t!("installer-strength")), meter]).gap(12.0));
        if !guess.is_empty() {
            items.push(note(guess));
        }
        if plan::like_a_pin(self.plan.lock, &self.disk_one) {
            items.push(label(t!("installer-disk-password-like-pin")).tone(Tone::Problem));
        } else if plan::mistyped(&self.disk_one, &self.disk_two) {
            items.push(label(t!("installer-mismatch")).tone(Tone::Problem));
        }
        if self.suggest_failed {
            items.push(label(t!("installer-suggest-failed")).tone(Tone::Problem));
        }
        if pin {
            items.extend(self.pin_boxes());
        }
        let keep = card(column(vec![
            tile_head("dialog-warning-symbolic", t!("installer-disk-write-down"), Vec::new()),
            label(t!("installer-disk-write-down-text")).width(Length::Fill),
        ]).gap(12.0));
        self.layout(t!("installer-disk-title").into(), vec![
            self.pair(card(column(items).gap(8.0)), keep),
        ])
    }

    fn pin_boxes(&self) -> Vec<Node<Msg>> {
        let mut items = vec![row(vec![
            self.labelled(t!("installer-pin"), self.password(&self.pin_one, t!("installer-pin"), "pin-one", Msg::PinOne)),
            self.labelled(t!("installer-pin-again"), self.password(&self.pin_two, t!("installer-pin-again"), "pin-two", Msg::PinTwo)),
        ]).gap(12.0)];
        let shaped = trindle_shared::chip_pin::way::new_pin_shaped(&self.pin_one);
        if !self.pin_one.is_empty() && !shaped {
            items.push(label(t!("installer-pin-digits")).tone(Tone::Problem));
        } else if shaped && plan::mistyped(&self.pin_one, &self.pin_two) {
            items.push(label(t!("installer-pin-mismatch")).tone(Tone::Problem));
        }
        items
    }

    fn about_you(&self) -> Node<Msg> {
        let (score, guess) = plan::password_strength(&self.one);
        let accent = self.accent;
        let meter = drawing((MARKS as f32 * MARK.0 + (MARKS - 1) as f32 * MARK_GAP, theme_entry()),
                            t!("installer-strength"), move |canvas, pen| marks(canvas, pen, score as usize, accent));
        let account_fault = Some(self.user.as_str()).filter(|n| !n.is_empty()).and_then(plan::username_fault)
            .or_else(|| Some(self.host.as_str()).filter(|n| !n.is_empty()).and_then(plan::hostname_fault));
        let head = |icon: &str, name: &str| (self.tall >= SHORT_WINDOW).then(|| tile_head(icon, name, Vec::new()));
        let boxed = |text: &str, name: &str, example: &str, typed: fn(String) -> Msg, key: &str|
            self.labelled(name, entry(text, example, typed).spoken(name).key(key));
        let mut account: Vec<Node<Msg>> = head("avatar-default-symbolic", t!("installer-account")).into_iter().collect();
        account.extend([
            boxed(&self.full, t!("installer-your-name"), t!("installer-your-name-example"), Msg::Full, "full"),
            row(vec![
                boxed(&self.user, t!("installer-user-name"), t!("installer-user-name-example"), Msg::User, "user"),
                boxed(&self.host, t!("installer-host-name"), t!("installer-host-name-example"), Msg::Host, "host"),
            ]).gap(12.0),
        ]);
        if let Some(f) = account_fault {
            account.push(label(f).tone(Tone::Problem));
        }
        let mut secret: Vec<Node<Msg>> = head("dialog-password-symbolic", t!("installer-your-password")).into_iter().collect();
        secret.extend([
            row(vec![
                self.labelled(t!("installer-password"), self.password(&self.one, t!("installer-password"), "one", Msg::One)),
                self.labelled(t!("installer-same-again"), self.password(&self.two, t!("installer-same-again"), "two", Msg::Two)),
            ]).gap(12.0),
            row(vec![form_label(t!("installer-strength")), meter]).gap(12.0),
        ]);
        if !guess.is_empty() {
            secret.push(note(guess));
        }
        if plan::mistyped(&self.one, &self.two) {
            secret.push(label(t!("installer-mismatch")).tone(Tone::Problem));
        }
        let gap = theme::bento().gap;
        self.layout(t!("installer-you-title").into(), vec![
            row(vec![card(column(account).gap(8.0)).height(Length::Fill), card(column(secret).gap(8.0)).height(Length::Fill)])
                .gap(gap).height(Length::Fill),
            self.questions(),
        ])
    }

    pub(super) fn ready(&self) -> Node<Msg> {
        let p = &self.plan;
        let name = &self.name;
        let disk = self.machine.disks.iter().find(|d| d.dev == p.disk());
        let (words, tone) = ready_sentence(&p.target, disk);
        let (sizes, size) = self.swap_now();
        let swap = if p.swap && !sizes.is_empty() { t!("installer-ready-swap", gb = size) } else { String::new() };
        let with_swap = |text: String| crate::common::words_list::sentences(&[text, swap.clone()]);
        let target = match &p.target {
            Some(Where::Erase { disk: dev }) => (t!("installer-ready-whole", disk = disk.map_or(dev.clone(), Disk::named)),
                                                 with_swap(t!("installer-ready-whole-text", name = name))),
            Some(Where::Beside { part, leave }) => (t!("installer-ready-beside", part = part),
                with_swap(t!("installer-ready-beside-text", part = part, size = plan::size(*leave), name = name))),
            None => (t!("installer-ready-no-disk").into(), t!("installer-ready-no-disk-text").into()),
        };
        let lock = match p.lock {
            Lock::None => (t!("installer-ready-plain").to_string(), t!("installer-ready-plain-text").to_string()),
            Lock::Password => (t!("installer-ready-locked").into(), t!("installer-ready-locked-password").into()),
            Lock::Chip => (t!("installer-ready-locked").into(), t!("installer-ready-locked-chip").into()),
            Lock::ChipPin => (t!("installer-ready-locked").into(), t!("installer-ready-locked-chip-pin").into()),
        };
        let desktop = self.bar.map(|bar| ("user-desktop-symbolic",
            (if bar { t!("settings-ring-where-bar") } else { t!("settings-ring-where-ring") }.to_string(),
             self.flatpak.map_or("", |on| if on { t!("installer-ready-flatpak") } else { t!("installer-ready-no-flatpak") }).to_string())));
        let tongue = self.machine.tongues.iter().find(|(c, _)| *c == p.trindle_language).map_or(p.trindle_language.as_str(), |(_, n)| n.as_str());
        let language = (plan::language_name(&p.locale), t!("installer-ready-language", trindle = tongue, keyboard = &p.layout, zone = &p.timezone));
        let security = t!("installer-ready-security-text", name = name);
        let mut facts = vec![
            ("drive-harddisk-symbolic", target),
            ("system-lock-screen-symbolic", lock),
            ("preferences-desktop-locale-symbolic", language),
        ];
        facts.extend(desktop);
        facts.push((crate::common::icons::UPDATE_ICON, (t!("installer-ready-security").to_string(), security)));
        let last = facts.len() - 1;
        let rows: Vec<Node<Msg>> = facts.into_iter().enumerate().map(|(i, (icon, (figure, words)))| {
            let r = row(vec![crate::settings::ui::icon(icon, 24.0),
                             column(std::iter::once(form_label(figure)).chain((!words.is_empty()).then(|| if i < last { note(words).cut() } else { note(words) })).collect()).gap(4.0).width(Length::Fill)])
                .gap(12.0).padding(1.0);
            (if i % 2 == 1 { r.banded() } else { card(r).snug().flat() }).height(Length::Fill)
        }).collect();
        let tone = if tone == Tone::Calm { Tone::Plain } else { tone };
        let head = column(vec![page_title(t!("installer-ready-title")), headline(words).tone(tone)]).gap(4.0);
        let facts = card(column(rows).gap(0.0).height(Length::Fill));
        let mut page = vec![head, facts.height(Length::Fill), note(t!("installer-ready-notice"))];
        page.extend(self.refused_here(""));
        column(page).gap(8.0)
    }

    pub(super) fn installing(&self) -> Node<Msg> {
        let (slide, cache) = (self.slide, self.cache.clone());
        let tour = drawing((400.0, 120.0), tour::title(slide), move |canvas, pen| tour::paint(canvas, pen, slide, &cache))
            .width(Length::Fill).height(Length::Fill).opacity(self.slide_seen);
        column(vec![
            self.heading(t!("installer-installing-title", name = &self.name), tour::title(slide)),
            card(column(vec![tile_head("help-about-symbolic", t!("installer-tour"), Vec::new()), tour]).gap(12.0))
                .height(Length::Fill),
        ]).gap(12.0)
    }

    pub(super) fn done(&self) -> Node<Msg> {
        let mut items = vec![];
        let unchipped = self.problems.iter().any(|p| p == t!("installer-chip-not-set-up"));
        if let Some(words) = keep_words(if unchipped { Lock::Password } else { self.plan.lock }) {
            items.push(card(column(vec![
                tile_head("dialog-password-symbolic", t!("installer-done-keep"), Vec::new()),
                lead(words).width(Length::Fill),
            ]).gap(12.0)).height(Length::Fill));
        }
        if !self.problems.is_empty() {
            let mut said = vec![tile_head("dialog-warning-symbolic", t!("installer-done-problems"), Vec::new())];
            said.extend(self.problems.iter().map(|p| lead(p.as_str()).tone(Tone::Problem).width(Length::Fill)));
            items.push(card(column(said).gap(12.0)).height(Length::Fill));
        }
        self.layout(t!("installer-done-title", name = &self.name), items)
    }

    pub(super) fn body(&self) -> Node<Msg> {
        match self.page {
            0 => self.start_page(),
            1 => self.disks_page(),
            2 => self.privacy(),
            DISK_PASSWORD => self.disk_password(),
            READY => self.ready(),
            ABOUT_YOU => self.about_you(),
            RUNNING => self.installing(),
            _ => self.done(),
        }
    }

    pub(super) fn foot(&self) -> Node<Msg> {
        let n = self.page;
        let missing = self.missing();
        let mut items = Vec::new();
        if (n > 0 && n <= READY && self.helper.is_none()) || (self.failed && !self.stuck) {
            items.push(button(crate::common::icons::BACK_ICON, t!("installer-back")).on_press(Msg::Back));
        }
        if n == 0 {
            items.push(label(t!("installer-try-keyboard")));
            items.push(entry(self.tried.clone(), t!("installer-try-keyboard-box"), Msg::Try).key("try")
                .width(Length::Fixed(280.0)));
        }
        if n == RUNNING || (n == ABOUT_YOU || n == READY) && (self.helper.is_some() || self.failed) {
            if self.failed {
                items.push(label(self.doing.clone()).tone(Tone::Problem).width(Length::Fill));
            } else {
                let figure = Some(crate::common::words_list::percent((self.share * 100.0).round() as i64));
                items.push(standard_ring_with(Some(self.share), figure, 34.0).width(Length::Shrink));
                items.push(column(vec![note(t!("installer-started")), label(self.doing.clone()).cut()]).gap(2.0).width(Length::Fill));
            }
        }
        items.push(space());
        if self.armed {
            items.push(note(self.arm_words()).tone(if self.erases() { Tone::Problem } else { Tone::Warn }));
        } else if let Some(m) = missing {
            items.push(note(m).polite());
        } else if n == ABOUT_YOU && self.flatpak == Some(false) {
            items.push(note(t!("installer-flatpak-no-browser")).tone(Tone::Warn).polite());
        }
        if self.helper.is_some() || self.stopping {
            let stop = button(crate::common::icons::STOP_ICON, t!("installer-halt"));
            let stop = stop.key("installer:stop");
            items.push(if self.stopping { stop.off(true) } else { stop.on_press(Msg::Stop) });
        }
        if n == DONE || self.stuck {
            items.push(main_action(crate::common::icons::RESTART_ICON, t!("installer-restart")).on_press(Msg::Restart).key("installer:restart"));
        } else if n != RUNNING && n != READY {
            items.push(main_action(crate::common::icons::NEXT_ICON, t!("installer-next")).on_press(Msg::Next).key("installer:next").off(missing.is_some() || self.failed));
        }
        if n == READY {
            let word = if self.armed { t!("installer-sure") } else { t!("installer-install") };
            let install = main_action(crate::common::icons::INSTALL_ICON, word).on_press(Msg::Install).key("installer:install")
                .off(self.helper.is_some());
            items.push(if self.erases() { install.cannot_be_undone() } else { install });
        }
        let side = || space().width(Length::Fixed(24.0));
        column(vec![space().height(Length::Fixed(4.0)), row(vec![side(), row(items).gap(theme::sheet().gap).width(Length::Fill), side()]).gap(0.0),
                    space().height(Length::Fixed(theme::sheet().page_padding))]).gap(0.0)
    }

}

pub(super) fn marks(canvas: &mut PixmapMut, pen: &Pen, score: usize, accent: Colour) {
    let s = pen.scale;
    let y = (canvas.height() as f32 - MARK.1 * s) / 2.0;
    for i in 0..MARKS {
        let x = i as f32 * (MARK.0 + MARK_GAP) * s;
        let r = crate::toolkit::widget::Rect { x, y, w: MARK.0 * s, h: MARK.1 * s };
        let Some(path) = crate::toolkit::ui::rounded(r, crate::toolkit::theme::corner_px(crate::toolkit::theme::Part::Badge, r.w.min(r.h), 1.0)) else { continue };
        let mut paint = Paint { anti_alias: true, ..Paint::default() };
        paint.set_color((if i < score { accent } else { pen.theme.bg }).to_skia());
        canvas.fill_path(&path, &paint, tiny_skia::FillRule::Winding, Transform::identity(), None);
    }
}

fn theme_entry() -> f32 {
    crate::toolkit::theme::sheet().entry_height
}

pub(super) fn ready_sentence(target: &Option<Where>, shown: Option<&Disk>) -> (String, Tone) {
    match (target, shown) {
        (Some(Where::Erase { .. }), Some(d)) => (t!("installer-ready-replaced-known", disk = d.named(), holds = d.holds()), Tone::Warn),
        (Some(Where::Erase { disk }), None) => (t!("installer-ready-replaced", disk = disk), Tone::Warn),
        (Some(Where::Beside { part, .. }), _) => (t!("installer-ready-kept", part = part), Tone::Warn),
        (None, _) => (t!("installer-ready-none").into(), Tone::Problem),
    }
}

pub(super) fn keep_words(lock: Lock) -> Option<&'static str> {
    match lock {
        Lock::None => None,
        Lock::Chip => Some(t!("installer-keep-chip")),
        Lock::ChipPin => Some(t!("installer-keep-chip-pin")),
        Lock::Password => Some(t!("installer-keep-password")),
    }
}
