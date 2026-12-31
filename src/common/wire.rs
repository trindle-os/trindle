//! The program's side of Trindle's own Wayland protocols (the XML is in src/compose/protocols).

macro_rules! client_of {
    ($module:ident, $xml:literal) => {
        #[allow(dead_code, non_camel_case_types, unused_unsafe, unused_variables, non_upper_case_globals,
                non_snake_case, unused_imports, missing_docs, clippy::all)]
        pub mod $module {
            use wayland_client;
            use wayland_client::protocol::*;

            pub mod __interfaces {
                use wayland_client::backend as wayland_backend;
                use wayland_client::protocol::__interfaces::*;
                wayland_scanner::generate_interfaces!($xml);
            }
            use self::__interfaces::*;

            wayland_scanner::generate_client_code!($xml);
        }
    };
}

client_of!(windows, "src/compose/protocols/windows.xml");
client_of!(workspaces, "src/compose/protocols/workspaces.xml");
client_of!(layouts, "src/compose/protocols/layouts.xml");
client_of!(night, "src/compose/protocols/night.xml");
client_of!(screens, "src/compose/protocols/screens.xml");
client_of!(typing, "src/compose/protocols/typing.xml");

#[cfg(test)]
mod tests {
    #[test]
    fn a_later_message_never_renumbers_an_older_one() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src/compose/protocols");
        for file in std::fs::read_dir(dir).unwrap().flatten().filter(|f| f.path().extension().is_some_and(|e| e == "xml")) {
            let text = std::fs::read_to_string(file.path()).unwrap();
            for interface in text.split("<interface ").skip(1) {
                for kind in ["<request ", "<event "] {
                    let mut newest = 1;
                    for message in interface.split(kind).skip(1) {
                        let head = message.split('>').next().unwrap_or("");
                        let since = head.split("since=\"").nth(1).and_then(|s| s.split('"').next())
                            .map_or(1, |s| s.parse::<u32>().unwrap());
                        assert!(since >= newest, "{}: a {kind}added since {newest} comes before one since {since}", file.path().display());
                        newest = since;
                    }
                }
            }
        }
    }

    #[test]
    fn a_changed_protocol_rebuilds_both_sides() {
        let script = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/build.rs"));
        assert!(script.contains("cargo:rerun-if-changed=src/compose/protocols\""), "build.rs must watch src/compose/protocols");
    }
}
