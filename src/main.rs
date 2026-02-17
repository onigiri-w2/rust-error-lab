mod infra;
mod model;
mod repo;
mod usecase;

use clap::{Parser, Subcommand};
use infra::FileRepository;
use std::path::PathBuf;
use usecase::{AddTodoUseCase, CompleteTodoUseCase, ListTodoUseCase};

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
        eprintln!("Error: {e:?}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), anyhow::Error> {
    let cli = Cli::parse();
    let repo = FileRepository::new(cli.file);

    match cli.command {
        Commands::Add { title } => {
            let usecase = AddTodoUseCase::new(&repo);
            usecase.execute(title)?;
            println!("追加しました");
        }
        Commands::List => {
            let usecase = ListTodoUseCase::new(&repo);
            let list = usecase.execute()?;
            for todo in list.todos() {
                println!(
                    "[{}] {} - {}",
                    if todo.is_completed() { "x" } else { " " },
                    todo.id().value(),
                    todo.title().value()
                );
            }
        }
        Commands::Complete { id } => {
            let usecase = CompleteTodoUseCase::new(&repo);
            usecase.execute(id)?;
            println!("完了にしました");
        }
        Commands::Rename { id, title } => {
            let usecase = usecase::RenameTodoUseCase::new(&repo);
            usecase.execute(id, title)?;
            println!("タイトルを変更しました");
        }
    }
    Ok(())
}
