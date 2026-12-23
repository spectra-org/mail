//! CREATE, RENAME and DELETE. With `gluon` the fake plays Bridge: only
//! `Folders/…` (the parent must exist) and `Labels/x` (flat) are yours,
//! and a deleted folder takes its subfolders along (Proton's DeleteLabel).

use super::Session;

/// Bridge's: a folder path below `Folders/` whose parent exists, or a
/// label right below `Labels/`.
fn bridge_ok(
    boxes: &std::collections::BTreeMap<String, crate::store::FakeBox>,
    name: &str,
) -> bool {
    if let Some(l) = name.strip_prefix("Labels/") {
        return !l.is_empty() && !l.contains('/');
    }
    let Some(f) = name.strip_prefix("Folders/") else {
        return false;
    };
    match f.rsplit_once('/') {
        None => !f.is_empty(),
        Some((parent, leaf)) => {
            !leaf.is_empty() && boxes.contains_key(&format!("Folders/{parent}"))
        }
    }
}

impl Session {
    pub(super) fn manage(&mut self, tag: &str, verb: &str, args: &[String]) -> Vec<u8> {
        let ok = |s: &str| format!("{tag} OK {s}\r\n").into_bytes();
        let no = |s: &str| format!("{tag} NO {s}\r\n").into_bytes();
        let name = args.first().cloned().unwrap_or_default();
        let bridge = self.fake.gluon;
        let mut st = self.fake.store.lock().unwrap();
        let out = match verb {
            "CREATE" => {
                if st.boxes.contains_key(&name) {
                    return no("[ALREADYEXISTS] mailbox exists");
                }
                if bridge && !bridge_ok(&st.boxes, &name) {
                    return no("operation not allowed");
                }
                st.add_box(&name, "");
                ok("created")
            }
            "RENAME" => {
                let to = args.get(1).cloned().unwrap_or_default();
                if !st.boxes.contains_key(&name) || st.boxes.contains_key(&to) {
                    return no("no such mailbox, or the new name exists");
                }
                let same_kind = name.split('/').next() == to.split('/').next();
                if bridge && (!bridge_ok(&st.boxes, &to) || !same_kind) {
                    return no("operation not allowed");
                }
                st.rename_box(&name, &to);
                ok("renamed")
            }
            "DELETE" => {
                if !st.boxes.contains_key(&name) || name.eq_ignore_ascii_case("INBOX") {
                    return no("no such mailbox");
                }
                if bridge && !(name.starts_with("Folders/") || name.starts_with("Labels/")) {
                    return no("operation not allowed");
                }
                st.delete_box(&name, bridge);
                ok("deleted")
            }
            _ => no("unknown"),
        };
        drop(st);
        self.fake.changed.notify_waiters();
        out
    }
}
