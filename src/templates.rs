use anyhow::{Context, Result};
use std::fs;
use std::path::PathBuf;
use walkdir::WalkDir;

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
    
    if !template_dir.exists() {
        println!("ℹ️  模板目录不存在: {:?}", template_dir);
        println!("   请创建模板目录结构:");
        println!("   {}/", TEMPLATE_DIR_NAME);
        for tool in SUPPORTED_TOOLS.iter() {
            println!("      ├── .{}/", tool);
        }
        println!();
        println!("   或者使用 --help 查看更多帮助");
    }
    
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

pub fn copy_template(source_dir: &PathBuf, target_dir: &PathBuf) -> Result<()> {
    if !source_dir.exists() {
        anyhow::bail!("模板目录不存在: {:?}", source_dir);
    }
    
    if !target_dir.exists() {
        fs::create_dir_all(target_dir)
            .with_context(|| format!("无法创建目标目录: {:?}", target_dir))?;
    }
    
    let mut copied_count = 0;
    
    for entry in WalkDir::new(source_dir) {
        let entry = entry?;
        let source_path = entry.path();
        
        if source_path.is_file() {
            let relative_path = source_path.strip_prefix(source_dir)
                .context("无法计算相对路径")?;
            let target_path = target_dir.join(relative_path);
            
            if let Some(parent) = target_path.parent() {
                if !parent.exists() {
                    fs::create_dir_all(parent)
                        .with_context(|| format!("无法创建目标子目录: {:?}", parent))?;
                }
            }
            
            if target_path.exists() {
                println!("⚠️  跳过已存在的文件: {:?}", relative_path);
                continue;
            }
            
            fs::copy(source_path, &target_path)
                .with_context(|| format!("无法复制文件: {:?} -> {:?}", source_path, target_path))?;
            
            println!("✅ 已复制: {:?}", relative_path);
            copied_count += 1;
        }
    }
    
    if copied_count == 0 {
        println!("ℹ️  没有文件被复制（所有文件可能已存在）");
    } else {
        println!("✅ 共复制了 {} 个文件", copied_count);
    }
    
    Ok(())
}
