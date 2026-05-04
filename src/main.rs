use std::{sync::mpsc, thread, time::Duration};

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(|| {
        for log in rx {
            println!("[DISK IO] Saving to file: {}", log);
            thread::sleep(Duration::from_millis(500));
        }
    });

    for i in 1..=5 {
        println!("App: processing trasaction #{}...", i);
        tx.send(format!("Transaction #{} successful", i)).unwrap();
        thread::sleep(Duration::from_millis(100));
    }

    println!("App: All transactions submitted!")
}
