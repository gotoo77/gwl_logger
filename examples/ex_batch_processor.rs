mod common;
use common::make_logger;
use gwl_logger::Result;
use std::thread;
use std::time::Duration;

fn main() -> Result<()> {
    println!("\n=== Traitement Batch ===\n");

    // Création du logger avec make_logger()
    let log = make_logger(
        "batch_processor", // nom
        "debug",           // niveau par défaut
        "full",            // style complet
        "[]",              // délimiteur
        "%H:%M:%S",        // timestamp
        true,              // fichier /tmp/batch_processor.log
        false,             // pas de syslog
        "color",           // on active les couleurs console
    )?;

    log.info("Démarrage du traitement batch");
    log.debug("Chargement configuration depuis batch_config.json");

    // Simulation du traitement
    let total = 100;
    for i in 1..=total {
        if i % 20 == 0 {
            log.info(&format!("Progression: {}/{} ({}%)", i, total, i));
        }

        if i == 42 {
            log.warn("Enregistrement #42 mal formaté - ignoré");
        }

        if i == 75 {
            log.error("Erreur validation enregistrement #75");
        }

        log.trace(&format!("Traitement enregistrement #{}", i));
        thread::sleep(Duration::from_millis(50));
    }

    // Fin du batch
    log.info("Traitement terminé avec succès");
    log.notice(&format!(
        "Total traité: {} | Erreurs: 1 | Warnings: 1",
        total
    ));

    println!("\n✅ Terminé!\n");
    Ok(())
}
