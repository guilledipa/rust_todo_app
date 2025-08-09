// Manage todo lists in Rust

use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};

#[derive(Debug)]
enum TaskStatus {
    Pending,
    Completed,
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

    fn complete(&mut self) {
        self.status = TaskStatus::Completed;
    }
}

// Nueva función para cargar las tareas desde un archivo.
fn load_tasks() -> io::Result<Vec<Task>> {
    // Intentamos abrir el archivo "tasks.txt".
    // El metodo 'open' devuelve un 'Result' que puede ser 'Ok' o 'Err'.
    // El operador '?' es un atajo para el manejo de errores.
    // Si 'open' falla, '?' devuelve el error inmediatamente.
    let file = File::open("tasks.txt")?;

    let reader = BufReader::new(file);
    let mut tasks = Vec::new();

    // Iteramos sobre las líneas del archivo.
    for line in reader.lines() {
        // 'line' también es un 'Result'.
        let description = line?;
        // Creamos una nueva tarea y la añadimos al vector.
        tasks.push(Task::new(description));
    }

    Ok(tasks)
}


// Nueva función para guardar las tareas en un archivo.
fn save_tasks(tasks: &Vec<Task>) -> io::Result<()> {
    // Abrimos el archivo en modo de escritura, truncando el contenido anterior.
    let mut file = File::create("tasks.txt")?;

    // Iteramos sobre las tareas.
    for task in tasks {
        // Escribimos la descripción de la tarea seguida de un salto de línea.
        // 'write_all' también devuelve un 'Result'.
        file.write_all(task.description.as_bytes())?;
        file.write_all(b"\n")?;
    }

    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let mut tasks = match load_tasks() {
        Ok(loaded_tasks) => loaded_tasks,
        Err(e) => {
            eprintln!("No se pudo cargar el archivo de tareas. Creando una nueva lista. Error: {}", e);
            Vec::new()
        }
    };

    if args.len() > 1 {
        let new_task_description = args[1..].join(" ");
        let new_task = Task::new(new_task_description);
        tasks.push(new_task);

        if let Err(e) = save_tasks(&tasks) {
            eprintln!("Error al guardar las tareas: {}", e);
        }
    } else {
        println!("Lista de Tareas:");
        for (index, task) in tasks.iter().enumerate() {
            println!("{}. {:?}", index + 1, task);
        }
    }
}
