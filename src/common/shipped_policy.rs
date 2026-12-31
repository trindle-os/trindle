//! Tests' reading of the polkit files that go out with Trindle, as polkit reads them.

use quick_xml::events::Event;
use quick_xml::Reader;

pub const POLICY: &str = include_str!("../../system/polkit/org.trindle.admin.policy");
pub const RULES: &str = include_str!("../../system/polkit/60-trindle.rules");

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Action {
    pub id: String,
    pub description: String,
    pub message: String,
    pub step: Option<String>,
    pub allow_any: String,
    pub allow_inactive: String,
    pub allow_active: String,
}

pub fn actions(xml: &str) -> Vec<Action> {
    let mut reader = Reader::from_str(xml);
    let (mut all, mut now): (Vec<Action>, Option<Action>) = (Vec::new(), None);
    let (mut tag, mut key) = (String::new(), String::new());
    loop {
        match reader.read_event().expect("the policy is well-formed XML") {
            Event::Start(e) => {
                tag = String::from_utf8_lossy(e.name().as_ref()).into_owned();
                let attr = |name: &str| e.attributes().flatten().find(|a| a.key.as_ref() == name.as_bytes())
                    .map(|a| String::from_utf8_lossy(&a.value).into_owned());
                match tag.as_str() {
                    "action" => now = Some(Action { id: attr("id").expect("an action has an id"), ..Action::default() }),
                    "annotate" => key = attr("key").unwrap_or_default(),
                    _ => {}
                }
            }
            Event::Text(t) => {
                let text = t.decode().expect("text").trim().to_string();
                let Some(a) = now.as_mut().filter(|_| !text.is_empty()) else { continue };
                match tag.as_str() {
                    "description" => a.description = text,
                    "message" => a.message = text,
                    "allow_any" => a.allow_any = text,
                    "allow_inactive" => a.allow_inactive = text,
                    "allow_active" => a.allow_active = text,
                    "annotate" if key == "org.freedesktop.policykit.exec.argv1" => a.step = Some(text),
                    _ => {}
                }
            }
            Event::End(e) if e.name().as_ref() == b"action" => all.extend(now.take()),
            Event::Eof => return all,
            _ => {}
        }
    }
}

pub fn rule_ids(rules: &str) -> Vec<String> {
    let mut ids: Vec<String> = rules.split('"').skip(1).step_by(2).filter(|w| w.starts_with("org.") || w.starts_with("net.")).map(String::from).collect();
    ids.dedup();
    ids
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actions_are_read_with_their_step_and_answers() {
        let xml = "<policyconfig><action id=\"a.b\"><description>D</description><message>M</message>\
                   <defaults><allow_any>no</allow_any><allow_inactive>no</allow_inactive><allow_active>auth_admin</allow_active></defaults>\
                   <annotate key=\"org.freedesktop.policykit.exec.path\">/x</annotate>\
                   <annotate key=\"org.freedesktop.policykit.exec.argv1\">step</annotate></action></policyconfig>";
        let got = actions(xml);
        assert_eq!(got.len(), 1);
        assert_eq!((got[0].id.as_str(), got[0].step.as_deref(), got[0].allow_active.as_str()), ("a.b", Some("step"), "auth_admin"));
    }
}
