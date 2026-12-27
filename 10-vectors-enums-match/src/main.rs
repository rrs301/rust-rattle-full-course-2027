// Chapter 10: Vectors, enums and pattern matching
//
// A list of tasks of different kinds, each handled in its own way.
//
// Run it: cargo run
//
// Practice: Add a new variant named AlertTask(u8, String) to the Task enum representing an
// alert level and description, push an AlertTask to the queue in main, and update the match
// expression in process_task to handle it.

// An enum is one of several kinds. Each kind can carry its own data.
enum Task {
    EmailTask(String, String),
    FileTask(String, usize),
    LogTask(i32, String),
}

// &Task borrows the task, so the list keeps it.
fn process_task(task: &Task) {
    // match must handle every kind. Forget one, and the program does not compile.
    match task {
        Task::EmailTask(recipient, subject) => {
            println!("Sending email to {} with subject: {}", recipient, subject);
        }
        Task::FileTask(path, size) => {
            println!("Processing file {} ({} bytes)", path, size);
        }
        Task::LogTask(level, message) => {
            println!("Log [level {}]: {}", level, message);
        }
    }
}

fn main() {
    // A Vec is a list that can grow. Rust learns the type from the first push.
    let mut tasks = Vec::new();

    tasks.push(Task::EmailTask(
        String::from("alice@example.com"),
        String::from("Welcome"),
    ));
    tasks.push(Task::FileTask(
        String::from("/var/data/report.csv"),
        1024,
    ));
    tasks.push(Task::LogTask(
        2,
        String::from("Service started successfully"),
    ));

    // "if let" is a short match, for when only one kind matters. "_" skips the subject.
    if let Task::EmailTask(recipient, _) = &tasks[0] {
        println!("First task is an email to: {}", recipient);
    }
    // &tasks borrows the list, so it can still be used after the loop.
    for task in &tasks {
        process_task(task);
    }
}
