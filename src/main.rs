// Manage todo lists in Rust

use std::env;
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};

#[derive(Debug, PartialEq)]
enum TaskStatus {
    Pending,
    Completed,
}

impl std::fmt::Display for TaskStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            TaskStatus::Pending => write!(f, "[ ]"),
            TaskStatus::Completed => write!(f, "[x]"),
        }
    }
}

#[derive(Debug)]
struct Task {
    description: String,
    status: TaskStatus,
}

impl Task {
    fn new(description: String) -> Self {
        Task {
            description,
            status: TaskStatus::Pending,
        }
    }
}

fn load_tasks() -> io::Result<Vec<Task>> {
    let file = File::open("tasks.txt")?;
    let reader = BufReader::new(file);
    let mut tasks = Vec::new();

    for line in reader.lines() {
        let line = line?;
        let status = if line.starts_with("[x] ") {
            TaskStatus::Completed
        } else {
            TaskStatus::Pending
        };

        let description = line[4..].to_string();

        tasks.push(Task { description, status });
    }

    Ok(tasks)
}

fn save_tasks(tasks: &Vec<Task>) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .truncate(true)
        .create(true)
        .open("tasks.txt")?;

    for task in tasks {
        let line = format!("{} {}\n", task.status, task.description);
        file.write_all(line.as_bytes())?;
    }

    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut tasks = match load_tasks() {
        Ok(loaded_tasks) => loaded_tasks,
        Err(e) => {
            eprintln!(
                "No se pudo cargar el archivo de tareas. Creando una nueva lista. Error: {}",
                e
            );
            Vec::new()
        }
    };

    if args.len() > 1 {
        let command = &args[1];

        match command.as_str() {
            "add" => {
                if args.len() > 2 {
                    let new_task_description = args[2..].join(" ");
                    let new_task = Task::new(new_task_description);
                    tasks.push(new_task);
                    if let Err(e) = save_tasks(&tasks) {
                        eprintln!("Error al guardar la tarea: {}", e);
                    }
                } else {
                    println!("Uso: add <descripción de la tarea>");
                }
            }
            "done" => {
                if args.len() > 2 {
                    if let Ok(task_index) = args[2].parse::<usize>() {
                        if task_index > 0 && task_index <= tasks.len() {
                            if let Some(task) = tasks.get_mut(task_index - 1) {
                                task.status = TaskStatus::Completed;
                                if let Err(e) = save_tasks(&tasks) {
                                    eprintln!("Error al guardar la tarea: {}", e);
                                }
                            }
                        } else {
                            eprintln!(
                                "Error: El índice debe ser un número entre 1 y {}.",
                                tasks.len()
                            );
                        }
                    } else {
                        eprintln!("Error: Por favor, introduce un número válido para la tarea.");
                    }
                } else {
                    println!("Uso: done <número de la tarea>");
                }
            }
            "delete" | "rm" => {
                if args.len() > 2 {
                    if let Ok(task_index) = args[2].parse::<usize>() {
                        if task_index > 0 && task_index <= tasks.len() {
                            tasks.remove(task_index - 1);
                            println!("Tarea {} eliminada.", task_index);
                            if let Err(e) = save_tasks(&tasks) {
                                eprintln!("Error al guardar las tareas: {}", e);
                            }
                        } else {
                            eprintln!(
                                "Error: El índice debe ser un número entre 1 y {}.",
                                tasks.len()
                            );
                        }
                    } else {
                        eprintln!("Error: Por favor, introduce un número válido para la tarea.");
                    }
                } else {
                    println!("Uso: delete <número de la tarea>");
                }
            }
            _ => {
                eprintln!(
                    "Comando desconocido. Comandos disponibles: add, done, delete, rm"
                );
            }
        }
    } else {
        println!("Tareas Pendientes:");
        let mut pending_index = 1;
        for task in tasks.iter().filter(|task| task.status == TaskStatus::Pending) {
            println!("{}. {} {}", pending_index, task.status, task.description);
            pending_index += 1;
        }

        println!("\n---");

        println!("Tareas Completadas:");
        let mut completed_index = 1;
        for task in tasks.iter().filter(|task| task.status == TaskStatus::Completed) {
            println!("{}. {} {}", completed_index, task.status, task.description);
            completed_index += 1;
        }
    }
}