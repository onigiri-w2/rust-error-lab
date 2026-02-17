mod infra;
mod model;
mod repo;
mod usecase;

use crate::usecase::{
    AddTodoError, CompleteTodoError, CompleteTodoUseCase, ListTodoError, ListTodoUseCase,
};
use clap::{Parser, Subcommand};
use infra::FileRepository;
use std::path::PathBuf;
use usecase::AddTodoUseCase;

#[derive(Parser)]
#[command(name = "todo")]
struct Cli {
    #[arg(short, long, default_value = "./todos.json")]
    file: PathBuf,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Add {
        #[arg(short, long)]
        title: String,
    },
    List,
    Complete {
        #[arg(short, long)]
        id: String,
    },
    Rename {
        #[arg(short, long)]
        id: String,
        #[arg(short, long)]
        title: String,
    },
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {e}");
        if e.chain().count() > 1 {
            for cause in e.chain().skip(1) {
                eprintln!("  Caused by: {cause}");
            }
        }
        std::process::exit(1);
    }
}

fn run() -> Result<(), anyhow::Error> {
    let cli = Cli::parse();
    let repo = FileRepository::new(cli.file);

    match cli.command {
        Commands::Add { title } => {
            let usecase = AddTodoUseCase::new(&repo);
            usecase.execute(title).map_err(|e| match e {
                AddTodoError::EmptyTitle => anyhow::anyhow!("タイトルは空にできません"),
                AddTodoError::TooLongTitle(max) => {
                    anyhow::anyhow!("タイトルは{max}文字以内でなければなりません")
                }
                AddTodoError::DuplicateTitle => {
                    anyhow::anyhow!("同じタイトルのTodoが既に存在しています")
                }
                AddTodoError::Unexpected(e) => e.context("予期せぬエラーが発生しました"),
            })?;
            println!("追加しました");
        }
        Commands::List => {
            let usecase = ListTodoUseCase::new(&repo);
            let list = usecase.execute().map_err(|e| match e {
                ListTodoError::Unexpected(e) => e,
            })?;
            for todo in list.todos() {
                let status = if todo.is_completed() { "✓" } else { " " };
                println!(
                    "[{status}] {} - {}",
                    todo.id().value(),
                    todo.title().value()
                );
            }
        }
        Commands::Complete { id } => {
            let usecase = CompleteTodoUseCase::new(&repo);
            usecase.execute(id).map_err(|e| match e {
                CompleteTodoError::NotFound(id) => {
                    anyhow::anyhow!("指定されたIDのTodoが見つかりません: {id}")
                }
                CompleteTodoError::InvalidId => anyhow::anyhow!("無効なID形式です"),
                CompleteTodoError::AlreadyCompleted => {
                    anyhow::anyhow!("このTodoは既に完了しています")
                }
                CompleteTodoError::Unexpected(e) => e.context("予期せぬエラーが発生しました"),
            })?;
            println!("完了しました");
        }
        Commands::Rename { id, title } => {
            let usecase = usecase::RenameTodoUseCase::new(&repo);
            usecase.execute(id, title).map_err(|e| match e {
                usecase::RenameTodoError::NotFound(id) => {
                    anyhow::anyhow!("指定されたIDのTodoが見つかりません: {id}")
                }
                usecase::RenameTodoError::InvalidId => anyhow::anyhow!("無効なID形式です"),
                usecase::RenameTodoError::EmptyTitle => {
                    anyhow::anyhow!("タイトルは空にできません")
                }
                usecase::RenameTodoError::TooLongTitle(max) => {
                    anyhow::anyhow!("タイトルは{max}文字以内でなければなりません")
                }
                usecase::RenameTodoError::DuplicateTitle => {
                    anyhow::anyhow!("同じタイトルのTodoが既に存在しています")
                }
                usecase::RenameTodoError::Unexpected(e) => {
                    e.context("予期せぬエラーが発生しました")
                }
            })?;
            println!("タイトルを変更しました");
        }
    }
    Ok(())
}
