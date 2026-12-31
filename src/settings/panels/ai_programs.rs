//! AI programs.

use std::io;
use std::path::{Path, PathBuf};

use crate::common::files::home;
use crate::settings::ui::{no_chooser, group, headline, line, on, page, Cause, Kit, Msg, Page};
use super::claude_backup::{self as backup, Done, Fail, Places};
use crate::common::run::on_thread;
use crate::store::{fence, fence_broker};
use crate::common::file_ask::Asking;
use crate::toolkit::t;
use zeroize::{Zeroize, Zeroizing};
use crate::toolkit::widget::{button, entry, note, remove, secret_entry, switch, Node, Secret};

const FENCE: &str = "ai:fence";
const PROGRAM: &str = "ai:program";
const SHARE: &str = "ai:share";
const HOST: &str = "ai:host";
const KEYS: &str = "ai:keys";
const NET: &str = "ai:net";
const NET_ADD: &str = "ai:net-add";
const SAVE_COPY: &str = "ai:copy-save";
const PUT_BACK: &str = "ai:copy-back";
const COPY_DIR: &str = "ai:copy-dir";

pub struct AiPrograms {
    root: PathBuf,
    home: PathBuf,
    enabled: bool,
    programs: Vec<(String, bool)>,
    own: Vec<String>,
    shared: Vec<fence::Share>,
    hosts: Vec<String>,
    names: Vec<String>,
    public: Option<String>,
    typed_program: String,
    typed_host: String,
    typed_key: Zeroizing<String>,
    typed_net: String,
    net_on: bool,
    net_hosts: Vec<String>,
    asking: Option<Asking>,
    copy_folders: Vec<PathBuf>,
    installed: Vec<String>,
}

impl Default for AiPrograms {
    fn default() -> Self {
        AiPrograms {
            root: fence::root(), home: home(), enabled: true, programs: Vec::new(), own: Vec::new(), shared: Vec::new(), hosts: Vec::new(),
            names: Vec::new(), public: None, typed_program: String::new(), typed_host: String::new(), typed_key: Zeroizing::default(), typed_net: String::new(), net_on: false, net_hosts: Vec::new(), asking: None, copy_folders: Vec::new(), installed: Vec::new(),
        }
    }
}

impl AiPrograms {
    fn look(&mut self) {
        self.enabled = fence::enabled(&self.root);
        self.programs = fence::programs(&self.root);
        self.installed = self.programs.iter().map(|p| p.0.clone()).filter(|n| fence::installed(&self.root, n)).collect();
        self.own = fence::uses_own_settings(&self.root);
        self.shared = fence::shared(&self.root, &self.home);
        self.hosts = fence::ssh_hosts(&self.root);
        self.names = fence::typed_env(&self.root).into_iter().map(|(k, _)| k).collect();
        self.public = fence_broker::public_key(&self.root);
        self.net_on = fence::net_limit(&self.root).is_some();
        self.net_hosts = fence::net_hosts(&self.root);
        self.copy_folders = backup::folders(&self.root);
    }

    fn own_press() -> bool {
        crate::toolkit::window::persons_own(crate::common::person_only::AI_PROGRAMS)
    }

    fn finish<E: Cause>(&mut self, kit: &mut Kit, key: &str, result: Result<(), E>) {
        self.look();
        let why = result.err().map(|e| e.words(t!("settings-ai-not-changed")));
        kit.done(key, why.as_deref(), t!("settings-ai-saved"));
    }

    fn fence(&mut self, kit: &mut Kit, on: bool) {
        if !Self::own_press() {
            return;
        }
        let r = fence::set_enabled(&self.root, on);
        self.finish(kit, FENCE, r);
    }

    fn set_program(&mut self, kit: &mut Kit, name: &str, on: bool) {
        if !Self::own_press() {
            return;
        }
        let mut list = self.programs.clone();
        if let Some(p) = list.iter_mut().find(|p| p.0 == name) {
            p.1 = on;
        }
        let r = fence::set_programs(&self.root, &list);
        self.finish(kit, PROGRAM, r);
    }

    fn drop_program(&mut self, kit: &mut Kit, name: &str) {
        if !Self::own_press() {
            return;
        }
        let list: Vec<(String, bool)> = self.programs.iter().filter(|p| p.0 != name).cloned().collect();
        let r = fence::set_programs(&self.root, &list);
        self.finish(kit, PROGRAM, r);
    }

    fn add_program(&mut self, kit: &mut Kit) {
        if !Self::own_press() {
            return;
        }
        let name = self.typed_program.trim().to_string();
        if fence::program_name_ok(&name) && !fence::installed(&self.root, &name) {
            self.finish(kit, PROGRAM, Err::<(), _>(t!("settings-ai-not-installed")));
            return;
        }
        let mut list = self.programs.clone();
        list.push((name, true));
        let r = fence::set_programs(&self.root, &list);
        if r.is_ok() {
            self.typed_program.clear();
        }
        self.finish(kit, PROGRAM, r);
    }

    fn own_settings(&mut self, kit: &mut Kit, name: &str, on: bool) {
        if !Self::own_press() {
            return;
        }
        let r = fence::set_uses_own_settings(&self.root, name, on);
        self.finish(kit, PROGRAM, r);
    }

    fn copy(&mut self, kit: &mut Kit, key: &'static str, putting_back: bool) {
        if !Self::own_press() || kit.working(SAVE_COPY) || kit.working(PUT_BACK) {
            return;
        }
        kit.start(key, t!("settings-ai-copy-working")).expect(30.0);
        kit.hush(key);
        let places = Places::new(&self.root, &self.home);
        let back = kit.then::<AiPrograms, Result<Done, Fail>>(move |me, k, r| me.copied(k, key, r));
        on_thread(move || {
            let proc = Path::new("/proc");
            if putting_back { backup::restore(&places, proc) } else { backup::save(&places, proc) }
        }, back);
    }

    fn copied(&mut self, kit: &mut Kit, key: &str, result: Result<Done, Fail>) {
        let words = match &result {
            Ok(d) if d.left_out > 0 => t!("settings-ai-copy-left-out", count = d.left_out.to_string()).to_string(),
            Ok(_) => String::new(),
            Err(e) => e.words(t!("settings-ai-copy-not-done")),
        };
        kit.finish(key, result.is_ok(), "");
        if !words.is_empty() {
            kit.say(key, &words, result.is_ok(), false);
        }
    }

    fn choose_copy_folder(&mut self, kit: &mut Kit) {
        if !Self::own_press() {
            return;
        }
        if kit.session_for(COPY_DIR).is_none() {
            return;
        }
        let back = kit.then::<AiPrograms, Option<PathBuf>>(|me, k, path| me.copy_folder_chosen(k, path));
        self.asking = super::wallpaper::pick_folder(&kit.events, t!("settings-ai-copy-choose"), &self.home, back);
        kit.started(COPY_DIR, self.asking.is_some(), no_chooser());
    }

    fn copy_folder_chosen(&mut self, kit: &mut Kit, path: Option<PathBuf>) {
        self.asking = None;
        let Some(path) = path else {
            kit.unanswered(COPY_DIR);
            return;
        };
        let (root, home) = (self.root.clone(), self.home.clone());
        let back = kit.then::<AiPrograms, Result<(), Fail>>(|me, k, r| me.finish(k, COPY_DIR, r));
        on_thread(move || backup::add_folder(&root, &home, &path), back);
    }

    fn drop_copy_folder(&mut self, kit: &mut Kit, path: &Path) {
        if !Self::own_press() {
            return;
        }
        let (root, path) = (self.root.clone(), path.to_path_buf());
        let back = kit.then::<AiPrograms, io::Result<()>>(|me, k, r| me.finish(k, COPY_DIR, r));
        on_thread(move || backup::drop_folder(&root, &path), back);
    }

    fn choose_folder(&mut self, kit: &mut Kit) {
        if !Self::own_press() {
            return;
        }
        if kit.session_for(SHARE).is_none() {
            return;
        }
        let back = kit.then::<AiPrograms, Option<PathBuf>>(|me, k, path| me.chosen(k, path));
        self.asking = super::wallpaper::pick_folder(&kit.events, t!("settings-ai-choose-folder"), &self.home, back);
        kit.started(SHARE, self.asking.is_some(), no_chooser());
    }

    pub(crate) fn chosen(&mut self, kit: &mut Kit, path: Option<PathBuf>) {
        self.asking = None;
        let Some(path) = path else {
            kit.unanswered(SHARE);
            return;
        };
        self.share(kit, path, false);
    }

    fn read_only(&mut self, kit: &mut Kit, path: &Path, read_only: bool) {
        if !Self::own_press() {
            return;
        }
        if read_only {
            return self.share_now(kit, path, true);
        }
        self.share(kit, path.to_path_buf(), false);
    }

    fn share(&mut self, kit: &mut Kit, path: PathBuf, read_only: bool) {
        let thing = crate::common::password_ask::shown_path(&path.to_string_lossy());
        crate::settings::ui::guarded::<AiPrograms>(kit, crate::common::password_ask::Guard::AiShare, &thing, SHARE, move |me, k| me.share_now(k, &path, read_only));
    }

    fn share_now(&mut self, kit: &mut Kit, path: &Path, read_only: bool) {
        let r = fence::share(&self.root, &self.home, path, read_only, true).map(|_| ());
        self.finish(kit, SHARE, r);
    }

    fn unshare(&mut self, kit: &mut Kit, path: &Path) {
        if !Self::own_press() {
            return;
        }
        let r = fence::unshare(&self.root, path);
        self.finish(kit, SHARE, r);
    }

    fn hosts_set(&mut self, kit: &mut Kit, list: Vec<String>) {
        if !Self::own_press() {
            return;
        }
        let r = fence::set_ssh_hosts(&self.root, &list);
        if r.is_ok() {
            self.typed_host.clear();
        }
        self.finish(kit, HOST, r);
    }

    fn add_host(&mut self, kit: &mut Kit) {
        let mut list = self.hosts.clone();
        list.push(self.typed_host.trim().to_string());
        self.hosts_set(kit, list);
    }

    fn make_key(&mut self, kit: &mut Kit) {
        if !Self::own_press() {
            return;
        }
        let r = fence_broker::make_key(&self.root.join("ssh")).map_err(|e| e.words(t!("settings-ai-key-not-made")));
        self.finish(kit, HOST, r);
    }

    fn add_key(&mut self, kit: &mut Kit) {
        if !Self::own_press() {
            return;
        }
        let r = fence::parse_typed(&self.typed_key).and_then(|new| {
            let mut all = fence::typed_env(&self.root);
            all.extend(new);
            fence::set_typed_env(&self.root, &all)
        });
        if r.is_ok() {
            self.typed_key.zeroize();
        }
        self.finish(kit, KEYS, r);
    }

    fn drop_key(&mut self, kit: &mut Kit, name: &str) {
        if !Self::own_press() {
            return;
        }
        let kept: Vec<fence::Typed> = fence::typed_env(&self.root).into_iter().filter(|(k, _)| k != name).collect();
        let r = fence::set_typed_env(&self.root, &kept);
        self.finish(kit, KEYS, r);
    }

    fn net_limit(&mut self, kit: &mut Kit, on: bool) {
        if !Self::own_press() {
            return;
        }
        let r = fence::set_net_limit(&self.root, on);
        self.finish(kit, NET, r);
    }

    fn net_hosts_set(&mut self, kit: &mut Kit, list: Vec<String>) {
        if !Self::own_press() {
            return;
        }
        let r = fence::set_net_hosts(&self.root, &list);
        if r.is_ok() {
            self.typed_net.clear();
        }
        self.finish(kit, NET_ADD, r);
    }

    fn add_net(&mut self, kit: &mut Kit) {
        let mut list = self.net_hosts.clone();
        list.push(self.typed_net.trim().to_string());
        self.net_hosts_set(kit, list);
    }

    fn net_card(&self, kit: &Kit) -> Node<Msg> {
        let toggle = switch(self.net_on, t!("settings-ai-limit-net"), |v| on::<AiPrograms>(move |me, k| me.net_limit(k, v)));
        let mut rows = vec![line(t!("settings-ai-limit-net"))
            .key(NET).control(toggle).node(kit)];
        for h in &self.net_hosts {
            let name = h.clone();
            let take = remove(crate::common::icons::REMOVE_ICON, t!("settings-ai-stop-site")).on_press(on::<AiPrograms>(move |me, k| {
                let list = me.net_hosts.iter().filter(|x| **x != name).cloned().collect();
                me.net_hosts_set(k, list);
            }));
            rows.push(line(h.clone()).key(format!("ai:net:{h}")).control(take).node(kit));
        }
        let typed = entry(self.typed_net.clone(), t!("settings-ai-eg-site"), |t| on::<AiPrograms>(move |me, _| me.typed_net = t.clone()))
            .on_submit(on::<AiPrograms>(|me, k| me.add_net(k)));
        let add = button(crate::common::icons::ADD_ICON, t!("settings-ai-let-site")).on_press(on::<AiPrograms>(|me, k| me.add_net(k)));
        rows.push(line(t!("settings-ai-add-site")).key(NET_ADD).control(add).below(typed).node(kit));
        group(t!("settings-ai-network")).icon("network-wired-symbolic")
            .about(t!("settings-ai-network-about"))
            .span(6, 6).rows(rows).node(kit)
    }

    fn fence_card(&self, kit: &Kit) -> Node<Msg> {
        let toggle = switch(self.enabled, t!("settings-ai-keep-inside"), |v| on::<AiPrograms>(move |me, k| me.fence(k, v)));
        let sub = if self.enabled { "" } else { t!("settings-ai-fence-off") };
        group(t!("settings-ai-the-fence")).icon("security-high-symbolic")
            .about(t!("settings-ai-fence-about"))
            .span(6, 6)
            .rows(vec![line(t!("settings-ai-keep-inside")).sub(sub).key(FENCE).control(toggle).node(kit)])
            .node(kit)
    }

    fn programs_card(&self, kit: &Kit) -> Node<Msg> {
        let mut rows: Vec<Node<Msg>> = Vec::new();
        for (name, fenced) in self.programs.iter().filter(|p| self.installed.contains(&p.0)) {
            let n = name.clone();
            let toggle = switch(*fenced, t!("settings-ai-fence-name", name = name), move |v| {
                let n = n.clone();
                on::<AiPrograms>(move |me, k| me.set_program(k, &n, v))
            });
            let n = name.clone();
            let take = remove(crate::common::icons::REMOVE_ICON, t!("settings-ai-take-off", name = name))
                .on_press(on::<AiPrograms>(move |me, k| me.drop_program(k, &n)));
            rows.push(line(name.clone()).key(format!("ai:program:{name}")).controls(vec![toggle, take]).node(kit));
            if !fence::own_settings_of(name).is_empty() {
                let n = name.clone();
                let mine = switch(self.own.contains(name), t!("settings-ai-own-for", name = name), move |v| {
                    let n = n.clone();
                    on::<AiPrograms>(move |me, k| me.own_settings(k, &n, v))
                });
                rows.push(line(t!("settings-ai-own"))
                    .key(format!("ai:own:{name}")).control(mine).node(kit));
            }
        }
        if self.installed.is_empty() {
            rows.push(note(t!("settings-ai-none-installed")).off(true));
        }
        let typed = entry(self.typed_program.clone(), t!("settings-ai-eg-program"), |t| on::<AiPrograms>(move |me, _| me.typed_program = t.clone()))
            .on_submit(on::<AiPrograms>(|me, k| me.add_program(k)));
        let add = button(crate::common::icons::ADD_ICON, t!("settings-ai-add-program")).on_press(on::<AiPrograms>(|me, k| me.add_program(k)));
        rows.push(line(t!("settings-ai-add-program")).key(PROGRAM).control(add).below(typed).node(kit));
        group(t!("settings-ai-title")).icon("application-x-executable-symbolic")
            .about(t!("settings-ai-programs-about"))
            .span(12, 12).wide_by_choice().rows(rows).node(kit)
    }

    fn shared_card(&self, kit: &Kit) -> Node<Msg> {
        let mut rows: Vec<Node<Msg>> = Vec::new();
        if self.shared.is_empty() {
            rows.push(line(t!("settings-ai-nothing-shared")).node(kit));
        }
        for s in &self.shared {
            let (p, q) = (s.path.clone(), s.path.clone());
            let ro = switch(s.read_only, t!("settings-ai-only-read"), move |v| {
                let p = p.clone();
                on::<AiPrograms>(move |me, k| me.read_only(k, &p, v))
            });
            let take = remove(crate::common::icons::REMOVE_ICON, t!("settings-ai-make-private"))
                .on_press(on::<AiPrograms>(move |me, k| me.unshare(k, &q)));
            rows.push(line(s.path.to_string_lossy().into_owned()).sub(t!("settings-ai-only-read-short")).key(format!("ai:share:{}", s.path.display()))
                .controls(vec![ro, take]).node(kit));
        }
        let add = button(crate::common::icons::ADD_ICON, t!("settings-ai-share-folder")).on_press(on::<AiPrograms>(|me, k| me.choose_folder(k)));
        rows.push(line(t!("settings-ai-share-folder")).key(SHARE).control(add).node(kit));
        group(t!("settings-ai-shared")).icon("folder-symbolic")
            .about(t!("settings-ai-shared-about"))
            .span(6, 6).rows(rows).node(kit)
    }

    fn copy_card(&self, kit: &Kit) -> Node<Msg> {
        let mut rows: Vec<Node<Msg>> = Vec::new();
        let save = button("document-save-symbolic", t!("settings-ai-copy-save")).on_press(on::<AiPrograms>(|me, k| me.copy(k, SAVE_COPY, false)));
        rows.push(line(t!("settings-ai-copy-save")).key(SAVE_COPY).control(save).node(kit));
        let back = button(crate::common::icons::RESTORE_ICON, t!("settings-ai-copy-back")).on_press(on::<AiPrograms>(|me, k| me.copy(k, PUT_BACK, true)));
        rows.push(line(t!("settings-ai-copy-back")).key(PUT_BACK).control(back).node(kit));
        for p in &self.copy_folders {
            let q = p.clone();
            let take = remove(crate::common::icons::REMOVE_ICON, t!("settings-ai-copy-forget"))
                .on_press(on::<AiPrograms>(move |me, k| me.drop_copy_folder(k, &q)));
            rows.push(line(p.to_string_lossy().into_owned()).key(format!("ai:copy-dir:{}", p.display())).control(take).node(kit));
        }
        let add = button(crate::common::icons::ADD_ICON, t!("settings-ai-copy-add")).on_press(on::<AiPrograms>(|me, k| me.choose_copy_folder(k)));
        rows.push(line(t!("settings-ai-copy-add")).key(COPY_DIR).control(add).node(kit));
        group(t!("settings-ai-copy-title")).icon("document-save-symbolic").about(t!("settings-ai-copy-about"))
            .span(6, 6).rows(rows).node(kit)
    }

    fn ssh_card(&self, kit: &Kit) -> Node<Msg> {
        let mut rows: Vec<Node<Msg>> = Vec::new();
        for h in &self.hosts {
            let name = h.clone();
            let take = remove(crate::common::icons::REMOVE_ICON, t!("settings-ai-stop-computer")).on_press(on::<AiPrograms>(move |me, k| {
                let list = me.hosts.iter().filter(|x| **x != name).cloned().collect();
                me.hosts_set(k, list);
            }));
            rows.push(line(h.clone()).key(format!("ai:host:{h}")).control(take).node(kit));
        }
        let typed = entry(self.typed_host.clone(), t!("settings-ai-eg-computer"), |t| on::<AiPrograms>(move |me, _| me.typed_host = t.clone()))
            .on_submit(on::<AiPrograms>(|me, k| me.add_host(k)));
        let add = button(crate::common::icons::ADD_ICON, t!("settings-ai-let-computer")).on_press(on::<AiPrograms>(|me, k| me.add_host(k)));
        rows.push(line(t!("settings-ai-add-computer")).key(HOST).control(add).below(typed).node(kit));
        match &self.public {
            Some(key) => rows.push(note(t!("settings-ai-put-key", key = key))),
            None => {
                let make = button("dialog-password-symbolic", t!("settings-ai-make-key")).on_press(on::<AiPrograms>(|me, k| me.make_key(k)));
                rows.push(line(t!("settings-ai-make-key-for")).control(make).node(kit));
            }
        }
        group(t!("settings-ai-ssh")).icon("network-server-symbolic")
            .about(t!("settings-ai-ssh-about"))
            .span(6, 6).rows(rows).node(kit)
    }

    fn keys_card(&self, kit: &Kit) -> Node<Msg> {
        let mut rows: Vec<Node<Msg>> = Vec::new();
        for n in &self.names {
            let name = n.clone();
            let take = remove(crate::common::icons::REMOVE_ICON, t!("settings-ai-stop-key")).on_press(on::<AiPrograms>(move |me, k| me.drop_key(k, &name)));
            rows.push(line(n.clone()).key(format!("ai:key:{n}")).control(take).node(kit));
        }
        let typed = secret_entry(&self.typed_key, t!("settings-ai-eg-key"), |t| on::<AiPrograms>(move |me, _| me.typed_key = Zeroizing::new(t.to_string())))
            .on_submit(on::<AiPrograms>(|me, k| me.add_key(k))).secret_of(Secret::Key).key("ai:key-entry");
        let add = button(crate::common::icons::ADD_ICON, t!("settings-ai-give-key")).on_press(on::<AiPrograms>(|me, k| me.add_key(k)));
        rows.push(line(t!("settings-ai-add-key")).key(KEYS).control(add).below(typed).node(kit));
        group(t!("settings-ai-keys")).icon("dialog-password-symbolic")
            .about(t!("settings-ai-keys-about"))
            .span(6, 6).rows(rows).node(kit)
    }
}

impl Page for AiPrograms {
    fn id(&self) -> &'static str {
        "ai-programs"
    }
    fn title(&self) -> &'static str {
        t!("settings-ai-title")
    }
    fn icon(&self) -> &'static str {
        "security-high-symbolic"
    }
    fn keywords(&self) -> &'static str {
        t!("settings-ai-keywords")
    }
    fn shown(&mut self, _kit: &mut Kit) {
        self.look();
    }
    fn hidden(&mut self, _kit: &mut Kit) {
        self.typed_key.zeroize();
    }
    fn view(&self, kit: &Kit) -> Node<Msg> {
        let items = vec![
            headline(t!("settings-ai-note")),
            self.fence_card(kit),
            self.shared_card(kit),
            self.ssh_card(kit),
            self.keys_card(kit),
            self.net_card(kit),
            self.copy_card(kit),
            self.programs_card(kit),
        ];
        page(kit, self.title(), self.help(), items)
    }
}

#[cfg(test)]
impl AiPrograms {
    pub(crate) fn made_up_in(root: PathBuf, home: PathBuf) -> AiPrograms {
        AiPrograms { root, home, shared: Vec::new(), ..AiPrograms::made_up() }
    }

    pub(crate) fn made_up() -> AiPrograms {
        AiPrograms {
            root: PathBuf::from("/nonexistent/ai"), home: PathBuf::from("/home/john"), enabled: true,
            programs: [("claude", true), ("codex", false), ("aider", true)].iter().map(|(n, o)| (n.to_string(), *o)).collect(),
            own: vec!["claude".into()],
            shared: vec![fence::Share { path: "/home/john/Projects".into(), read_only: false }, fence::Share { path: "/home/john/Statements".into(), read_only: true }],
            hosts: vec!["nas.example.com".into()], names: vec!["ANTHROPIC_API_KEY".into()], public: Some("ssh-ed25519 AAAA example".into()),
            typed_program: String::new(), typed_host: String::new(), typed_key: Zeroizing::default(), typed_net: String::new(), net_on: false, net_hosts: vec!["api.anthropic.com".into()], asking: None, copy_folders: vec![PathBuf::from("/home/john/Projects")],
            installed: vec!["claude".into(), "codex".into(), "aider".into()],
        }
    }
}

#[cfg(test)]
mod secret_tests {
    use super::*;

    #[test]
    fn a_key_typed_and_not_sent_is_cleared_when_the_page_is_left() {
        let events = crate::toolkit::event::Loop::new();
        let asks = events.post(|_: crate::settings::ui::Do| {});
        let mut kit = Kit::new(events, asks, None, None);
        let mut page = AiPrograms::made_up();
        page.typed_key = Zeroizing::new("sk-example-not-real".into());
        page.hidden(&mut kit);
        assert!(page.typed_key.is_empty());
    }

    #[test]
    fn sharing_a_folder_or_letting_ai_write_in_it_asks_for_the_password() {
        use crate::common::password_ask::{self, Guard};
        use crate::settings::ui::stand::Stand;
        let dir = crate::common::files::private_temp("ai-share-ask").unwrap();
        let (root, home) = (dir.join("ai"), dir.join("home"));
        let folder = home.join("Projects");
        std::fs::create_dir_all(&folder).unwrap();
        let mut page = AiPrograms::made_up();
        (page.root, page.home, page.shared) = (root.clone(), home.clone(), Vec::new());
        let mut s = Stand::new(Box::new(page));
        let shared = |root: &Path, home: &Path| fence::shared(root, home).into_iter().map(|sh| (sh.path, sh.read_only)).collect::<Vec<_>>();
        let thing = password_ask::shown_path(&folder.to_string_lossy());
        let ((), asked) = password_ask::refused(|| s.page::<AiPrograms, _>(|p, k| p.chosen(k, Some(folder.clone()))));
        s.turn();
        assert_eq!(asked, [(Guard::AiShare, thing.clone())]);
        assert!(shared(&root, &home).is_empty(), "a folder was shared with the password box closed");
        assert_eq!(s.red(SHARE).as_deref(), Some("Password not given"));
        let ((), asked) = password_ask::given(|| s.page::<AiPrograms, _>(|p, k| p.chosen(k, Some(folder.clone()))));
        s.turn();
        assert_eq!(asked.len(), 1);
        assert_eq!(shared(&root, &home), [(folder.clone(), false)]);
        let ((), asked) = password_ask::given(|| s.page::<AiPrograms, _>(|p, k| p.share_now(k, &folder, true)));
        assert!(asked.is_empty());
        let ((), asked) = password_ask::refused(|| s.page::<AiPrograms, _>(|p, k| p.share(k, folder.clone(), false)));
        s.turn();
        assert_eq!(asked, [(Guard::AiShare, thing)]);
        assert_eq!(shared(&root, &home), [(folder.clone(), true)], "AI programs were let write with the password box closed");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_failed_change_names_a_full_disk() {
        let events = crate::toolkit::event::Loop::new();
        let asks = events.post(|_: crate::settings::ui::Do| {});
        let mut kit = Kit::new(events, asks, None, None);
        let mut page = AiPrograms::made_up();
        page.finish(&mut kit, NET, Err(std::io::Error::from_raw_os_error(28)));
        let (words, red) = kit.said(NET).map(|(w, red)| (w.to_string(), red)).unwrap();
        assert!(red && words.contains(t!("settings-common-why-full")), "the cause was dropped: {words}");
    }

    #[test]
    fn only_programs_on_this_computer_are_listed() {
        let events = crate::toolkit::event::Loop::new();
        let asks = events.post(|_: crate::settings::ui::Do| {});
        let kit = Kit::new(events, asks, None, None);
        let mut page = AiPrograms::made_up();
        page.installed = vec!["claude".into()];
        let said = page.programs_card(&kit).said();
        assert!(said.iter().any(|s| s == "claude") && !said.iter().any(|s| s == "codex" || s == "aider"), "{said:?}");
        page.installed.clear();
        let said = page.programs_card(&kit).said();
        assert!(said.iter().any(|s| s == t!("settings-ai-none-installed")) && !said.iter().any(|s| s == "claude"), "{said:?}");
        let mut ui = crate::toolkit::ui::Ui::new(page.programs_card(&kit), crate::toolkit::theme::Theme::new(true, "#fbc711"));
        ui.lay_at(900, 600);
        let head = ui.pressables().first().map(|(id, _)| id.clone()).unwrap_or_default();
        assert!(ui.pressables().iter().any(|(id, kind)| *kind == "button" && *id != head), "adding a program is not open: {:?}", ui.pressables());
    }
}
