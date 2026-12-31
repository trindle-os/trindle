//! The one way a Settings page runs a step of trindle-admin behind the password.

use zeroize::Zeroizing;

use super::{asked, Kit, Page};
use crate::common::run::{admin_helper, capture, captured_secret, on_thread};

fn argv(args: &[&str]) -> Vec<String> {
    [crate::common::system_programs::PKEXEC.to_string(), admin_helper()].into_iter().chain(args.iter().map(|a| a.to_string())).collect()
}

pub fn admin_run(args: &[&str], done: impl FnOnce(Result<(), String>) + 'static) {
    #[cfg(test)]
    if let Some(kept) = crate::plugins::press_asks::stand::root(args) {
        return done(kept);
    }
    let argv = argv(args);
    let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
    capture(&argv, None, move |ok, _, err| done(asked(ok, &err)));
}

pub fn admin_run_secret(args: &[&str], secret: Zeroizing<String>, done: impl FnOnce(Result<(), String>) + 'static) {
    let argv = argv(args);
    on_thread(move || {
        let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
        let (ok, _, err) = captured_secret(&argv, secret);
        (ok, err)
    }, move |(ok, err)| done(asked(ok, &err)));
}

pub fn admin_step<P: Page + 'static>(kit: &mut Kit, key: &str, args: &[&str], waiting: &str, success: &'static str,
                                     then: impl FnOnce(&mut P, &mut Kit, bool) + 'static) {
    admin_run(args, step::<P>(kit, key, waiting, success, then));
}

pub fn admin_step_secret<P: Page + 'static>(kit: &mut Kit, key: &str, args: &[&str], secret: Zeroizing<String>, waiting: &str,
                                            success: &'static str, then: impl FnOnce(&mut P, &mut Kit, bool) + 'static) {
    admin_run_secret(args, secret, step::<P>(kit, key, waiting, success, then));
}

pub fn admin_step_output<P: Page + 'static>(kit: &mut Kit, key: &str, args: &[&str], waiting: &str,
                                            then: impl FnOnce(&mut P, &mut Kit, Option<Zeroizing<String>>) + 'static) {
    let argv = argv(args);
    let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
    kit.say(key, waiting, true, true);
    let key = key.to_string();
    let back = kit.then::<P, Result<Zeroizing<String>, String>>(move |me, k, done| {
        k.done(&key, done.as_ref().err().map(String::as_str), "");
        then(me, k, done.ok());
    });
    capture(&argv, None, move |ok, out, err| {
        let out = Zeroizing::new(out);
        back(asked(ok, &err).map(|()| out));
    });
}

fn step<P: Page + 'static>(kit: &mut Kit, key: &str, waiting: &str, success: &'static str,
                           then: impl FnOnce(&mut P, &mut Kit, bool) + 'static) -> impl FnOnce(Result<(), String>) + 'static {
    kit.say(key, waiting, true, true);
    let key = key.to_string();
    kit.then::<P, Result<(), String>>(move |me, k, done| {
        k.done(&key, done.as_ref().err().map(String::as_str), success);
        then(me, k, done.is_ok());
    })
}

pub fn guarded<P: Page + 'static>(kit: &Kit, g: crate::common::password_ask::Guard, thing: &str, key: &str,
                                  then: impl FnOnce(&mut P, &mut Kit) + 'static) {
    let key = key.to_string();
    use crate::common::password_ask::Given;
    crate::common::password_ask::ask_then(g, thing, kit.then::<P, Result<Given, String>>(move |me, k, asked| match asked {
        Ok(_) => then(me, k),
        Err(why) => k.say(&key, &why, false, false),
    }));
}
