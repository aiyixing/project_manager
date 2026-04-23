use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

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
    
    #[allow(dead_code)]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub default_project_dir: Option<String>,
    
    #[serde(default)]
    pub template_dir: Option<String>,
    
    #[serde(default)]
    pub default_ai_tool: Option<String>,
    
    #[serde(flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            default_project_dir: None,
            template_dir: None,
            default_ai_tool: None,
            extra: HashMap::new(),
        }
    }
}

impl AppConfig {
    pub fn new() -> Self {
        Self::default()
    }
    
    pub fn get(&self, key: &str) -> Option<String> {
        match key {
            "default_project_dir" => self.default_project_dir.clone(),
            "template_dir" => self.template_dir.clone(),
            "default_ai_tool" => self.default_ai_tool.clone(),
            _ => self.extra.get(key).and_then(|v| v.as_str().map(|s| s.to_string())),
        }
    }
    
    pub fn set(&mut self, key: &str, value: String) {
        match key {
            "default_project_dir" => {
                self.default_project_dir = if value.is_empty() { None } else { Some(value) };
            }
            "template_dir" => {
                self.template_dir = if value.is_empty() { None } else { Some(value) };
            }
            "default_ai_tool" => {
                self.default_ai_tool = if value.is_empty() { None } else { Some(value) };
            }
            _ => {
                self.extra.insert(key.to_string(), serde_json::Value::String(value));
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiResponse<T: Serialize> {
    pub success: bool,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn success(message: impl Into<String>, data: T) -> Self {
        Self {
            success: true,
            message: message.into(),
            data: Some(data),
            error: None,
        }
    }
    
    pub fn success_without_data(message: impl Into<String>) -> Self {
        Self {
            success: true,
            message: message.into(),
            data: None,
            error: None,
        }
    }
    
    pub fn error(message: impl Into<String>, error: impl Into<String>) -> Self {
        Self {
            success: false,
            message: message.into(),
            data: None,
            error: Some(error.into()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSummary {
    pub id: String,
    pub name: String,
    pub description: String,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ai_tool: Option<String>,
    pub is_linked: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl From<&Project> for ProjectSummary {
    fn from(project: &Project) -> Self {
        Self {
            id: project.id.clone(),
            name: project.name.clone(),
            description: project.description.clone(),
            path: project.path.clone(),
            ai_tool: project.ai_tool.clone(),
            is_linked: project.is_linked,
            created_at: project.created_at.format("%Y-%m-%d %H:%M:%S").to_string(),
            updated_at: project.updated_at.format("%Y-%m-%d %H:%M:%S").to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InitResult {
    pub project_name: String,
    pub project_path: String,
    pub ai_tool: String,
    pub template_source: String,
    pub copied_files: Vec<String>,
    pub skipped_files: Vec<String>,
}

impl InitResult {
    pub fn new(project_name: String, project_path: String, ai_tool: String, template_source: String) -> Self {
        Self {
            project_name,
            project_path,
            ai_tool,
            template_source,
            copied_files: Vec::new(),
            skipped_files: Vec::new(),
        }
    }
    
    pub fn add_copied(&mut self, file: String) {
        self.copied_files.push(file);
    }
    
    pub fn add_skipped(&mut self, file: String) {
        self.skipped_files.push(file);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigSummary {
    pub default_project_dir: Option<String>,
    pub template_dir: Option<String>,
    pub default_ai_tool: Option<String>,
    pub extra: HashMap<String, serde_json::Value>,
}

impl From<&AppConfig> for ConfigSummary {
    fn from(config: &AppConfig) -> Self {
        Self {
            default_project_dir: config.default_project_dir.clone(),
            template_dir: config.template_dir.clone(),
            default_ai_tool: config.default_ai_tool.clone(),
            extra: config.extra.clone(),
        }
    }
}

pub fn print_json<T: Serialize>(response: &ApiResponse<T>) {
    let json = serde_json::to_string_pretty(response)
        .unwrap_or_else(|_| String::from(r#"{"success": false, "message": "JSON序列化失败"}"#));
    println!("{}", json);
}

pub fn print_success<T: Serialize>(message: impl Into<String>, data: T) {
    let response = ApiResponse::success(message, data);
    print_json(&response);
}

pub fn print_success_message(message: impl Into<String>) {
    let response: ApiResponse<()> = ApiResponse::success_without_data(message);
    print_json(&response);
}

pub fn print_error(message: impl Into<String>, error: impl Into<String>) {
    let response: ApiResponse<()> = ApiResponse::error(message, error);
    print_json(&response);
}
