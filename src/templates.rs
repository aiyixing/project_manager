use anyhow::{Context, Result};
use std::fs;
use std::path::PathBuf;
use walkdir::WalkDir;

use crate::storage::get_config_dir;

pub const TEMPLATE_DIR_NAME: &str = "templates";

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
    let config_dir = get_config_dir()?;
    let template_dir = config_dir.join(TEMPLATE_DIR_NAME);
    
    if !template_dir.exists() {
        fs::create_dir_all(&template_dir)
            .with_context(|| format!("无法创建模板目录: {:?}", template_dir))?;
        
        create_default_templates(&template_dir)?;
    }
    
    Ok(template_dir)
}

fn create_default_templates(template_dir: &PathBuf) -> Result<()> {
    for tool in SUPPORTED_TOOLS.iter() {
        let tool_dir = template_dir.join(tool);
        if !tool_dir.exists() {
            fs::create_dir_all(&tool_dir)
                .with_context(|| format!("无法创建工具模板目录: {:?}", tool_dir))?;
            
            create_tool_template(&tool_dir, tool)?;
        }
    }
    
    Ok(())
}

fn create_tool_template(tool_dir: &PathBuf, tool_name: &str) -> Result<()> {
    match tool_name {
        "trae" => create_trae_template(tool_dir),
        "cursor" => create_cursor_template(tool_dir),
        "github_copilot" => create_github_copilot_template(tool_dir),
        "codeium" => create_codeium_template(tool_dir),
        "continue" => create_continue_template(tool_dir),
        _ => Ok(()),
    }
}

fn create_trae_template(tool_dir: &PathBuf) -> Result<()> {
    let vscode_dir = tool_dir.join(".vscode");
    fs::create_dir_all(&vscode_dir)?;
    
    let settings_content = r#"{
    "ai_assistant.request.env": "ppe",
    "ai_assistant.request.ppe": "ppe_trae_seed_code_internal",
    "files.associations": {
        "*.md": "markdown"
    },
    "editor.formatOnSave": true
}
"#;
    
    fs::write(vscode_dir.join("settings.json"), settings_content)?;
    
    let ai_config = r#"# Trae AI 项目配置

## 项目概述
请在此处描述您的项目目标和主要功能。

## 技术栈
- 前端: 
- 后端:
- 数据库:
- 其他:

## 代码规范
- 命名规范:
- 注释规范:
- 测试规范:

## 目录结构
请描述项目的主要目录结构
"#;
    
    fs::write(tool_dir.join(".trae-ai.md"), ai_config)?;
    
    println!("✅ 已创建 Trae 模板到: {:?}", tool_dir);
    Ok(())
}

fn create_cursor_template(tool_dir: &PathBuf) -> Result<()> {
    let cursor_dir = tool_dir.join(".cursor");
    fs::create_dir_all(&cursor_dir)?;
    
    let rules_content = r#"# Cursor Rules

## 项目上下文
- 项目类型:
- 主要技术栈:
- 代码风格:

## 常用命令
- 安装依赖:
- 运行开发服务器:
- 构建项目:
- 运行测试:

## 代码规范
1. 使用 TypeScript 时优先使用类型注解
2. 组件使用函数式组件
3. 遵循项目现有代码风格

## 注意事项
- 提交代码前请运行测试
- 遵循 Git 提交规范
"#;
    
    fs::write(cursor_dir.join("rules.md"), rules_content)?;
    
    let context_content = r#"# Project Context

## Overview


## Architecture


## Key Dependencies


## Environment Variables

"#;
    
    fs::write(cursor_dir.join("context.md"), context_content)?;
    
    println!("✅ 已创建 Cursor 模板到: {:?}", tool_dir);
    Ok(())
}

fn create_github_copilot_template(tool_dir: &PathBuf) -> Result<()> {
    let copilot_dir = tool_dir.join(".github");
    fs::create_dir_all(&copilot_dir)?;
    
    let copilot_config = r#"# GitHub Copilot 配置

## 项目信息
- 项目名称:
- 项目描述:
- 主要编程语言:

## 代码风格指南
- 缩进:
- 引号:
- 分号:
- 命名规范:

## 项目特定指令
请添加项目特定的代码生成指令
"#;
    
    fs::write(copilot_dir.join("COPILOT.md"), copilot_config)?;
    
    println!("✅ 已创建 GitHub Copilot 模板到: {:?}", tool_dir);
    Ok(())
}

fn create_codeium_template(tool_dir: &PathBuf) -> Result<()> {
    let codeium_config = r#"# Codeium 项目配置

## 项目概述


## 技术栈


## 代码规范


## 常用快捷键
- 触发补全: Tab
- 接受建议: Tab
- 拒绝建议: Esc

## 注意事项
"#;
    
    fs::write(tool_dir.join(".codeium.md"), codeium_config)?;
    
    println!("✅ 已创建 Codeium 模板到: {:?}", tool_dir);
    Ok(())
}

fn create_continue_template(tool_dir: &PathBuf) -> Result<()> {
    let continue_dir = tool_dir.join(".continue");
    fs::create_dir_all(&continue_dir)?;
    
    let config_json = r#"{
  "models": [
    {
      "title": "Default",
      "provider": "openai",
      "model": "gpt-4",
      "apiKey": "YOUR_API_KEY"
    }
  ],
  "customCommands": [
    {
      "name": "test",
      "prompt": "Write a comprehensive set of unit tests for the selected code. It should setup, run tests that check for correctness including edge cases. It should be thorough, well structured, and use descriptive names for the tests.",
      "description": "Write unit tests for selected code"
    }
  ],
  "tabAutocompleteModel": {
    "title": "Autocomplete",
    "provider": "openai",
    "model": "gpt-3.5-turbo"
  }
}
"#;
    
    fs::write(continue_dir.join("config.json"), config_json)?;
    
    let context_content = r#"# Continue Context

## Project Info


## Architecture


## Key Files

"#;
    
    fs::write(continue_dir.join("context.md"), context_content)?;
    
    println!("✅ 已创建 Continue 模板到: {:?}", tool_dir);
    Ok(())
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
