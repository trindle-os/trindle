//! Which links a box may have opened outside it, and what is left of each.

pub const MOST: usize = 16 * 1024;
const SCHEME_MOST: usize = 40;

const NEVER: [&str; 13] = ["file", "javascript", "vbscript", "data", "about", "blob", "filesystem", "view-source", "jar", "resource", "chrome",
    "admin", "trash"];

const MAIL_FIELDS: [&str; 5] = ["to", "cc", "bcc", "subject", "body"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Web,
    Mail,
    App,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub text: String,
    pub scheme: String,
    pub kind: Kind,
}

fn scheme_of(text: &str) -> Option<String> {
    let (scheme, _) = text.split_once(':')?;
    let named = scheme.starts_with(|c: char| c.is_ascii_alphabetic()) && scheme.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
    named.then(|| scheme.to_ascii_lowercase())
}

pub fn is_local(word: &str) -> bool {
    scheme_of(word).is_none_or(|s| s == "file")
}

pub fn may_go(scheme: &str) -> bool {
    scheme.len() <= SCHEME_MOST && scheme_of(&format!("{scheme}:")).is_some_and(|s| s == scheme) && !NEVER.contains(&scheme)
}

pub fn read(text: &str) -> Option<Link> {
    if text.len() > MOST || text.chars().any(char::is_control) {
        return None;
    }
    let scheme = scheme_of(text).filter(|s| may_go(s))?;
    let rest = &text[scheme.len() + 1..];
    let plain = |rest: &str| format!("{scheme}:{}", rest.replace(' ', "%20"));
    let (kind, text) = match scheme.as_str() {
        "http" | "https" => (Kind::Web, rest.strip_prefix("//").filter(|r| !r.is_empty() && !r.starts_with(['/', '\\', '?', '#'])).map(|_| plain(rest))?),
        "mailto" => (Kind::Mail, mail(rest)),
        _ => (Kind::App, (!rest.is_empty()).then(|| plain(rest))?),
    };
    Some(Link { text, scheme, kind })
}

fn decoded(text: &str) -> String {
    let (bytes, mut out, mut i) = (text.as_bytes(), Vec::with_capacity(text.len()), 0);
    let hex = |i: usize| bytes.get(i).and_then(|b| (*b as char).to_digit(16));
    while i < bytes.len() {
        match (bytes[i], hex(i + 1), hex(i + 2)) {
            (b'%', Some(a), Some(b)) => {
                out.push((a * 16 + b) as u8);
                i += 3;
            }
            (b, ..) => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn encoded(text: &str, kept: &[u8]) -> String {
    text.bytes().fold(String::new(), |mut out, b| {
        match b.is_ascii_alphanumeric() || b"-._~".contains(&b) || kept.contains(&b) {
            true => out.push(b as char),
            false => out.push_str(&format!("%{b:02X}")),
        }
        out
    })
}

fn mail(rest: &str) -> String {
    let rest = rest.split('#').next().unwrap_or_default();
    let (to, query) = rest.split_once('?').unwrap_or((rest, ""));
    let mut said: [Vec<String>; MAIL_FIELDS.len()] = Default::default();
    said[0].push(decoded(to));
    for (name, value) in query.split('&').filter_map(|f| f.split_once('=')) {
        if let Some(n) = MAIL_FIELDS.iter().position(|f| decoded(name).eq_ignore_ascii_case(f)) {
            said[n].push(decoded(value));
        }
    }
    let line = |s: &String| s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>();
    let people = |all: &[String]| all.iter().map(|s| line(s).trim().to_string()).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(",");
    let [to, cc, bcc, subject, body] = &said;
    let text = body.first().map(|b| b.chars().filter(|c| !c.is_control() || matches!(c, '\r' | '\n' | '\t')).collect::<String>()).unwrap_or_default();
    let fields = [("cc", encoded(&people(cc), b"@,")), ("bcc", encoded(&people(bcc), b"@,")),
                  ("subject", encoded(&subject.first().map(line).unwrap_or_default(), b"")), ("body", encoded(&text, b""))];
    let fields: Vec<String> = fields.iter().filter(|(_, v)| !v.is_empty()).map(|(n, v)| format!("{n}={v}")).collect();
    let mark = if fields.is_empty() { "" } else { "?" };
    format!("mailto:{}{mark}{}", encoded(&people(to), b"@,"), fields.join("&"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(link: &str) -> Option<String> {
        read(link).map(|l| l.text)
    }

    #[test]
    fn only_a_link_that_is_harmless_to_open_goes_out() {
        for (link, kind) in [("https://example.com/a?b=c#d", Kind::Web), ("HTTP://Example.com", Kind::Web), ("http://localhost:3000/back?code=1", Kind::Web),
                             ("zoommtg://join?confno=1", Kind::App), ("tel:07700900123", Kind::App), ("t3code://auth?code=1", Kind::App)] {
            assert_eq!(read(link).map(|l| l.kind), Some(kind), "{link}");
        }
        let long = format!("https://example.com/{}", "a".repeat(MOST));
        for refused in ["file:///etc/passwd", "FILE:/etc/passwd", "javascript:alert(1)", "JavaScript:alert(1)", "data:text/html,x", "vbscript:x", "view-source:https://example.com",
                        "blob:https://example.com/1", "about:config", "chrome://settings", "/etc/passwd", "a.desktop", "./a.desktop", "-new-window", "--help", "-a:b", "", ":", "https:", "https://",
                        "https:example.com", "https:/example.com", "https:///example.com", "https:\\\\example.com", "https://\\example.com", "https://example.com/\n--x", "https://example.com/\u{0}",
                        "https://example.com/\u{85}", " https://example.com", "ht tp://example.com", "slack:", &long] {
            assert_eq!(read(refused), None, "{refused:?}");
        }
        assert_eq!(text("https://example.com/a b").as_deref(), Some("https://example.com/a%20b"), "one word");
        assert_eq!(text("HTTPS://example.com/").as_deref(), Some("https://example.com/"));
    }

    #[test]
    fn a_path_a_file_and_an_option_are_no_link() {
        for local in ["/a:b", "a", "file:///a", "FILE:/a", "--x=y:z", "1a:b", "", "./x:y"] {
            assert!(is_local(local), "{local:?}");
        }
        for link in ["https://example.com", "mailto:a@example.com", "javascript:x"] {
            assert!(!is_local(link), "{link:?}");
        }
    }

    #[test]
    fn a_mail_link_keeps_five_fields_and_no_file_goes_with_it() {
        for (said, left) in [
            ("mailto:john@example.com", "mailto:john@example.com"),
            ("mailto:john@example.com?subject=Hi%20there&body=a%0D%0Ab&cc=x@example.com&bcc=y@example.com",
             "mailto:john@example.com?cc=x@example.com&bcc=y@example.com&subject=Hi%20there&body=a%0D%0Ab"),
            ("mailto:?to=a@example.com&TO=b@example.com", "mailto:a@example.com,b@example.com"),
            ("mailto:a@example.com?attach=/etc/passwd", "mailto:a@example.com"),
            ("mailto:a@example.com?Attachment=/x&ATTACH=/y&%61ttach=/z&attach%6dent=/w&subject=s", "mailto:a@example.com?subject=s"),
            ("mailto:a@example.com?subject=s%26attach=/etc/passwd", "mailto:a@example.com?subject=s%26attach%3D%2Fetc%2Fpasswd"),
            ("mailto:a@example.com?subject=s%2526attach%3D/x", "mailto:a@example.com?subject=s%2526attach%3D%2Fx"),
            ("mailto:a@example.com%3Fattach=/etc/passwd", "mailto:a@example.com%3Fattach%3D%2Fetc%2Fpasswd"),
            ("mailto:a@example.com?subject=one&subject=two&body=1&body=2", "mailto:a@example.com?subject=one&body=1"),
            ("mailto:a@example.com?subject=s%0D%0ABcc:%20z@example.com", "mailto:a@example.com?subject=s%20%20Bcc%3A%20z%40example.com"),
            ("mailto:a@example.com?subject=s#&attach=/x", "mailto:a@example.com?subject=s"),
        ] {
            assert_eq!(text(said).as_deref(), Some(left), "{said}");
            assert_eq!(text(left).as_deref(), Some(left), "read again it is the same: {left}");
        }
    }
}
