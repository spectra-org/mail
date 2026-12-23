//! Who an address is, as Contacts last answered (M19): a contact or "not
//! one", for the run. Bounded (the oldest dropped first); cleared when
//! Contacts says `changed`, when Mail added someone, and when another
//! Contacts process answers.

use std::collections::{HashMap, VecDeque};

use spectra_mail_core::people::ContactRef;

use crate::ports::directory::Looked;

/// Addresses kept at most.
pub const MAX: usize = 10_000;

#[derive(Default)]
pub struct Cache {
    known: HashMap<String, Option<ContactRef>>,
    order: VecDeque<String>,
    pid: Option<u32>,
    max: usize,
}

impl Cache {
    pub fn new(max: usize) -> Self {
        Self {
            max,
            ..Default::default()
        }
    }

    /// `Some(None)`: not a contact; `None`: not asked yet.
    pub fn get(&self, address: &str) -> Option<Option<&ContactRef>> {
        self.known.get(&address.to_lowercase()).map(Option::as_ref)
    }

    /// The addresses of `all` not asked yet, once each, lower case.
    pub fn missing<'a>(&self, all: impl IntoIterator<Item = &'a str>) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for a in all {
            let a = a.trim().to_lowercase();
            if !a.is_empty() && !self.known.contains_key(&a) && !out.contains(&a) {
                out.push(a);
            }
        }
        out
    }

    /// An answer to `asked`; the ones it does not name are "not a contact".
    /// True when it came from another Contacts than the last (all else dropped).
    pub fn put(&mut self, asked: &[String], looked: Looked) -> bool {
        let other = self.saw(looked.pid);
        for a in asked {
            let a = a.to_lowercase();
            let k = looked
                .known
                .iter()
                .find(|k| k.address == a)
                .map(|k| ContactRef {
                    id: k.id.clone(),
                    name: k.name.clone(),
                    photo: k.photo.clone(),
                });
            if self.known.insert(a.clone(), k).is_none() {
                self.order.push_back(a);
            }
        }
        while self.order.len() > self.max {
            if let Some(old) = self.order.pop_front() {
                self.known.remove(&old);
            }
        }
        other
    }

    /// Contacts' process; another than the last: everything dropped (true).
    pub fn saw(&mut self, pid: u32) -> bool {
        let other = self.pid.is_some_and(|p| p != pid);
        self.pid = Some(pid);
        if other {
            self.clear();
        }
        other
    }

    pub fn clear(&mut self) {
        self.known.clear();
        self.order.clear();
    }

    pub fn len(&self) -> usize {
        self.known.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::directory::Known;

    fn looked(pid: u32, known: &[&str]) -> Looked {
        Looked {
            pid,
            known: known
                .iter()
                .map(|a| Known {
                    address: a.to_string(),
                    id: format!("id-{a}"),
                    name: format!("Name {a}"),
                    photo: String::new(),
                })
                .collect(),
        }
    }

    #[test]
    fn keeps_contacts_and_strangers_until_cleared() {
        let mut c = Cache::new(MAX);
        let asked = c.missing(["Ana@x.org", "bo@x.org", "ana@x.org", ""]);
        assert_eq!(asked, ["ana@x.org", "bo@x.org"]);
        assert!(!c.put(&asked, looked(7, &["ana@x.org"])));
        assert_eq!(c.get("ANA@x.org").unwrap().unwrap().name, "Name ana@x.org");
        assert_eq!(c.get("bo@x.org"), Some(None), "not a contact, kept");
        assert_eq!(c.get("cy@x.org"), None);
        assert_eq!(c.missing(["ana@x.org", "cy@x.org"]), ["cy@x.org"]);
        assert!(!c.saw(7));
        assert!(c.saw(8), "another Contacts: dropped");
        assert_eq!(c.len(), 0);
    }

    #[test]
    fn the_oldest_go_first() {
        let mut c = Cache::new(2);
        let a = vec!["a@x".to_string(), "b@x".into(), "c@x".into()];
        c.put(&a, looked(1, &[]));
        assert_eq!(c.len(), 2);
        assert_eq!(c.get("a@x"), None);
        assert_eq!(c.get("c@x"), Some(None));
    }
}
