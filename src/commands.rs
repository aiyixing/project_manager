use anyhow::{Context, Result};
use std::fs;
use std::path::PathBuf;

use crate::cli::{Cli, Commands, AITool, ConfigSubcommand};
use crate::models::{Project, ProjectSummary, InitResult, ConfigSummary, print_success, print_success_message, print_error};
use crate::storage::{load_projects, save_projects, load_app_config, save_app_config};
use crate::templates::{get_template_dir, copy_template, get_supported_tools};

pub fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Commands::New { name, description, path } => {
            create_project(name, description, path)
        }
        Commands::Link { name, path, description } => {
            link_project(name, path, description)
        }
        Commands::List => {
            list_projects()
        }
        Commands::Delete { name } => {
            delete_project(&name)
        }
        Commands::Init { name, tool, force } => {
            init_project(name, tool, force)
        }
        Commands::Config { subcommand } => {
            handle_config(subcommand)
        }
    }
}

fn create_project(name: String, description: String, path: Option<String>) -> Result<()> {
    let mut projects = load_projects()?;
    
    if projects.find(&name).is_some() {
        print_error("创建项目失败", format!("项目 '{}' 已存在", name));
        return Ok(());
    }
    
    let project_path = if let Some(p) = path {
        PathBuf::from(p)
    } else {
        let config = load_app_config()?;
        if let Some(default_dir) = config.default_project_dir {
            PathBuf::from(default_dir).join(&name)
        } else {
            std::env::current_dir()
                .context("无法获取当前目录")?
                .join(&name)
        }
    };
    
    if !project_path.exists() {
        fs::create_dir_all(&project_path)
            .with_context(|| format!("无法创建项目目录: {:?}", project_path))?;
    }
    
    let project = Project::new(
        name.clone(),
        description.clone(),
        project_path.to_string_lossy().to_string(),
    );
    
    let summary: ProjectSummary = ProjectSummary::from(&project);
    
    projects.add(project);
    save_projects(&projects)?;
    
    print_success("项目创建成功", summary);
    
    Ok(())
}

fn link_project(name: String, path: String, description: Option<String>) -> Result<()> {
    let mut projects = load_projects()?;
    
    if projects.find(&name).is_some() {
        print_error("关联项目失败", format!("项目 '{}' 已存在", name));
        return Ok(());
    }
    
    let project_path = PathBuf::from(&path);
    
    if !project_path.exists() {
        print_error("关联项目失败", format!("项目路径不存在: {:?}", project_path));
        return Ok(());
    }
    
    if !project_path.is_dir() {
        print_error("关联项目失败", format!("路径不是目录: {:?}", project_path));
        return Ok(());
    }
    
    let project = Project::linked(
        name.clone(),
        description.clone(),
        project_path.to_string_lossy().to_string(),
    );
    
    let summary: ProjectSummary = ProjectSummary::from(&project);
    
    projects.add(project);
    save_projects(&projects)?;
    
    print_success("项目关联成功", summary);
    
    Ok(())
}

fn list_projects() -> Result<()> {
    let projects = load_projects()?;
    let project_list = projects.list();
    
    let summaries: Vec<ProjectSummary> = project_list
        .iter()
        .map(|p| ProjectSummary::from(p))
        .collect();
    
    print_success("项目列表获取成功", summaries);
    
    Ok(())
}

fn delete_project(name: &str) -> Result<()> {
    let mut projects = load_projects()?;
    
    if projects.find(name).is_none() {
        print_error("删除项目失败", format!("项目 '{}' 不存在", name));
        return Ok(());
    }
    
    let removed = projects.remove(name);
    save_projects(&projects)?;
    
    if let Some(p) = removed {
        let summary: ProjectSummary = ProjectSummary::from(&p);
        print_success("项目删除成功", summary);
    } else {
        print_success_message(format!("项目 '{}' 已删除", name));
    }
    
    Ok(())
}

fn init_project(name: String, tool: AITool, force: bool) -> Result<()> {
    let projects = load_projects()?;
    
    let project = match projects.find(&name) {
        Some(p) => p,
        None => {
            print_error("初始化项目失败", format!("项目 '{}' 不存在", name));
            return Ok(());
        }
    };
    
    let project_path = PathBuf::from(&project.path);
    
    if !project_path.exists() {
        print_error("初始化项目失败", format!("项目路径不存在: {:?}", project_path));
        return Ok(());
    }
    
    if !project_path.is_dir() {
        print_error("初始化项目失败", format!("路径不是目录: {:?}", project_path));
        return Ok(());
    }
    
    let tool_name = tool.to_string();
    let template_dir = get_template_dir()?;
    let tool_template_dir_name = format!(".{}", tool_name);
    let tool_template_dir = template_dir.join(&tool_template_dir_name);
    
    if !tool_template_dir.exists() {
        let error_msg = format!(
            "未找到 '{}' 的模板文件，请在模板目录中添加对应模板",
            tool_template_dir_name
        );
        print_error("初始化项目失败", error_msg);
        println!("   支持的AI工具: {}", get_supported_tools().join(", "));
        println!("   模板目录: {:?}", template_dir);
        return Ok(());
    }
    
    let mut result = InitResult::new(
        name.clone(),
        project_path.to_string_lossy().to_string(),
        tool_name.clone(),
        tool_template_dir.to_string_lossy().to_string(),
    );
    
    if let Err(e) = copy_template(&tool_template_dir, &project_path, force, &mut result) {
        print_error("复制模板失败", e.to_string());
        return Ok(());
    }
    
    update_project_ai_tool_by_name(&name, &tool_name)?;
    
    print_success("项目初始化成功", result);
    
    Ok(())
}

fn update_project_ai_tool_by_name(name: &str, tool_name: &str) -> Result<()> {
    let mut projects = load_projects()?;
    
    if let Some(project) = projects.find_mut(name) {
        project.set_ai_tool(tool_name.to_string());
        save_projects(&projects)?;
    }
    
    Ok(())
}

fn handle_config(subcommand: ConfigSubcommand) -> Result<()> {
    match subcommand {
        ConfigSubcommand::Get { key } => {
            config_get(&key)
        }
        ConfigSubcommand::Set { key, value } => {
            config_set(&key, &value)
        }
        ConfigSubcommand::List => {
            config_list()
        }
    }
}

fn config_get(key: &str) -> Result<()> {
    let config = load_app_config()?;
    
    match config.get(key) {
        Some(value) => {
            print_success("获取配置成功", serde_json::json!({
                "key": key,
                "value": value
            }));
        }
        None => {
            print_error("获取配置失败", format!("配置项 '{}' 不存在", key));
        }
    }
    
    Ok(())
}

fn config_set(key: &str, value: &str) -> Result<()> {
    let mut config = load_app_config()?;
    
    config.set(key, value.to_string());
    save_app_config(&config)?;
    
    print_success("设置配置成功", serde_json::json!({
        "key": key,
        "value": value
    }));
    
    Ok(())
}

fn config_list() -> Result<()> {
    let config = load_app_config()?;
    let summary: ConfigSummary = ConfigSummary::from(&config);
    
    print_success("配置列表获取成功", summary);
    
    Ok(())
}
