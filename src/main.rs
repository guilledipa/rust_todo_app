// Manage todo lists in Rust

use std::env;
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use chrono::{DateTime, Utc, Duration, NaiveDate, Local};
use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Clone, Copy)]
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

#[derive(Debug, Clone)]
struct Task {
    description: String,
    status: TaskStatus,
    created_at: DateTime<Utc>,
    completed_at: Option<DateTime<Utc>>,
}

impl Task {
    fn new(description: String) -> Self {
        Task {
            description,
            status: TaskStatus::Pending,
            created_at: Utc::now(),
            completed_at: None,
        }
    }

    fn duration(&self) -> Option<Duration> {
        if let (TaskStatus::Completed, Some(completed_at)) = (self.status, self.completed_at) {
            Some(completed_at.signed_duration_since(self.created_at))
        } else {
            None
        }
    }
}

fn parse_task(line: &str) -> Option<Task> {
    let parts: Vec<&str> = line.splitn(4, ',').collect();
    if parts.len() < 3 {
        return None;
    }

    let status = match parts[0].trim() {
        "[ ]" => TaskStatus::Pending,
        "[x]" => TaskStatus::Completed,
        _ => return None,
    };

    let description = parts[1].trim().to_string();
    let created_at = DateTime::parse_from_rfc3339(parts[2].trim()).ok()?.with_timezone(&Utc);

    let completed_at = if status == TaskStatus::Completed && parts.len() > 3 {
        DateTime::parse_from_rfc3339(parts[3].trim()).ok().map(|dt| dt.with_timezone(&Utc))
    } else {
        None
    };

    Some(Task {
        description,
        status,
        created_at,
        completed_at,
    })
}

fn load_tasks() -> io::Result<Vec<Task>> {
    let file = File::open("tasks.csv")?;
    let reader = BufReader::new(file);
    let mut tasks = Vec::new();

    for line in reader.lines() {
        let line = line?;
        if let Some(task) = parse_task(&line) {
            tasks.push(task);
        }
    }

    Ok(tasks)
}

fn save_tasks(tasks: &Vec<Task>) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .truncate(true)
        .create(true)
        .open("tasks.csv")?;

    for task in tasks {
        let line = if let Some(completed_at) = task.completed_at {
            format!("{},{},{},{}\n", task.status, task.description, task.created_at.to_rfc3339(), completed_at.to_rfc3339())
        } else {
            format!("{},{},{}\n", task.status, task.description, task.created_at.to_rfc3339())
        };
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

    let mut command: Option<&str> = None;
    let mut command_args: Vec<&str> = Vec::new();
    let mut history_duration = Duration::days(1);

    for arg in args.iter().skip(1) {
        if let Some(number_part) = arg.get(..arg.len() - 1) {
            if let Ok(num) = number_part.parse::<i64>() {
                let unit_char = arg.chars().last().unwrap_or('d');
                match unit_char {
                    'd' => history_duration = Duration::days(num),
                    'w' => history_duration = Duration::weeks(num),
                    'm' => history_duration = Duration::days(num * 30),
                    _ => {
                        command_args.push(arg.as_str());
                    }
                }
            } else {
                command_args.push(arg.as_str());
            }
        } else {
            match arg.as_str() {
                "add" | "done" | "delete" | "rm" => {
                    command = Some(arg.as_str());
                }
                _ => {
                    command_args.push(arg.as_str());
                }
            }
        }
    }

    match command {
        Some("add") => {
            if command_args.len() > 0 {
                let new_task_description = command_args.join(" ");
                let new_task = Task::new(new_task_description);
                tasks.push(new_task);
                if let Err(e) = save_tasks(&tasks) {
                    eprintln!("Error al guardar la tarea: {}", e);
                }
            } else {
                println!("Uso: add <descripción de la tarea>");
            }
        }
        Some("done") => {
            if command_args.len() > 0 {
                if let Ok(task_index) = command_args[0].parse::<usize>() {
                    if task_index > 0 && task_index <= tasks.len() {
                        if let Some(task) = tasks.get_mut(task_index - 1) {
                            task.status = TaskStatus::Completed;
                            task.completed_at = Some(Utc::now());
                            if let Err(e) = save_tasks(&tasks) {
                                eprintln!("Error al guardar la tarea: {}", e);
                            }
                        }
                    } else {
                        eprintln!("Error: El índice debe ser un número entre 1 y {}.", tasks.len());
                    }
                } else {
                    eprintln!("Error: Por favor, introduce un número válido para la tarea.");
                }
            } else {
                println!("Uso: done <número de la tarea>");
            }
        }
        Some("delete") | Some("rm") => {
            if command_args.len() > 0 {
                if let Ok(task_index) = command_args[0].parse::<usize>() {
                    if task_index > 0 && task_index <= tasks.len() {
                        tasks.remove(task_index - 1);
                        println!("Tarea {} eliminada.", task_index);
                        if let Err(e) = save_tasks(&tasks) {
                            eprintln!("Error al guardar las tareas: {}", e);
                        }
                    } else {
                        eprintln!("Error: El índice debe ser un número entre 1 y {}.", tasks.len());
                    }
                } else {
                    eprintln!("Error: Por favor, introduce un número válido para la tarea.");
                }
            } else {
                println!("Uso: delete <número de la tarea>");
            }
        }
        _ => {
            display_tasks(&tasks, history_duration);
        }
    }
}

fn display_tasks(tasks: &Vec<Task>, history_duration: Duration) {
    println!("Tareas Pendientes:");
    let local_timezone = Local::now().timezone();
    let mut pending_index = 1;
    for task in tasks.iter().filter(|task| task.status == TaskStatus::Pending) {
        let local_created_at = task.created_at.with_timezone(&local_timezone);
        println!(
            "{}. {} {} (Creada: {})",
            pending_index,
            task.status,
            task.description,
            local_created_at.format("%Y-%m-%d %H:%M").to_string()
        );
        pending_index += 1;
    }

    println!("\n---\n");

    println!("Tareas Completadas:");
    let now_naive_date = Local::now().date_naive();
    let earliest_date_naive = now_naive_date - history_duration;

    let mut completed_tasks_by_date: BTreeMap<NaiveDate, Vec<&Task>> = BTreeMap::new();
    
    for task in tasks.iter().filter(|task| task.status == TaskStatus::Completed) {
        if let Some(completed_at) = task.completed_at {
            if completed_at.with_timezone(&Local).date_naive() >= earliest_date_naive {
                let completed_date = completed_at.with_timezone(&Local).date_naive();
                completed_tasks_by_date.entry(completed_date).or_default().push(task);
            }
        }
    }

    if completed_tasks_by_date.is_empty() {
        println!("No hay tareas completadas en el periodo de tiempo especificado.");
    } else {
        for (date, daily_tasks) in completed_tasks_by_date.iter().rev() {
            println!("\nFecha: {}", date);
            let mut completed_index = 1;
            for task in daily_tasks {
                let duration_str = if let Some(duration) = task.duration() {
                    let total_minutes = duration.num_seconds() / 60;
                    let hours = total_minutes / 60;
                    let minutes = total_minutes % 60;
                    let seconds = duration.num_seconds() % 60;
                    format!(" (Duración: {}h {}m {}s)", hours, minutes, seconds)
                } else {
                    "".to_string()
                };
                println!("{}. {} {}{}", completed_index, task.status, task.description, duration_str);
                completed_index += 1;
            }
        }
    }
}
