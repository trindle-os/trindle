//! The checks made through PAM.

use std::ffi::{c_char, c_int, c_void, CStr, CString};

use zeroize::Zeroize;

use crate::common::pocketkey;

const PAM_CONV_ERR: c_int = 19;
const PAM_BUF_ERR: c_int = 5;
const MOST_MESSAGES: c_int = 32;

#[repr(C)]
struct PamMessage {
    style: c_int,
    msg: *const c_char,
}
#[repr(C)]
struct PamResponse {
    resp: *mut c_char,
    retcode: c_int,
}
#[repr(C)]
struct PamConv {
    conv: extern "C" fn(c_int, *mut *const PamMessage, *mut *mut PamResponse, *mut c_void) -> c_int,
    appdata: *mut c_void,
}

#[link(name = "libpam.so.0", kind = "dylib", modifiers = "+verbatim")]
extern "C" {
    fn pam_start_confdir(service: *const c_char, user: *const c_char, conv: *const PamConv, confdir: *const c_char,
                         handle: *mut *mut c_void) -> c_int;
    fn pam_authenticate(handle: *mut c_void, flags: c_int) -> c_int;
    fn pam_acct_mgmt(handle: *mut c_void, flags: c_int) -> c_int;
    fn pam_end(handle: *mut c_void, status: c_int) -> c_int;
}

extern "C" fn converse(n: c_int, msgs: *mut *const PamMessage, out: *mut *mut PamResponse, data: *mut c_void) -> c_int {
    if n <= 0 || n > MOST_MESSAGES {
        return PAM_CONV_ERR;
    }
    // SAFETY: PAM promises `msgs` points to `n` message pointers and that
    // `data` is the appdata given to pam_start, which is the password's
    // CString, alive for the whole pam_authenticate call below. `n` is bounded
    // above, so the calloc cannot overflow, and PAM frees the replies.
    unsafe {
        let replies = libc::calloc(n as usize, std::mem::size_of::<PamResponse>()) as *mut PamResponse;
        if replies.is_null() {
            return PAM_BUF_ERR;
        }
        let password = data as *const c_char;
        for i in 0..n as usize {
            let m = *msgs.add(i);
            if m.is_null() || !matches!((*m).style, 1 | 2) {
                continue;
            }
            if is_question(m) {
                (*replies.add(i)).resp = libc::strdup(c"no".as_ptr());
            } else if (*m).style == 1 {
                (*replies.add(i)).resp = libc::strdup(password);
            }
        }
        *out = replies;
    }
    0
}

pub(crate) fn password_ok(user: &str, password: &str) -> bool {
    typed_ok(CHECK_SERVICE, user, password)
}

pub(crate) fn unlock_ok(user: &str, password: &str) -> bool {
    typed_ok(PASSWORD_SERVICE, user, password)
}

fn typed_ok(service: &CStr, user: &str, password: &str) -> bool {
    let Ok(pw) = CString::new(password) else { return false };
    let ok = authenticate(service, user, &PamConv { conv: converse, appdata: pw.as_ptr() as *mut c_void }, None);
    pw.into_bytes_with_nul().zeroize();
    ok
}

unsafe fn is_question(m: *const PamMessage) -> bool {
    // SAFETY: as the caller promised: `m` is valid and its text null or NUL-terminated.
    unsafe { !(*m).msg.is_null() && CStr::from_ptr((*m).msg) == pocketkey::QUESTION }
}

extern "C" fn converse_phone(n: c_int, msgs: *mut *const PamMessage, out: *mut *mut PamResponse, _: *mut c_void) -> c_int {
    if n <= 0 || n > MOST_MESSAGES {
        return PAM_CONV_ERR;
    }
    // SAFETY: PAM promises `msgs` points to `n` message pointers, each either
    // null or a message whose text is null or NUL-terminated. `n` is bounded
    // above, so the calloc cannot overflow, and PAM frees the replies.
    unsafe {
        for i in 0..n as usize {
            let m = *msgs.add(i);
            if m.is_null() || ((*m).style == 1 && !is_question(m)) {
                return PAM_CONV_ERR;
            }
        }
        let replies = libc::calloc(n as usize, std::mem::size_of::<PamResponse>()) as *mut PamResponse;
        if replies.is_null() {
            return PAM_BUF_ERR;
        }
        for i in 0..n as usize {
            let m = *msgs.add(i);
            if (*m).style == 2 && is_question(m) || (*m).style == 1 {
                (*replies.add(i)).resp = libc::strdup(c"yes".as_ptr());
            }
        }
        *out = replies;
    }
    0
}

pub(crate) fn phone_ok(user: &str) -> bool {
    authenticate(PASSWORD_SERVICE, user, &PamConv { conv: converse_phone, appdata: std::ptr::null_mut() }, None)
}

const PASSWORD_SERVICE: &CStr = c"trindle-lock";
const CHECK_SERVICE: &CStr = c"trindle-password";
const FINGER_SERVICE: &CStr = c"trindle-lock-finger";

extern "C" fn converse_finger(n: c_int, msgs: *mut *const PamMessage, out: *mut *mut PamResponse, data: *mut c_void) -> c_int {
    if n <= 0 || n > MOST_MESSAGES {
        return PAM_CONV_ERR;
    }
    let fd = data as usize as c_int;
    // SAFETY: PAM promises `msgs` points to `n` message pointers, each either
    // null or a message whose text is null or NUL-terminated; `data` is the
    // writing end of the lock screen's finger pipe, open for the whole
    // process. `n` is bounded above, so the calloc cannot overflow, and PAM
    // frees the replies.
    unsafe {
        for i in 0..n as usize {
            let m = *msgs.add(i);
            if m.is_null() || matches!((*m).style, 1 | 2) {
                return PAM_CONV_ERR;
            }
        }
        for i in 0..n as usize {
            let m = *msgs.add(i);
            let text = if (*m).msg.is_null() { std::borrow::Cow::Borrowed("") } else { CStr::from_ptr((*m).msg).to_string_lossy() };
            if let Some(byte) = finger_said((*m).style, &text) {
                libc::write(fd, [byte].as_ptr() as *const c_void, 1);
            }
        }
        let replies = libc::calloc(n as usize, std::mem::size_of::<PamResponse>()) as *mut PamResponse;
        if replies.is_null() {
            return PAM_BUF_ERR;
        }
        *out = replies;
    }
    0
}

pub(super) fn finger_said(style: c_int, text: &str) -> Option<u8> {
    match style {
        4 => Some(super::finger::READY),
        3 if text.to_ascii_lowercase().contains("match") => Some(super::finger::MISSED),
        3 => Some(super::finger::NOT_READ),
        _ => None,
    }
}

pub(super) fn finger_ok(user: &str, fd: c_int) -> bool {
    authenticate(FINGER_SERVICE, user, &PamConv { conv: converse_finger, appdata: fd as usize as *mut c_void }, None)
}

fn authenticate(service: &CStr, user: &str, conv: &PamConv, confdir: Option<&CStr>) -> bool {
    let Ok(user) = CString::new(user) else {
        return false;
    };
    let mut handle: *mut c_void = std::ptr::null_mut();
    // SAFETY: the CStrs and `conv`, with whatever its appdata points at,
    // outlive this block, so the pointers PAM holds stay valid; a null
    // confdir is PAM's own. `handle` is only used after pam_start_confdir
    // returned success, and pam_end is reached on every path that reached it.
    unsafe {
        let dir = confdir.map_or(std::ptr::null(), CStr::as_ptr);
        if pam_start_confdir(service.as_ptr(), user.as_ptr(), conv, dir, &mut handle) != 0 {
            return false;
        }
        let mut status = pam_authenticate(handle, 0);
        if status == 0 {
            status = pam_acct_mgmt(handle, 0);
        }
        pam_end(handle, status);
        status == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::pocketkey;
    use std::path::Path;

    type Converse = extern "C" fn(c_int, *mut *const PamMessage, *mut *mut PamResponse, *mut c_void) -> c_int;

    fn ask(msgs: &[(c_int, Option<&CStr>)]) -> (c_int, Vec<Option<String>>) {
        ask_with(converse_phone, std::ptr::null_mut(), msgs)
    }

    fn ask_with(conv: Converse, data: *mut c_void, msgs: &[(c_int, Option<&CStr>)]) -> (c_int, Vec<Option<String>>) {
        let owned: Vec<PamMessage> =
            msgs.iter().map(|(style, m)| PamMessage { style: *style, msg: m.map_or(std::ptr::null(), |m| m.as_ptr()) }).collect();
        let ptrs: Vec<*const PamMessage> = owned.iter().map(|m| m as *const PamMessage).collect();
        let mut out: *mut PamResponse = std::ptr::null_mut();
        let rc = conv(ptrs.len() as c_int, ptrs.as_ptr() as *mut _, &mut out, data);
        let mut answers = Vec::new();
        if !out.is_null() {
            // SAFETY: on success converse_phone calloc'd one reply per message,
            // each null or strdup'd, and the test owns and frees them.
            unsafe {
                for i in 0..msgs.len() {
                    let r = (*out.add(i)).resp;
                    answers.push((!r.is_null()).then(|| CStr::from_ptr(r).to_string_lossy().into_owned()));
                    libc::free(r as *mut c_void);
                }
                libc::free(out as *mut c_void);
            }
        }
        (rc, answers)
    }

    #[test]
    fn the_phone_only_ever_says_yes_to_pocketkey() {
        assert_eq!(ask(&[(2, Some(pocketkey::QUESTION))]), (0, vec![Some("yes".into())]));
        assert_eq!(ask(&[(4, Some(c"Touch your phone")), (2, Some(pocketkey::QUESTION))]), (0, vec![None, Some("yes".into())]));
        assert_eq!(ask(&[(2, Some(c"Trindle Pocketkey: use your phone? (yes/no) "))]), (0, vec![None]));
        assert_eq!(ask(&[(2, Some(c"Username:"))]), (0, vec![None]));
        assert_eq!(ask(&[(2, None)]), (0, vec![None]));
        assert_eq!(ask(&[(1, Some(c"Password:"))]), (PAM_CONV_ERR, vec![]));
        assert_eq!(ask(&[(2, Some(pocketkey::QUESTION)), (1, Some(c"Password:"))]), (PAM_CONV_ERR, vec![]));
        assert_eq!(ask(&[]), (PAM_CONV_ERR, vec![]));
    }

    #[test]
    fn the_password_goes_only_to_a_password_prompt() {
        let pw = c"example-password";
        let data = pw.as_ptr() as *mut c_void;
        let password = Some("example-password".to_string());
        assert_eq!(ask_with(converse, data, &[(1, Some(c"Password:"))]), (0, vec![password.clone()]));
        assert_eq!(ask_with(converse, data, &[(1, Some(pocketkey::QUESTION))]), (0, vec![Some("no".into())]));
        assert_eq!(ask_with(converse, data, &[(2, Some(pocketkey::QUESTION)), (1, Some(c"Password:"))]),
                   (0, vec![Some("no".into()), password]));
        assert_eq!(ask_with(converse, data, &[(2, Some(c"Username:")), (4, Some(c"Hello"))]), (0, vec![None, None]));
    }

    #[test]
    fn without_the_pocketkey_module_the_lock_stack_is_the_password_alone() {
        let file = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/system/pam.d/trindle-lock")).unwrap();
        let lines: Vec<&str> = file.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
        let (module, rest): (Vec<&str>, Vec<&str>) = lines.into_iter().partition(|l| l.contains("pam_pocketkey.so"));
        assert!(module.iter().all(|l| l.starts_with("-auth ")), "{module:?}");
        assert_eq!(rest, ["auth include login", "account include login"]);
    }

    #[test]
    fn a_check_for_settings_or_the_keyring_leaves_pocketkey_alone() {
        assert_eq!(CHECK_SERVICE, c"trindle-password");
        assert_eq!(stack("trindle-password"), ["auth optional pam_faildelay.so delay=3000000", "auth required pam_unix.so", "account required pam_unix.so"]);
        let mut lines = stack("trindle-password");
        while let Some(at) = lines.iter().position(|l| l.contains("include")) {
            let name = lines.remove(at).split_whitespace().last().unwrap_or_default().to_string();
            lines.extend(std::fs::read_to_string(format!("/etc/pam.d/{name}")).unwrap_or_default().lines().map(str::trim)
                .filter(|l| !l.is_empty() && !l.starts_with('#')).map(String::from));
        }
        assert!(lines.iter().all(|l| !l.contains("pocketkey") && !l.contains("pam_exec") && !l.contains("nullok")), "{lines:?}");
        let files = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tools/system-files.sh")).unwrap();
        assert!(files.contains("\"$here/system/pam.d/trindle-password\" \"$dest/etc/pam.d/trindle-password\""));
        let code = crate::common::source::code(include_str!("pam.rs"));
        let body = |name: &str| code.split(&format!("fn {name}(")).nth(1).and_then(|b| b.split("\n}\n").next()).unwrap_or_default().to_string();
        assert!(body("password_ok").contains("CHECK_SERVICE") && body("unlock_ok").contains("PASSWORD_SERVICE"));
        assert!(include_str!("input.rs").contains("unlock_ok(&user, &password)"), "the lock screen's own unlock still tells Pocketkey");
    }

    #[test]
    fn su_sudo_and_polkit_s_box_count_no_wrong_passwords() {
        let root = env!("CARGO_MANIFEST_DIR");
        for gone in ["system/pam.d/polkit-1", "system/pam-configs/trindle-wrong-asked", "system/pam-configs/trindle-wrong-counted", "src/admin/wrong_tries.rs"] {
            assert!(!Path::new(&format!("{root}/{gone}")).exists(), "{gone} is still shipped");
        }
        for name in ["trindle-password", "trindle-lock", "trindle-lock-finger"] {
            assert!(stack(name).iter().all(|l| !l.contains("faillock") && !l.contains("wrong-")), "{name} keeps a count anyone can cause");
        }
        let files = std::fs::read_to_string(format!("{root}/tools/system-files.sh")).unwrap();
        assert!(!files.contains("pam.d/polkit-1") && !files.contains("trindle-wrong-"), "the count's files are still installed");
        let preinst = std::fs::read_to_string(format!("{root}/tools/deb/preinst")).unwrap();
        assert!(!preinst.contains("trindle-wrong-") && !preinst.contains("polkit-1"), "preinst still takes out a count no released build had");
        for dir in std::fs::read_dir(format!("{root}/share/lang")).unwrap().flatten() {
            let words = std::fs::read_to_string(dir.path().join("polkit.ftl")).unwrap_or_default();
            assert!(!words.contains("polkit-locked"), "{:?} still says a refusal for too many passwords", dir.path());
        }
        let admin = std::fs::read_to_string(format!("{root}/src/admin/mod.rs")).unwrap();
        assert!(!admin.contains("wrong_tries") && !admin.contains("wrong-try"), "trindle-admin still counts");
    }

    fn stack(name: &str) -> Vec<String> {
        let file = std::fs::read_to_string(format!("{}/system/pam.d/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap();
        file.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).map(String::from).collect()
    }

    #[test]
    fn the_finger_stack_is_fprintd_alone_and_the_password_stack_has_no_finger() {
        assert_eq!(stack("trindle-lock-finger"), ["auth required pam_fprintd.so max-tries=3 timeout=30", "account include login"]);
        assert!(stack("trindle-lock").iter().all(|l| !l.contains("fprintd")));
        let files = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tools/system-files.sh")).unwrap();
        assert!(files.contains("\"$here/system/pam.d/trindle-lock-finger\" \"$dest/etc/pam.d/trindle-lock-finger\""));
        assert_eq!(FINGER_SERVICE, c"trindle-lock-finger");
        assert_eq!(super::super::finger::STACK_FILE, "/etc/pam.d/trindle-lock-finger");
    }

    #[test]
    fn the_package_takes_the_finger_out_of_logins() {
        let post = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tools/deb/postinst")).unwrap();
        let own = post.find("pam-auth-update --package >/dev/null").unwrap();
        let off = post.find("pam-auth-update --package --disable fprintd").unwrap();
        assert!(own < off, "switched off after the profiles are brought up to date");
    }

    #[test]
    fn what_the_finger_stack_says_is_read_and_never_answered() {
        assert_eq!(finger_said(4, "Place your right index finger on the reader"), Some(super::super::finger::READY));
        assert_eq!(finger_said(3, "Failed to match fingerprint"), Some(super::super::finger::MISSED));
        assert_eq!(finger_said(3, "Swipe was too short, try again"), Some(super::super::finger::NOT_READ));
        assert_eq!(finger_said(1, "Password: "), None);
        assert_eq!(finger_said(2, "Username: "), None);
    }

    fn pipe() -> (c_int, c_int) {
        let mut p = [0 as c_int; 2];
        // SAFETY: fills the two-element array with the pipe's descriptors.
        assert_eq!(unsafe { libc::pipe2(p.as_mut_ptr(), libc::O_CLOEXEC) }, 0);
        (p[0], p[1])
    }

    fn drained(read: c_int, write: c_int) -> Vec<u8> {
        // SAFETY: the test's own descriptors, each shut once.
        unsafe { libc::close(write) };
        let mut out = Vec::new();
        let mut byte = [0u8];
        // SAFETY: one byte at a time into a local array.
        while unsafe { libc::read(read, byte.as_mut_ptr() as *mut c_void, 1) } == 1 {
            out.push(byte[0]);
        }
        // SAFETY: as above.
        unsafe { libc::close(read) };
        out
    }

    #[test]
    fn the_finger_refuses_every_prompt_and_sends_nothing() {
        let (r, w) = pipe();
        let data = w as usize as *mut c_void;
        assert_eq!(ask_with(converse_finger, data, &[(1, Some(c"Password:"))]), (PAM_CONV_ERR, vec![]));
        assert_eq!(ask_with(converse_finger, data, &[(4, Some(c"Place your finger")), (2, Some(c"Username:"))]), (PAM_CONV_ERR, vec![]));
        assert_eq!(ask_with(converse_finger, data, &[(1, Some(pocketkey::QUESTION))]), (PAM_CONV_ERR, vec![]));
        assert_eq!(ask_with(converse_finger, data, &[(4, Some(c"Place your finger")), (3, Some(c"Failed to match fingerprint"))]),
                   (0, vec![None, None]));
        assert_eq!(drained(r, w), [super::super::finger::READY, super::super::finger::MISSED], "a refused prompt tells the screen nothing");
    }

    fn finger_in(stacks: &[(&str, &str)]) -> (bool, Vec<u8>) {
        static MADE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("trindle-finger-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for (name, text) in stacks {
            std::fs::write(dir.join(name), text).unwrap();
        }
        let (r, w) = pipe();
        let conf = CString::new(dir.to_str().unwrap()).unwrap();
        let user = crate::session::lock::account_name();
        let conv = PamConv { conv: converse_finger, appdata: w as usize as *mut c_void };
        let ok = authenticate(FINGER_SERVICE, &user, &conv, Some(&conf));
        let _ = std::fs::remove_dir_all(&dir);
        (ok, drained(r, w))
    }

    #[test]
    fn through_real_pam_only_a_passing_finger_unlocks() {
        let login = ("login", "account required pam_permit.so\n");
        let ours = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/system/pam.d/trindle-lock-finger")).unwrap();
        let fprintd_here = std::path::Path::new("/usr/lib/x86_64-linux-gnu/security/pam_fprintd.so").exists()
            || std::path::Path::new("/lib/x86_64-linux-gnu/security/pam_fprintd.so").exists();
        if !fprintd_here {
            assert_eq!(finger_in(&[("trindle-lock-finger", &ours), login]), (false, vec![]), "no pam_fprintd, no unlock");
        }
        let passing = ours.replace("pam_fprintd.so max-tries=3 timeout=30", "pam_permit.so");
        assert!(finger_in(&[("trindle-lock-finger", &passing), login]).0, "the harness can pass");
        assert_eq!(finger_in(&[("trindle-lock-finger", "auth required pam_unix.so\naccount include login\n"), login]), (false, vec![]),
                   "a password prompt is refused");
        assert_eq!(finger_in(&[("other", "auth required pam_unix.so\naccount required pam_permit.so\n")]), (false, vec![]),
                   "a missing stack falls to other, which asks for a password and gets none");
        let said = "auth optional pam_echo.so Place your finger on the reader\nauth required pam_deny.so\naccount include login\n";
        assert_eq!(finger_in(&[("trindle-lock-finger", said), login]), (false, vec![super::super::finger::READY]));
    }
}
