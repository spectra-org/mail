//! Managing folders and labels (M24 LM1): what an account allows and
//! where a new or renamed box goes. The provider gives the rules; the
//! adapter joins a plan's parts with the server's delimiter.

use super::{LabelKind, Mailbox, Role};

/// What an account lets you make (from its provider).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BoxRules {
    /// Where your folders live: `Some("")` at the top, `Some("Folders")`
    /// below that box; None: no folders of your own.
    pub folders: Option<&'static str>,
    /// Where labels live, flat; None: no labels.
    pub labels: Option<&'static str>,
    /// Folders may hold folders.
    pub nest: bool,
}

/// Where a box goes: the path's parts, the path as joined here, the name shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub parts: Vec<String>,
    pub path: String,
    pub name: String,
}

/// The account's delimiter as its paths show it (`INBOX.Sent`: `.`).
pub fn separator(boxes: &[Mailbox]) -> char {
    if boxes.iter().any(|b| b.path.contains('/')) {
        '/'
    } else if boxes.iter().any(|b| b.path.contains('.')) {
        '.'
    } else {
        '/'
    }
}

/// The box and every box below it.
pub fn subtree<'a>(boxes: &'a [Mailbox], path: &str, sep: char) -> Vec<&'a Mailbox> {
    let below = format!("{path}{sep}");
    boxes
        .iter()
        .filter(|b| b.path == path || b.path.starts_with(&below))
        .collect()
}

/// The boxes without those a held delete takes (`deleted`: their paths),
/// so a sync in its undo window doesn't bring them back.
pub fn without(boxes: &mut Vec<Mailbox>, deleted: &[String]) {
    let sep = separator(boxes);
    boxes.retain(|b| {
        !deleted
            .iter()
            .any(|d| b.path == *d || b.path.starts_with(&format!("{d}{sep}")))
    });
}

fn check_name(name: &str, sep: char) -> Result<String, String> {
    let n = name.trim();
    if n.is_empty() {
        return Err("a name, please".into());
    }
    if n.contains(sep) || n.contains('/') {
        return Err(format!("a name can't hold {sep}"));
    }
    Ok(n.to_string())
}

fn root_parts(root: &str, sep: char) -> Vec<String> {
    root.split(sep)
        .filter(|p| !p.is_empty())
        .map(String::from)
        .collect()
}

fn plan(root: &str, parts: Vec<String>, sep: char, boxes: &[Mailbox]) -> Result<Plan, String> {
    let path = parts.join(&sep.to_string());
    if boxes.iter().any(|b| b.path == path) {
        return Err(format!("{} exists", parts.last().map_or("", |s| s)));
    }
    let name = match root {
        "" => parts.last().cloned().unwrap_or_default(),
        r => path[r.len() + 1..].to_string(),
    };
    Ok(Plan { parts, path, name })
}

/// Yours to change: not a system box, not a category.
pub fn editable(b: &Mailbox) -> Result<(), String> {
    if b.role != Role::Custom || !matches!(b.kind, LabelKind::Folder | LabelKind::Tag) {
        return Err(format!("{} can't be changed", b.name));
    }
    Ok(())
}

fn folder_parent(rules: &BoxRules, p: &Mailbox) -> Result<(), String> {
    if !rules.nest {
        return Err("folders don't nest here".into());
    }
    if p.kind != LabelKind::Folder || p.role != Role::Custom {
        return Err(format!("{} can't hold folders", p.name));
    }
    Ok(())
}

/// A new folder (inside `parent`, else at the top) or label.
pub fn plan_create(
    rules: &BoxRules,
    boxes: &[Mailbox],
    kind: LabelKind,
    parent: Option<&Mailbox>,
    name: &str,
) -> Result<Plan, String> {
    let sep = separator(boxes);
    let name = check_name(name, sep)?;
    let (root, mut parts) = match kind {
        LabelKind::Folder => {
            let root = rules
                .folders
                .ok_or("this account has no folders of its own")?;
            match parent {
                Some(p) => {
                    folder_parent(rules, p)?;
                    (root, p.path.split(sep).map(String::from).collect())
                }
                None => (root, root_parts(root, sep)),
            }
        }
        LabelKind::Tag => {
            let root = rules.labels.ok_or("this account has no labels")?;
            if parent.is_some() {
                return Err("labels don't nest".into());
            }
            (root, root_parts(root, sep))
        }
        LabelKind::Category => return Err("categories are Proton's".into()),
    };
    parts.push(name);
    plan(root, parts, sep, boxes)
}

/// `b` renamed, and moved when `parent` is given (`Some(None)`: to the top).
pub fn plan_rename(
    rules: &BoxRules,
    boxes: &[Mailbox],
    b: &Mailbox,
    name: &str,
    parent: Option<Option<&Mailbox>>,
) -> Result<Plan, String> {
    editable(b)?;
    let sep = separator(boxes);
    let name = check_name(name, sep)?;
    let root = match b.kind {
        LabelKind::Tag => rules.labels.ok_or("this account has no labels")?,
        _ => rules
            .folders
            .ok_or("this account has no folders of its own")?,
    };
    let mut parts: Vec<String> = match parent {
        None => {
            let mut p: Vec<String> = b.path.split(sep).map(String::from).collect();
            p.pop();
            p
        }
        Some(_) if b.kind == LabelKind::Tag => return Err("labels don't nest".into()),
        Some(None) => root_parts(root, sep),
        Some(Some(p)) => {
            folder_parent(rules, p)?;
            if p.path == b.path || p.path.starts_with(&format!("{}{sep}", b.path)) {
                return Err(format!("{} can't go inside itself", b.name));
            }
            p.path.split(sep).map(String::from).collect()
        }
    };
    parts.push(name);
    if parts.join(&sep.to_string()) == b.path {
        return Err("nothing to change".into());
    }
    plan(root, parts, sep, boxes)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROTON: BoxRules = BoxRules {
        folders: Some("Folders"),
        labels: Some("Labels"),
        nest: true,
    };
    const IMAP: BoxRules = BoxRules {
        folders: Some(""),
        labels: None,
        nest: true,
    };

    fn b(path: &str, kind: LabelKind, role: Role) -> Mailbox {
        Mailbox {
            account: "a".into(),
            path: path.into(),
            name: path.rsplit('/').next().unwrap().into(),
            role,
            kind,
            selectable: true,
        }
    }

    fn proton() -> Vec<Mailbox> {
        vec![
            b("INBOX", LabelKind::Folder, Role::Inbox),
            b("Folders/Trips", LabelKind::Folder, Role::Custom),
            b("Folders/Trips/2026", LabelKind::Folder, Role::Custom),
            b("Labels/Family", LabelKind::Tag, Role::Custom),
        ]
    }

    #[test]
    fn proton_folders_nest_labels_are_flat() {
        let bx = proton();
        let p = plan_create(&PROTON, &bx, LabelKind::Folder, None, " Work ").unwrap();
        assert_eq!(
            (p.parts.clone(), p.path.as_str(), p.name.as_str()),
            (
                vec!["Folders".into(), "Work".into()],
                "Folders/Work",
                "Work"
            )
        );
        let p = plan_create(&PROTON, &bx, LabelKind::Folder, Some(&bx[1]), "2027").unwrap();
        assert_eq!(
            (p.path.as_str(), p.name.as_str()),
            ("Folders/Trips/2027", "Trips/2027")
        );
        let p = plan_create(&PROTON, &bx, LabelKind::Tag, None, "Receipts").unwrap();
        assert_eq!(p.path, "Labels/Receipts");
        assert!(plan_create(&PROTON, &bx, LabelKind::Tag, Some(&bx[3]), "x").is_err());
        assert!(plan_create(&PROTON, &bx, LabelKind::Tag, None, "Family").is_err());
        assert!(plan_create(&PROTON, &bx, LabelKind::Folder, Some(&bx[0]), "x").is_err());
        assert!(plan_create(&PROTON, &bx, LabelKind::Folder, None, "a/b").is_err());
        assert!(plan_create(&PROTON, &bx, LabelKind::Folder, None, "  ").is_err());
    }

    #[test]
    fn imap_has_folders_only_with_its_delimiter() {
        let bx = vec![
            b("INBOX", LabelKind::Folder, Role::Inbox),
            b("INBOX.Sent", LabelKind::Folder, Role::Sent),
            b("Projects", LabelKind::Folder, Role::Custom),
        ];
        let p = plan_create(&IMAP, &bx, LabelKind::Folder, None, "Old").unwrap();
        assert_eq!((p.path.as_str(), p.name.as_str()), ("Old", "Old"));
        let p = plan_create(&IMAP, &bx, LabelKind::Folder, Some(&bx[2]), "2026").unwrap();
        assert_eq!(
            (p.path.as_str(), p.name.as_str()),
            ("Projects.2026", "2026")
        );
        assert!(plan_create(&IMAP, &bx, LabelKind::Tag, None, "x").is_err());
    }

    #[test]
    fn renames_and_moves_stay_in_their_root() {
        let bx = proton();
        let p = plan_rename(&PROTON, &bx, &bx[1], "Travel", None).unwrap();
        assert_eq!(p.path, "Folders/Travel");
        let p = plan_rename(&PROTON, &bx, &bx[2], "2026", Some(None)).unwrap();
        assert_eq!(p.path, "Folders/2026");
        assert!(plan_rename(&PROTON, &bx, &bx[1], "Trips", Some(Some(&bx[2]))).is_err());
        assert!(plan_rename(&PROTON, &bx, &bx[0], "Post", None).is_err());
        assert!(plan_rename(&PROTON, &bx, &bx[3], "Kin", Some(None)).is_err());
        assert_eq!(
            plan_rename(&PROTON, &bx, &bx[3], "Kin", None).unwrap().path,
            "Labels/Kin"
        );
        assert!(plan_rename(&PROTON, &bx, &bx[1], "Trips", None).is_err());
        let sub: Vec<&str> = subtree(&bx, "Folders/Trips", '/')
            .iter()
            .map(|b| b.path.as_str())
            .collect();
        assert_eq!(sub, ["Folders/Trips", "Folders/Trips/2026"]);
    }
}
