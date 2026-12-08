#![forbid(unsafe_code)]
//! SigmaOS-appcode: JetBrains AppCode IDE model.
//!
//! Real implementation: projects, workspaces, validation.
//! Replaces the 31-line stub.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub language: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace {
    pub id: String,
    pub project_id: String,
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppcodeError {
    EmptyProjectName,
    DuplicateProject(String),
    /// Underlying I/O failure (message form to keep the error Eq).
    Io(String),
    /// Malformed store line (1-based).
    CorruptLine(usize),
}

impl fmt::Display for AppcodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyProjectName => write!(f, "project name must not be empty"),
            Self::DuplicateProject(id) => write!(f, "duplicate project {:?}", id),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptLine(n) => write!(f, "corrupt store line {n}"),
        }
    }
}

impl std::error::Error for AppcodeError {}

pub struct Appcode {
    pub name: String,
    projects: BTreeMap<String, Project>,
    workspaces: BTreeMap<String, Workspace>,
}

impl Appcode {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            projects: BTreeMap::new(),
            workspaces: BTreeMap::new(),
        }
    }

    pub fn add_project(&mut self, p: Project) -> Result<(), AppcodeError> {
        if p.name.trim().is_empty() {
            return Err(AppcodeError::EmptyProjectName);
        }
        let id = p.id.clone();
        if self.projects.contains_key(&id) {
            return Err(AppcodeError::DuplicateProject(id.clone()));
        }
        self.projects.insert(id, p);
        Ok(())
    }

    pub fn project_count(&self) -> usize {
        self.projects.len()
    }

    pub fn get_project(&self, id: &str) -> Option<&Project> {
        self.projects.get(id)
    }

    pub fn add_workspace(&mut self, w: Workspace) {
        self.workspaces.insert(w.id.clone(), w);
    }

    pub fn get_workspace(&self, id: &str) -> Option<&Workspace> {
        self.workspaces.get(id)
    }
    /// Iterate all project entries in id-sorted order.
    pub fn project_items(&self) -> impl Iterator<Item = &Project> {
        self.projects.values()
    }
    /// Iterate all workspace entries in id-sorted order.
    pub fn workspace_items(&self) -> impl Iterator<Item = &Workspace> {
        self.workspaces.values()
    }
    /// Persist all entities to `path` as tab-separated text.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut out = String::new();
        for e in self.projects.values() {
            out.push_str(&format!(
                "T0\t{}\n",
                [flat(&e.id), flat(&e.name), flat(&e.language)].join("\t")
            ));
        }
        for e in self.workspaces.values() {
            out.push_str(&format!(
                "T1\t{}\n",
                [flat(&e.id), flat(&e.project_id), flat(&e.path)].join("\t")
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, out)
    }

    /// Load entities previously written by `save_to`.
    /// Missing files yield an empty manager; malformed lines are rejected.
    pub fn load_from(path: &std::path::Path) -> Result<Self, AppcodeError> {
        let mut m = Self::new("default");
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(m),
            Err(e) => return Err(AppcodeError::Io(e.to_string())),
        };
        for (lineno, line) in text.lines().enumerate() {
            let bad = || AppcodeError::CorruptLine(lineno + 1);
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["T0", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_project(Project {
                        id: v[0].to_string(),
                        name: v[1].to_string(),
                        language: v[2].to_string(),
                    })
                    .map_err(|_| bad())?;
                }
                ["T1", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_workspace(Workspace {
                        id: v[0].to_string(),
                        project_id: v[1].to_string(),
                        path: v[2].to_string(),
                    });
                }
                _ => return Err(bad()),
            }
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_aaa() {
        let a = Appcode::new("Appcode");
        assert_eq!(a.name, "Appcode");
        assert_eq!(a.project_count(), 0);
    }

    #[test]
    fn test_add_aaa() {
        let mut a = Appcode::new("Appcode");
        let project = Project {
            id: "p1".into(),
            name: "PythonApp".into(),
            language: "Python".into(),
        };
        a.add_project(project).unwrap();
        assert_eq!(a.project_count(), 1);
    }

    #[test]
    fn test_empty_rejected_aaa() {
        let mut a = Appcode::new("Appcode");
        let project = Project {
            id: "x".into(),
            name: "".into(),
            language: "x".into(),
        };
        assert!(a.add_project(project).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut a = Appcode::new("Appcode");
        let project = Project {
            id: "x".into(),
            name: "X".into(),
            language: "x".into(),
        };
        a.add_project(project).unwrap();
        let project2 = Project {
            id: "x".into(),
            name: "X".into(),
            language: "x".into(),
        };
        assert!(a.add_project(project2).is_err());
    }
}
