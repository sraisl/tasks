/*  Übung: Baue ein Tool mit 2 Subcommands:

todo add --task "Einkaufen" → Speichert Aufgabe
todo list → Zeigt alle Aufgaben an

(Tipp: Speichern in eine Datei mit std::fs)
*/

use clap::{Parser, Subcommand};
use std::fs::OpenOptions;
use std::io::Write;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[command(subcommand)]
    cmd: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Add {
        #[arg(short, long)]
        task: String,
    },
    
    List,
}

fn main() {
    let args = Args::parse();

    match args.cmd {
        Commands::Add { task } => add_task(task),
        Commands::List => list_tasks(),
    }
    
}

fn add_task(task: String) {
    let mut file = OpenOptions::new()
    .append(true)      // ← Anhängen!
    .create(true)      // ← Erstellen falls nicht existiert
    .open("tasks.txt")
    .unwrap();
writeln!(file, "{}", task).unwrap();
    
}

fn list_tasks() {
    match std::fs::read_to_string("tasks.txt") {
        Ok(content) => println!("{}", content),
        Err(_) => println!("Keine Aufgaben vorhanden!"),
    }
}
