use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub description: String,
    pub path: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub ai_tool: Option<String>,
    pub is_linked: bool,
}

impl Project {
    pub fn new(name: String, description: String, path: String) -> Self {
        let now = Utc::now();
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name,
            description,
            path,
            created_at: now,
            updated_at: now,
            ai_tool: None,
            is_linked: false,
        }
    }
    
    pub fn linked(name: String, description: Option<String>, path: String) -> Self {
        let now = Utc::now();
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name,
            description: description.unwrap_or_else(|| String::from("关联的旧项目")),
            path,
            created_at: now,
            updated_at: now,
            ai_tool: None,
            is_linked: true,
        }
    }
    
    pub fn update_description(&mut self, description: String) {
        self.description = description;
        self.updated_at = Utc::now();
    }
    
    pub fn set_ai_tool(&mut self, tool: String) {
        self.ai_tool = Some(tool);
        self.updated_at = Utc::now();
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProjectList {
    pub projects: Vec<Project>,
}

impl Default for ProjectList {
    fn default() -> Self {
        Self {
            projects: Vec::new(),
        }
    }
}

impl ProjectList {
    pub fn new() -> Self {
        Self::default()
    }
    
    pub fn add(&mut self, project: Project) {
        self.projects.push(project);
    }
    
    pub fn remove(&mut self, name: &str) -> Option<Project> {
        let index = self.projects.iter().position(|p| p.name == name);
        index.map(|i| self.projects.remove(i))
    }
    
    pub fn find(&self, name: &str) -> Option<&Project> {
        self.projects.iter().find(|p| p.name == name)
    }
    
    pub fn find_mut(&mut self, name: &str) -> Option<&mut Project> {
        self.projects.iter_mut().find(|p| p.name == name)
    }
    
    pub fn list(&self) -> &Vec<Project> {
        &self.projects
    }
}
