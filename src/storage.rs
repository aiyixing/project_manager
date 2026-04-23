use anyhow::{Context, Result};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::PathBuf;

use crate::models::{AppConfig, ProjectList};

pub const APP_NAME: &str = "project_manager";
pub const PROJECTS_FILE: &str = "projects.json";
pub const CONFIG_FILE: &str = "config.json";

pub fn get_config_dir() -> Result<PathBuf> {
    let config_dir = dirs::config_dir()
        .context("无法获取配置目录")?
        .join(APP_NAME);
    
    if !config_dir.exists() {
        fs::create_dir_all(&config_dir)
            .with_context(|| format!("无法创建配置目录: {:?}", config_dir))?;
    }
    
    Ok(config_dir)
}

pub fn get_projects_file_path() -> Result<PathBuf> {
    let config_dir = get_config_dir()?;
    Ok(config_dir.join(PROJECTS_FILE))
}

pub fn get_app_config_file_path() -> Result<PathBuf> {
    let config_dir = get_config_dir()?;
    Ok(config_dir.join(CONFIG_FILE))
}

pub fn load_projects() -> Result<ProjectList> {
    let config_file = get_projects_file_path()?;
    
    if !config_file.exists() {
        return Ok(ProjectList::new());
    }
    
    let mut file = File::open(&config_file)
        .with_context(|| format!("无法打开项目列表文件: {:?}", config_file))?;
    
    let mut contents = String::new();
    file.read_to_string(&mut contents)
        .with_context(|| format!("无法读取项目列表文件: {:?}", config_file))?;
    
    if contents.trim().is_empty() {
        return Ok(ProjectList::new());
    }
    
    let projects: ProjectList = serde_json::from_str(&contents)
        .with_context(|| format!("无法解析项目列表文件: {:?}", config_file))?;
    
    Ok(projects)
}

pub fn save_projects(projects: &ProjectList) -> Result<()> {
    let config_file = get_projects_file_path()?;
    
    let contents = serde_json::to_string_pretty(projects)
        .context("无法序列化项目列表")?;
    
    let mut file = File::create(&config_file)
        .with_context(|| format!("无法创建项目列表文件: {:?}", config_file))?;
    
    file.write_all(contents.as_bytes())
        .with_context(|| format!("无法写入项目列表文件: {:?}", config_file))?;
    
    Ok(())
}

pub fn load_app_config() -> Result<AppConfig> {
    let config_file = get_app_config_file_path()?;
    
    if !config_file.exists() {
        return Ok(AppConfig::new());
    }
    
    let mut file = File::open(&config_file)
        .with_context(|| format!("无法打开应用配置文件: {:?}", config_file))?;
    
    let mut contents = String::new();
    file.read_to_string(&mut contents)
        .with_context(|| format!("无法读取应用配置文件: {:?}", config_file))?;
    
    if contents.trim().is_empty() {
        return Ok(AppConfig::new());
    }
    
    let config: AppConfig = serde_json::from_str(&contents)
        .with_context(|| format!("无法解析应用配置文件: {:?}", config_file))?;
    
    Ok(config)
}

pub fn save_app_config(config: &AppConfig) -> Result<()> {
    let config_file = get_app_config_file_path()?;
    
    let contents = serde_json::to_string_pretty(config)
        .context("无法序列化应用配置")?;
    
    let mut file = File::create(&config_file)
        .with_context(|| format!("无法创建应用配置文件: {:?}", config_file))?;
    
    file.write_all(contents.as_bytes())
        .with_context(|| format!("无法写入应用配置文件: {:?}", config_file))?;
    
    Ok(())
}
