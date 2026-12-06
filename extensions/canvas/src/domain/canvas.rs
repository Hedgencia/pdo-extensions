//! A Canvas (CONTEXT.md, « Extension Canvas »): an infinite surface with a
//! name, in at most one Projet of the core, active or in the Trash.

use serde::Serialize;

use super::Invalid;

/// The longest name a Canvas takes, in characters.
pub const NAME_MAX: usize = 200;

/// A Canvas as stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Canvas {
    pub id: String,
    pub name: String,
    /// The Projet of the core it is attached to; `None`: no Projet.
    pub project_id: Option<String>,
    /// The scene's background colour (Excalidraw's `viewBackgroundColor`);
    /// `None`: Excalidraw's default.
    pub background: Option<String>,
    /// Bumped each time a save changes the scene.
    pub scene_version: i64,
    pub created_at: String,
    pub created_by: String,
    pub updated_at: String,
    pub trashed_at: Option<String>,
    pub trashed_by: Option<String>,
}

/// Where a Canvas stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanvasState {
    Active,
    Trashed,
}

impl Canvas {
    pub fn state(&self) -> CanvasState {
        if self.trashed_at.is_some() {
            CanvasState::Trashed
        } else {
            CanvasState::Active
        }
    }

    /// The Projets its Operations are in: its own, or none.
    pub fn projects(&self) -> Vec<String> {
        self.project_id.iter().cloned().collect()
    }
}

/// The name a Canvas takes: `name` trimmed, neither empty nor longer than
/// [`NAME_MAX`].
pub fn valid_name(name: &str) -> Result<String, Invalid> {
    let name = name.trim();
    if name.is_empty() {
        return Err(Invalid("a canvas needs a name".into()));
    }
    if name.chars().count() > NAME_MAX {
        return Err(Invalid(format!(
            "a canvas name holds at most {NAME_MAX} characters"
        )));
    }
    Ok(name.to_string())
}

/// The Projet a Canvas is attached to: `None` for none, an id otherwise (an
/// empty id is none).
pub fn valid_project(project_id: Option<&str>) -> Option<String> {
    project_id
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(str::to_string)
}

/// The Projets of a move from `from` to `to`: both, once each. Moving a Canvas
/// takes the right in the Projet it leaves and in the one it enters.
pub fn move_projects(from: Option<&str>, to: Option<&str>) -> Vec<String> {
    let mut projects: Vec<String> = Vec::new();
    for project in [from, to].into_iter().flatten() {
        if !projects.iter().any(|p| p == project) {
            projects.push(project.to_string());
        }
    }
    projects
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_trimmed_and_never_empty() {
        assert_eq!(valid_name("  Agent cockpit "), Ok("Agent cockpit".into()));
        assert!(valid_name("   ").is_err());
        assert!(valid_name(&"x".repeat(NAME_MAX)).is_ok());
        assert!(valid_name(&"x".repeat(NAME_MAX + 1)).is_err());
    }

    #[test]
    fn an_empty_project_is_no_project() {
        assert_eq!(valid_project(Some(" prj-1 ")), Some("prj-1".into()));
        assert_eq!(valid_project(Some("")), None);
        assert_eq!(valid_project(None), None);
    }

    #[test]
    fn a_move_is_in_both_projects() {
        assert_eq!(move_projects(Some("a"), Some("b")), vec!["a", "b"]);
        assert_eq!(move_projects(None, Some("b")), vec!["b"]);
        assert_eq!(move_projects(Some("a"), Some("a")), vec!["a"]);
        assert!(move_projects(None, None).is_empty());
    }
}
