//! The small window a menu line that asks opens.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use crate::plugins::{self, plain_answer, MenuItem, ANSWER_MAX};
use crate::ring::ctx::Ctx;
use crate::toolkit::t;
use crate::toolkit::ui::{App, Shown};
use crate::toolkit::widget::{card, column, entry, label, main_word, row, space, word_button, Length, Node};
use crate::toolkit::window::Kind;

pub const NAME: &str = "trindle-float-ask";
const SIZE: (u32, u32) = (400, 260);

#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    Typed(usize, String),
    Save,
    Cancel,
}

pub struct Form {
    plugin: String,
    item: String,
    ask: Vec<(String, String)>,
    answers: Vec<String>,
    end: Rc<dyn Fn()>,
}

pub fn title_of(plugin: &str, line: &str) -> String {
    format!("{plugin}: {line}")
}

impl Form {
    fn new(plugin: &str, item: &MenuItem, end: Rc<dyn Fn()>) -> Form {
        Form { plugin: plugin.into(), item: item.id.clone(), ask: item.ask.clone(), answers: vec![String::new(); item.ask.len()], end }
    }

    pub fn ready(&self) -> bool {
        self.answers.iter().all(|a| !plain_answer(a).is_empty())
    }

    pub fn command(&self) -> Option<Vec<String>> {
        self.ready().then(|| {
            let mut argv: Vec<String> = ["trindle-plugin", "run", &self.plugin, "menu", &self.item].map(String::from).into();
            argv.extend(self.answers.iter().map(|a| plain_answer(a)));
            argv
        })
    }
}

impl App for Form {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Typed(n, text) => {
                if let Some(a) = self.answers.get_mut(n) {
                    *a = text.chars().take(ANSWER_MAX).collect();
                }
            }
            Msg::Save => {
                if let Some(argv) = self.command() {
                    crate::common::run::spawn(&argv.iter().map(String::as_str).collect::<Vec<_>>());
                    (self.end)();
                }
            }
            Msg::Cancel => (self.end)(),
        }
    }

    fn view(&self) -> Node<Msg> {
        let mut parts: Vec<Node<Msg>> = self.ask.iter().enumerate().map(|(n, (_, words))| {
            let typing = entry(self.answers[n].clone(), words.clone(), move |text| Msg::Typed(n, text)).key(format!("ask{n}")).on_submit(Msg::Save).width(Length::Fill);
            column(vec![label(words.clone()), if n == 0 { typing.first().grab(0) } else { typing }]).gap(4.0)
        }).collect();
        let save = if self.ready() { main_word(t!("ring-float-ask-save")).on_press(Msg::Save) } else { space() };
        parts.push(row(vec![space(), word_button(t!("ring-float-ask-cancel")).on_press(Msg::Cancel), save]).gap(8.0).width(Length::Fill));
        column(vec![card(column(parts).gap(12.0))]).padding(24.0).on_escape(Msg::Cancel)
    }
}

thread_local! {
    static OPEN: RefCell<Option<Shown<Form>>> = const { RefCell::new(None) };
}

pub fn choose(ctx: &Rc<Ctx>, plugin: &str, item: &MenuItem) {
    if item.ask.is_empty() {
        crate::common::run::spawn(&["trindle-plugin", "run", plugin, "menu", &item.id]);
        return;
    }
    let name = plugins::find(plugin).map_or_else(|| plugin.to_string(), |p| p.name);
    let lp = ctx.lp.clone();
    let end: Rc<dyn Fn()> = Rc::new(move || lp.after(Duration::ZERO, || OPEN.with(|o| drop(o.borrow_mut().take()))));
    let kind = Kind::Window { title: title_of(&name, &item.label), app_id: NAME.into() };
    let Some(shown) = Shown::open(&ctx.lp, &ctx.display, kind, SIZE, Form::new(plugin, item, end.clone())) else { return };
    shown.fit();
    shown.window.on_close(move || end());
    OPEN.with(|o| *o.borrow_mut() = Some(shown));
}

#[cfg(test)]
pub fn test_form(plugin: &str, item: &MenuItem) -> Form {
    Form::new(plugin, item, Rc::new(|| {}))
}
