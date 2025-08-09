// Manage todo lists in Rust

use std::fs::{File, OpenOptions};
use std::io::{self, BufReader, Write};
use chrono::{DateTime, Utc, Duration, NaiveDate, Local};
use std::collections::BTreeMap;
use serde::{Serialize, Deserialize};
use clap::{Parser, Subcommand};

#[derive(Debug, PartialEq, Clone, Copy, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
struct Task {
    description: String,
    status: TaskStatus,
    created_at: DateTime<Utc>,
    completed_at: Option<DateTime<Utc>>,
    labels: Vec<String>,
}

impl Task {
    fn new(description: String, labels: Vec<String>) -> Self {
        Task {
            description,
            status: TaskStatus::Pending,
            created_at: Utc::now(),
            completed_at: None,
            labels,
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

fn load_tasks() -> io::Result<Vec<Task>> {
    let file = File::open("tasks.json")?;
    let reader = BufReader::new(file);
    let tasks: Vec<Task> = serde_json::from_reader(reader)?;
    Ok(tasks)
}

fn save_tasks(tasks: &Vec<Task>) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .truncate(true)
        .create(true)
        .open("tasks.json")?;
    
    let json_string = serde_json::to_string_pretty(tasks)?;
    file.write_all(json_string.as_bytes())?;

    Ok(())
}

fn display_tasks(tasks: &Vec<Task>, history_duration: Duration, filter_label: Option<&str>) {
    println!("Tareas Pendientes:");
    let local_timezone = Local::now().timezone();

    let mut pending_tasks: Vec<&Task> = tasks
        .iter()
        .filter(|task| task.status == TaskStatus::Pending)
        .filter(|task| {
            if let Some(label) = filter_label {
                task.labels.iter().any(|l| l == label)
            } else {
                true
            }
        })
        .collect();

    let priority_order = ["p-alta", "p-media", "p-baja"];

    pending_tasks.sort_by(|a, b| {
        let get_priority_index = |task: &&Task| -> usize {
            if let Some(label) = task.labels.iter().find(|l| priority_order.contains(&l.as_str())) {
                priority_order.iter().position(|&p| p == label.as_str()).unwrap_or(99)
            } else {
                priority_order.iter().position(|&p| p == "p-media").unwrap_or(99)
            }
        };

        let a_index = get_priority_index(a);
        let b_index = get_priority_index(b);

        a_index.cmp(&b_index)
    });

    let mut pending_index = 1;
    for task in pending_tasks {
        let local_created_at = task.created_at.with_timezone(&local_timezone);
        let labels_str = if !task.labels.is_empty() {
            format!(" [{}]", task.labels.join(", "))
        } else {
            String::new()
        };

        println!(
            "{}. {} {} (Creada: {}{})",
            pending_index,
            task.status,
            task.description,
            local_created_at.format("%Y-%m-%d %H:%M").to_string(),
            labels_str
        );
        pending_index += 1;
    }

    println!("\n---\n");

    println!("Tareas Completadas:");
    let now_naive_date = Local::now().date_naive();
    let earliest_date_naive = now_naive_date - history_duration;

    let mut completed_tasks_by_date: BTreeMap<NaiveDate, Vec<&Task>> = BTreeMap::new();
    
    let filtered_completed_tasks: Vec<_> = tasks
        .iter()
        .filter(|task| task.status == TaskStatus::Completed)
        .filter(|task| {
            if let Some(label) = filter_label {
                task.labels.iter().any(|l| l == label)
            } else {
                true
            }
        })
        .collect();

    for task in filtered_completed_tasks {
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
                let labels_str = if !task.labels.is_empty() {
                    format!(" [{}]", task.labels.join(", "))
                } else {
                    String::new()
                };
                let duration_str = if let Some(duration) = task.duration() {
                    let total_minutes = duration.num_seconds() / 60;
                    let hours = total_minutes / 60;
                    let minutes = total_minutes % 60;
                    let seconds = duration.num_seconds() % 60;
                    format!(" (Duración: {}h {}m {}s)", hours, minutes, seconds)
                } else {
                    "".to_string()
                };
                println!("{}. {} {}{}{}", completed_index, task.status, task.description, labels_str, duration_str);
                completed_index += 1;
            }
        }
    }
}

// ---------------------------
// CLAP
// ---------------------------

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[arg(short, long, help = "Muestra solo las tareas que tienen una etiqueta específica.")]
    filter: Option<String>,
    #[arg(short, long, help = "Filtra las tareas completadas por duración (días, semanas, meses). Ejemplo: '7d'")]
    duration: Option<String>,
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Agrega una nueva tarea.
    Add {
        #[arg(help = "Descripción de la tarea.")]
        description: Vec<String>,
        #[arg(short, long, help = "Asigna una o más etiquetas a la tarea.")]
        label: Vec<String>,
    },
    /// Marca una tarea pendiente como completada.
    Done {
        #[arg(help = "Número de la tarea a completar.")]
        number: usize,
    },
    /// Elimina una tarea de la lista. (CUIDADO: no se puede deshacer)
    Delete {
        #[arg(help = "Número de la tarea a eliminar.")]
        number: usize,
    },
    /// Elimina una tarea de la lista. (CUIDADO: no se puede deshacer)
    Rm {
        #[arg(help = "Número de la tarea a eliminar.")]
        number: usize,
    },
    /// Establece la prioridad de una tarea pendiente. Prioridades: alta, media, baja.
    SetPriority {
        #[arg(help = "Número de la tarea a modificar.")]
        number: usize,
        #[arg(help = "La nueva prioridad para la tarea (alta, media, baja).")]
        priority: String,
    },
}

fn main() {
    let cli = Cli::parse();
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
    
    let history_duration = if let Some(d) = &cli.duration {
        if let Ok(num) = d[..d.len()-1].parse::<i64>() {
            let unit_char = d.chars().last().unwrap_or('d');
            match unit_char {
                'd' => Duration::days(num),
                'w' => Duration::weeks(num),
                'm' => Duration::days(num * 30),
                _ => {
                    eprintln!("Error: Unidad de duración no válida. Use 'd', 'w', o 'm'.");
                    Duration::days(1)
                }
            }
        } else {
            eprintln!("Error: Formato de duración no válido. Use un número seguido de 'd', 'w', o 'm'.");
            Duration::days(1)
        }
    } else {
        Duration::days(1)
    };

    let filter_label = cli.filter.as_deref();

    match &cli.command {
        Some(Commands::Add { description, label }) => {
            let new_task_description = description.join(" ");
            let new_task = Task::new(new_task_description, label.clone());
            tasks.push(new_task);
            if let Err(e) = save_tasks(&tasks) {
                eprintln!("Error al guardar la tarea: {}", e);
            }
        }
        Some(Commands::Done { number }) => {
            let pending_tasks: Vec<_> = tasks.iter().filter(|t| t.status == TaskStatus::Pending).collect();
            if *number > 0 && *number <= pending_tasks.len() {
                let original_index = tasks.iter().position(|t| t == pending_tasks[*number - 1]).unwrap();
                if let Some(task) = tasks.get_mut(original_index) {
                    task.status = TaskStatus::Completed;
                    task.completed_at = Some(Utc::now());
                    if let Err(e) = save_tasks(&tasks) {
                        eprintln!("Error al guardar la tarea: {}", e);
                    }
                }
            } else {
                eprintln!("Error: El índice debe ser un número entre 1 y {}.", pending_tasks.len());
            }
        }
        Some(Commands::Delete { number }) | Some(Commands::Rm { number }) => {
            if *number > 0 && *number <= tasks.len() {
                tasks.remove(*number - 1);
                println!("Tarea {} eliminada.", number);
                if let Err(e) = save_tasks(&tasks) {
                    eprintln!("Error al guardar las tareas: {}", e);
                }
            } else {
                eprintln!("Error: El índice debe ser un número entre 1 y {}.", tasks.len());
            }
        }
        Some(Commands::SetPriority { number, priority }) => {
            let pending_tasks: Vec<_> = tasks.iter().filter(|t| t.status == TaskStatus::Pending).collect();
            if *number > 0 && *number <= pending_tasks.len() {
                let original_index = tasks.iter().position(|t| t == pending_tasks[*number - 1]).unwrap();
                
                let priority_label = match priority.as_str() {
                    "alta" => "p-alta".to_string(),
                    "media" => "p-media".to_string(),
                    "baja" => "p-baja".to_string(),
                    _ => {
                        eprintln!("Error: Prioridad no válida. Las opciones son: alta, media, baja.");
                        return;
                    }
                };

                if let Some(task) = tasks.get_mut(original_index) {
                    task.labels.retain(|l| !l.starts_with("p-"));
                    task.labels.push(priority_label);
                    println!("Prioridad de la tarea {} actualizada a: {}", number, priority);
                    if let Err(e) = save_tasks(&tasks) {
                        eprintln!("Error al guardar la tarea: {}", e);
                    }
                }
            } else {
                eprintln!("Error: El índice debe ser un número entre 1 y {}.", pending_tasks.len());
            }
        }
        None => {
            display_tasks(&tasks, history_duration, filter_label);
        }
    }
}
