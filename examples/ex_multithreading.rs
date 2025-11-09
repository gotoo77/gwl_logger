mod common;
use common::make_logger;
use gwl_logger::Result;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

fn main() -> Result<()> {
    println!("\n=== Multi-threading Demo ===\n");

    // Création d’un logger thread-safe
    let logger = Arc::new(make_logger(
        "multithread",  // nom
        "debug",        // niveau par défaut
        "full",         // style complet
        "[]",           // délimiteur
        "%H:%M:%S%.3f", // horodatage millisecondes
        true,           // fichier /tmp/multithread.log
        false,          // pas de syslog
        "color",        // on active les couleurs console
    )?);

    logger.info("Démarrage de 4 workers");

    // Lancement des threads
    let mut handles = vec![];

    for worker_id in 1..=4 {
        let log = Arc::clone(&logger);

        let handle = thread::spawn(move || {
            log.info(&format!("Worker {} démarré", worker_id));

            for task in 1..=5 {
                log.debug(&format!("Worker {} - Tâche {}/5", worker_id, task));
                thread::sleep(Duration::from_millis(200 * worker_id as u64));

                if worker_id == 2 && task == 3 {
                    log.warn(&format!("Worker {} - Tâche {} lente!", worker_id, task));
                }

                log.trace(&format!("Worker {} - Tâche {} terminée", worker_id, task));
            }

            log.notice(&format!("Worker {} terminé", worker_id));
        });

        handles.push(handle);
    }

    // Attente de la fin de tous les threads
    for handle in handles {
        handle.join().unwrap();
    }

    logger.info("Tous les workers terminés");

    println!("\n✅ Logs thread-safe dans /tmp/multithread.log\n");
    Ok(())
}
