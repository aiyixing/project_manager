use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "project_manager")]
#[command(about = "软件项目管理命令行工具", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    #[command(name = "new", about = "建立新项目")]
    New {
        #[arg(short, long, help = "项目名称")]
        name: String,
        
        #[arg(short, long, help = "项目描述")]
        description: String,
        
        #[arg(short, long, help = "项目路径（可选，默认为配置的默认目录）")]
        path: Option<String>,
    },
    
    #[command(name = "link", about = "关联旧项目")]
    Link {
        #[arg(short, long, help = "项目名称")]
        name: String,
        
        #[arg(short, long, help = "项目路径")]
        path: String,
        
        #[arg(short, long, help = "项目描述（可选）")]
        description: Option<String>,
    },
    
    #[command(name = "list", about = "列出所有项目")]
    List,
    
    #[command(name = "delete", about = "删除项目")]
    Delete {
        #[arg(short, long, help = "项目名称")]
        name: String,
    },
    
    #[command(name = "init", about = "初始化项目")]
    Init {
        #[arg(short, long, help = "项目名称")]
        name: String,
        
        #[arg(short, long, help = "AI CODING工具类型")]
        tool: AITool,
        
        #[arg(short, long, help = "是否覆盖已存在的文件（默认不覆盖）", default_value_t = false)]
        force: bool,
    },
    
    #[command(name = "config", about = "配置管理")]
    Config {
        #[command(subcommand)]
        subcommand: ConfigSubcommand,
    },
}

#[derive(Debug, Subcommand)]
pub enum ConfigSubcommand {
    #[command(name = "get", about = "获取配置项")]
    Get {
        #[arg(help = "配置项名称")]
        key: String,
    },
    
    #[command(name = "set", about = "设置配置项")]
    Set {
        #[arg(help = "配置项名称")]
        key: String,
        
        #[arg(help = "配置项值")]
        value: String,
    },
    
    #[command(name = "list", about = "列出所有配置")]
    List,
}

#[derive(Debug, Clone, clap::ValueEnum)]
pub enum AITool {
    #[value(name = "trae")]
    Trae,
    #[value(name = "cursor")]
    Cursor,
    #[value(name = "github_copilot")]
    GitHubCopilot,
    #[value(name = "codeium")]
    Codeium,
    #[value(name = "continue")]
    Continue,
}

impl std::fmt::Display for AITool {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AITool::Trae => write!(f, "trae"),
            AITool::Cursor => write!(f, "cursor"),
            AITool::GitHubCopilot => write!(f, "github_copilot"),
            AITool::Codeium => write!(f, "codeium"),
            AITool::Continue => write!(f, "continue"),
        }
    }
}
