use anyhow::{Context, Result};
use std::fs;
use std::path::PathBuf;
use walkdir::WalkDir;

use crate::models::InitResult;
use crate::storage::load_app_config;

pub const TEMPLATE_DIR_NAME: &str = "p-template";

pub const SUPPORTED_TOOLS: [&str; 5] = [
    "trae",
    "cursor",
    "github_copilot",
    "codeium",
    "continue",
];

pub fn get_supported_tools() -> Vec<String> {
    SUPPORTED_TOOLS.iter().map(|s| s.to_string()).collect()
}

pub fn get_template_dir() -> Result<PathBuf> {
    if let Ok(config) = load_app_config() {
        if let Some(custom_template_dir) = config.template_dir {
            let template_dir = PathBuf::from(&custom_template_dir);
            if template_dir.exists() {
                return Ok(template_dir);
            }
        }
    }
    
    if let Ok(current_dir) = std::env::current_dir() {
        let template_dir = current_dir.join(TEMPLATE_DIR_NAME);
        if template_dir.exists() {
            return Ok(template_dir);
        }
    }
    
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            let template_dir = exe_dir.join(TEMPLATE_DIR_NAME);
            if template_dir.exists() {
                return Ok(template_dir);
            }
        }
    }
    
    let project_root = find_project_root()?;
    let template_dir = project_root.join(TEMPLATE_DIR_NAME);
    
    Ok(template_dir)
}

fn find_project_root() -> Result<PathBuf> {
    if let Ok(exe_path) = std::env::current_exe() {
        let mut current = exe_path.clone();
        while let Some(parent) = current.parent() {
            let cargo_toml = parent.join("Cargo.toml");
            if cargo_toml.exists() {
                return Ok(parent.to_path_buf());
            }
            current = parent.to_path_buf();
        }
    }
    
    if let Ok(current_dir) = std::env::current_dir() {
        let mut current = current_dir.clone();
        loop {
            let cargo_toml = current.join("Cargo.toml");
            if cargo_toml.exists() {
                return Ok(current);
            }
            if !current.pop() {
                break;
            }
        }
    }
    
    std::env::current_dir()
        .context("无法确定项目根目录，请在包含 p-template 目录的位置运行命令")
}

pub fn copy_template(
    source_dir: &PathBuf,
    target_dir: &PathBuf,
    force: bool,
    result: &mut InitResult,
) -> Result<()> {
    if !source_dir.exists() {
        anyhow::bail!("模板目录不存在: {:?}", source_dir);
    }
    
    if !target_dir.exists() {
        fs::create_dir_all(target_dir)
            .with_context(|| format!("无法创建目标目录: {:?}", target_dir))?;
    }
    
    for entry in WalkDir::new(source_dir) {
        let entry = entry?;
        let source_path = entry.path();
        
        if source_path.is_file() {
            let relative_path = source_path.strip_prefix(source_dir)
                .context("无法计算相对路径")?;
            let target_path = target_dir.join(relative_path);
            let relative_str = relative_path.to_string_lossy().to_string();
            
            if let Some(parent) = target_path.parent() {
                if !parent.exists() {
                    fs::create_dir_all(parent)
                        .with_context(|| format!("无法创建目标子目录: {:?}", parent))?;
                }
            }
            
            if target_path.exists() && !force {
                result.add_skipped(relative_str);
                continue;
            }
            
            fs::copy(source_path, &target_path)
                .with_context(|| format!("无法复制文件: {:?} -> {:?}", source_path, target_path))?;
            
            result.add_copied(relative_str);
        }
    }
    
    Ok(())
}
