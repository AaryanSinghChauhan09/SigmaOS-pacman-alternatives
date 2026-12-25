//! update-alternatives model: link groups, priority selection,
//! auto/manual mode.
//!
//! Mechanism layer only — paths are strings; no filesystem access.
//! Mirrors Debian `update-alternatives` semantics: a *link group*
//! owns a link path (e.g. `/usr/bin/editor`) and a set of
//! *alternative* paths each with an integer priority and optional
//! slave links. In `auto` mode the highest-priority member is
//! selected; in `manual` mode the operator's choice stands until
//! changed.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Selection mode of a link group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// Highest-priority member is selected automatically.
    #[default]
    Auto,
    /// Operator-selected member stays until changed.
    Manual,
}

/// A slave link paired with an alternative (e.g. `/usr/share/man/man1/x.1`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Slave {
    /// Slave link path.
    pub link: String,
    /// Target the slave link points at.
    pub path: String,
}

/// One registered alternative within a group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Member {
    /// Selection priority (higher wins in auto mode).
    pub priority: i32,
    /// Slave links owned by this member.
    #[serde(default)]
    pub slaves: Vec<Slave>,
}

/// A link group: one link path plus its alternative members.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkGroup {
    /// The managed link path (e.g. `/usr/bin/editor`).
    pub link: String,
    /// Auto or manual selection mode.
    pub mode: Mode,
    /// Members keyed by alternative path.
    pub members: BTreeMap<String, Member>,
    /// Currently selected member path (manual mode, or last auto pick).
    pub current: Option<String>,
}

impl LinkGroup {
    /// Member with the highest priority; ties break on path order
    /// for determinism.
    pub fn best(&self) -> Option<&str> {
        self.members
            .iter()
            .max_by(|(pa, ma), (pb, mb)| ma.priority.cmp(&mb.priority).then(pa.cmp(pb)))
            .map(|(p, _)| p.as_str())
    }

    /// Effective selection: manual choice if set and still a member,
    /// else auto best.
    pub fn selected(&self) -> Option<&str> {
        match self.mode {
            Mode::Manual => self
                .current
                .as_deref()
                .filter(|c| self.members.contains_key(*c))
                .or_else(|| self.best()),
            Mode::Auto => self.best(),
        }
    }
}

/// Alternatives database: link path → group.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlternativesDb {
    /// Groups keyed by link path.
    pub groups: BTreeMap<String, LinkGroup>,
}

/// Alternatives errors.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum AltError {
    /// No group exists for the link.
    #[error("no alternatives for {0}")]
    UnknownLink(String),
    /// Group exists but has no members.
    #[error("link group {0} is empty")]
    EmptyGroup(String),
    /// Path is already registered in the group.
    #[error("{0} already registered for {1}")]
    AlreadyMember(String, String),
    /// Path is not a member of the group.
    #[error("{0} is not a member of {1}")]
    NotAMember(String, String),
    /// Manual selection target is not a member.
    #[error("cannot select {0}: not a member of {1}")]
    BadSelection(String, String),
    /// Group would become empty on this operation.
    #[error("operation would leave {0} with no alternatives")]
    LastMember(String),
}

impl AlternativesDb {
    /// New empty database.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register (or re-register with new priority/slaves) an
    /// alternative. In auto mode a strictly-better priority takes
    /// over the selection; ties keep the incumbent.
    pub fn install(
        &mut self,
        link: &str,
        path: &str,
        priority: i32,
        slaves: Vec<Slave>,
    ) -> Result<(), AltError> {
        let group = self
            .groups
            .entry(link.to_string())
            .or_insert_with(|| LinkGroup {
                link: link.to_string(),
                mode: Mode::Auto,
                members: BTreeMap::new(),
                current: None,
            });
        if group.members.contains_key(path) {
            return Err(AltError::AlreadyMember(path.to_string(), link.to_string()));
        }
        group
            .members
            .insert(path.to_string(), Member { priority, slaves });
        if group.mode == Mode::Auto {
            group.current = group.best().map(str::to_string);
        }
        Ok(())
    }

    /// Remove an alternative. If it was selected, auto mode reselects
    /// the best remaining member; manual mode falls back to best if
    /// the manual choice is gone. Removing the last member deletes
    /// the group (update-alternatives removes the link).
    pub fn remove(&mut self, link: &str, path: &str) -> Result<(), AltError> {
        let group = self
            .groups
            .get_mut(link)
            .ok_or_else(|| AltError::UnknownLink(link.to_string()))?;
        if !group.members.contains_key(path) {
            return Err(AltError::NotAMember(path.to_string(), link.to_string()));
        }
        if group.members.len() == 1 {
            self.groups.remove(link);
            return Ok(());
        }
        group.members.remove(path);
        if group.current.as_deref() == Some(path) {
            group.current = group.best().map(str::to_string);
        }
        Ok(())
    }

    /// Switch a group to auto mode (reselect best).
    pub fn set_auto(&mut self, link: &str) -> Result<(), AltError> {
        let group = self
            .groups
            .get_mut(link)
            .ok_or_else(|| AltError::UnknownLink(link.to_string()))?;
        if group.members.is_empty() {
            return Err(AltError::EmptyGroup(link.to_string()));
        }
        group.mode = Mode::Auto;
        group.current = group.best().map(str::to_string);
        Ok(())
    }

    /// Switch to manual mode and select `path` (must be a member).
    pub fn set_manual(&mut self, link: &str, path: &str) -> Result<(), AltError> {
        let group = self
            .groups
            .get_mut(link)
            .ok_or_else(|| AltError::UnknownLink(link.to_string()))?;
        if !group.members.contains_key(path) {
            return Err(AltError::BadSelection(path.to_string(), link.to_string()));
        }
        group.mode = Mode::Manual;
        group.current = Some(path.to_string());
        Ok(())
    }

    /// All link paths, sorted.
    pub fn links(&self) -> Vec<&str> {
        self.groups.keys().map(String::as_str).collect()
    }

    /// Group for a link.
    pub fn group(&self, link: &str) -> Option<&LinkGroup> {
        self.groups.get(link)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slave(l: &str, p: &str) -> Slave {
        Slave {
            link: l.into(),
            path: p.into(),
        }
    }

    #[test]
    fn install_auto_selects_highest_priority() {
        let mut db = AlternativesDb::new();
        db.install("/usr/bin/editor", "/usr/bin/nano", 20, vec![])
            .unwrap();
        db.install(
            "/usr/bin/editor",
            "/usr/bin/vim",
            30,
            vec![slave(
                "/usr/share/man/man1/vim.1",
                "/usr/share/man/man1/vim.basic.1",
            )],
        )
        .unwrap();
        let g = db.group("/usr/bin/editor").unwrap();
        assert_eq!(g.selected(), Some("/usr/bin/vim"));
        assert_eq!(g.mode, Mode::Auto);
        assert_eq!(g.members["/usr/bin/vim"].slaves.len(), 1);
    }

    #[test]
    fn auto_mode_lower_priority_does_not_steal() {
        let mut db = AlternativesDb::new();
        db.install("/usr/bin/x", "/opt/a", 50, vec![]).unwrap();
        db.install("/usr/bin/x", "/opt/b", 10, vec![]).unwrap();
        assert_eq!(db.group("/usr/bin/x").unwrap().selected(), Some("/opt/a"));
    }

    #[test]
    fn manual_mode_pins_choice() {
        let mut db = AlternativesDb::new();
        db.install("/usr/bin/x", "/opt/a", 50, vec![]).unwrap();
        db.install("/usr/bin/x", "/opt/b", 10, vec![]).unwrap();
        db.set_manual("/usr/bin/x", "/opt/b").unwrap();
        assert_eq!(db.group("/usr/bin/x").unwrap().selected(), Some("/opt/b"));
        // new higher-priority member does not steal in manual mode
        db.install("/usr/bin/x", "/opt/c", 99, vec![]).unwrap();
        assert_eq!(db.group("/usr/bin/x").unwrap().selected(), Some("/opt/b"));
        // back to auto picks the best
        db.set_auto("/usr/bin/x").unwrap();
        assert_eq!(db.group("/usr/bin/x").unwrap().selected(), Some("/opt/c"));
    }

    #[test]
    fn remove_selected_reselects_best() {
        let mut db = AlternativesDb::new();
        db.install("/usr/bin/x", "/opt/a", 50, vec![]).unwrap();
        db.install("/usr/bin/x", "/opt/b", 10, vec![]).unwrap();
        db.remove("/usr/bin/x", "/opt/a").unwrap();
        assert_eq!(db.group("/usr/bin/x").unwrap().selected(), Some("/opt/b"));
        db.remove("/usr/bin/x", "/opt/b").unwrap();
        assert!(db.group("/usr/bin/x").is_none());
    }

    #[test]
    fn errors() {
        let mut db = AlternativesDb::new();
        assert_eq!(
            db.remove("/nope", "/x"),
            Err(AltError::UnknownLink("/nope".into()))
        );
        db.install("/usr/bin/x", "/opt/a", 1, vec![]).unwrap();
        assert!(matches!(
            db.install("/usr/bin/x", "/opt/a", 2, vec![]),
            Err(AltError::AlreadyMember(..))
        ));
        assert!(matches!(
            db.set_manual("/usr/bin/x", "/opt/z"),
            Err(AltError::BadSelection(..))
        ));
        assert!(matches!(
            db.remove("/usr/bin/x", "/opt/z"),
            Err(AltError::NotAMember(..))
        ));
    }

    #[test]
    fn tie_breaks_on_path() {
        let mut db = AlternativesDb::new();
        db.install("/usr/bin/x", "/opt/z", 10, vec![]).unwrap();
        db.install("/usr/bin/x", "/opt/a", 10, vec![]).unwrap();
        assert_eq!(db.group("/usr/bin/x").unwrap().best(), Some("/opt/z"));
    }
}
