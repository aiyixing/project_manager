use anyhow::{Context, Result};
use std::fs;
use std::path::PathBuf;

use crate::cli::{Cli, Commands, AITool};
use crate::models::{Project, ProjectList};
use crate::storage::{load_projects, save_projects};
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
        Commands::Init { name, tool } => {
            init_project(name, tool)
        }
    }
}

fn create_project(name: String, description: String, path: Option<String>) -> Result<()> {
    let mut projects = load_projects()?;
    
    if projects.find(&name).is_some() {
        anyhow::bail!("项目 '{}' 已存在", name);
    }
    
    let project_path = if let Some(p) = path {
        PathBuf::from(p)
    } else {
        std::env::current_dir()
            .context("无法获取当前目录")?
            .join(&name)
    };
    
    if !project_path.exists() {
        fs::create_dir_all(&project_path)
            .with_context(|| format!("无法创建项目目录: {:?}", project_path))?;
        println!("已创建项目目录: {:?}", project_path);
    }
    
    let project = Project::new(
        name.clone(),
        description,
        project_path.to_string_lossy().to_string(),
    );
    
    projects.add(project);
    save_projects(&projects)?;
    
    println!("✅ 项目 '{}' 创建成功！", name);
    println!("   路径: {:?}", project_path);
    
    Ok(())
}

fn link_project(name: String, path: String, description: Option<String>) -> Result<()> {
    let mut projects = load_projects()?;
    
    if projects.find(&name).is_some() {
        anyhow::bail!("项目 '{}' 已存在", name);
    }
    
    let project_path = PathBuf::from(&path);
    
    if !project_path.exists() {
        anyhow::bail!("项目路径不存在: {:?}", project_path);
    }
    
    if !project_path.is_dir() {
        anyhow::bail!("路径不是目录: {:?}", project_path);
    }
    
    let project = Project::linked(
        name.clone(),
        description,
        project_path.to_string_lossy().to_string(),
    );
    
    projects.add(project);
    save_projects(&projects)?;
    
    println!("✅ 项目 '{}' 关联成功！", name);
    println!("   路径: {:?}", project_path);
    
    Ok(())
}

fn list_projects() -> Result<()> {
    let projects = load_projects()?;
    let project_list = projects.list();
    
    if project_list.is_empty() {
        println!("暂无项目");
        return Ok(());
    }
    
    println!("📋 项目列表 (共 {} 个):", project_list.len());
    println!("{:-<80}", "");
    
    for (index, project) in project_list.iter().enumerate() {
        let linked = if project.is_linked { "[关联]" } else { "[新建]" };
        let ai_tool = project.ai_tool.as_deref().unwrap_or("未设置");
        
        println!("[{}] {} {}", index + 1, project.name, linked);
        println!("    描述: {}", project.description);
        println!("    路径: {}", project.path);
        println!("    AI工具: {}", ai_tool);
        println!("    创建时间: {}", project.created_at.format("%Y-%m-%d %H:%M:%S"));
        println!("{:-<80}", "");
    }
    
    Ok(())
}

fn delete_project(name: &str) -> Result<()> {
    let mut projects = load_projects()?;
    
    if projects.find(name).is_none() {
        anyhow::bail!("项目 '{}' 不存在", name);
    }
    
    let removed = projects.remove(name);
    save_projects(&projects)?;
    
    println!("✅ 项目 '{}' 已从列表中删除", name);
    if let Some(p) = removed {
        println!("   原路径: {}", p.path);
        println!("   注意: 项目目录未被删除，请手动处理");
    }
    
    Ok(())
}

fn init_project(name: String, tool: AITool) -> Result<()> {
    let projects = load_projects()?;
    
    let project = projects.find(&name)
        .with_context(|| format!("项目 '{}' 不存在", name))?;
    
    let project_path = PathBuf::from(&project.path);
    
    if !project_path.exists() {
        anyhow::bail!("项目路径不存在: {:?}", project_path);
    }
    
    if !project_path.is_dir() {
        anyhow::bail!("路径不是目录: {:?}", project_path);
    }
    
    let tool_name = tool.to_string();
    let template_dir = get_template_dir()?;
    let tool_template_dir_name = format!(".{}", tool_name);
    let tool_template_dir = template_dir.join(&tool_template_dir_name);
    
    if !tool_template_dir.exists() {
        println!("⚠️  未找到 '{}' 的模板文件", tool_template_dir_name);
        println!("   支持的AI工具: {}", get_supported_tools().join(", "));
        println!("   模板目录结构示例: p-template/.trae/, p-template/.cursor/ 等");
        println!("   请在模板目录中添加对应模板: {:?}", tool_template_dir);
        
        update_project_ai_tool_by_name(&name, &tool_name)?;
        return Ok(());
    }
    
    copy_template(&tool_template_dir, &project_path)?;
    update_project_ai_tool_by_name(&name, &tool_name)?;
    
    println!("✅ 项目 '{}' 初始化成功！", name);
    println!("   路径: {:?}", project_path);
    println!("   AI工具: {}", tool_name);
    println!("   模板来源: {:?}", tool_template_dir);
    
    Ok(())
}

fn update_project_ai_tool_by_name(name: &str, tool_name: &str) -> Result<()> {
    let mut projects = load_projects()?;
    
    if let Some(project) = projects.find_mut(name) {
        project.set_ai_tool(tool_name.to_string());
        save_projects(&projects)?;
        println!("✅ 已更新项目的AI工具配置");
        return Ok(());
    }
    
    println!("ℹ️  未找到项目 '{}'", name);
    Ok(())
}

#[allow(dead_code)]
fn update_project_ai_tool(project_path: &PathBuf, tool_name: &str) -> Result<()> {
    let mut projects = load_projects()?;
    let path_str = project_path.to_string_lossy().to_string();
    
    for project in projects.projects.iter_mut() {
        if project.path == path_str {
            project.set_ai_tool(tool_name.to_string());
            save_projects(&projects)?;
            println!("✅ 已更新项目的AI工具配置");
            return Ok(());
        }
    }
    
    println!("ℹ️  该路径尚未关联到任何项目，AI工具配置已保存到项目目录");
    Ok(())
}
