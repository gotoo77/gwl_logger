mod common;
use common::make_logger;
use gwl_logger::Result;
use gwl_logger::*; // importe les macros et les structures

fn main() -> Result<()> {
    println!("\n=== Test des macros ergonomiques ===\n");

    // Logger console seul (coloré, sans fichier)
    let log = make_logger(
        "macro_example",     // nom
        "trace",             // niveau minimal
        "full",              // style
        "[]",                // délimiteur
        "%Y-%m-%d %H:%M:%S", // horodatage
        false,               // pas de fichier
        false,               // pas de syslog
        "color",             // on active les couleurs console
    )?;

    // --- Exemple de base ---
    log.info("Message classique via méthode directe");
    gwl_info!(log, "Message via macro: port {}", 8080);

    // --- Variables dynamiques ---
    let user = "Alice";
    let request_id = 12345;
    let duration_ms = 250;

    gwl_debug!(log, "Configuration chargée: {} fichiers", 42);
    gwl_warn!(log, "Mémoire à {}% - {} MB restants", 85, 512);
    gwl_error!(
        log,
        "Échec de connexion à {} après {} tentatives",
        "db.example.com",
        3
    );

    gwl_info!(
        log,
        "Requête #{} de {} complétée en {} ms",
        request_id,
        user,
        duration_ms
    );

    // --- Tous les niveaux ---
    gwl_emerg!(log, "Système critique - arrêt immédiat requis !");
    gwl_alert!(log, "Base de données inaccessible");
    gwl_crit!(log, "Espace disque critique: {:.1} GB restants", 0.5);
    gwl_notice!(log, "Nouvelle version {} disponible", "v2.0.0");
    gwl_trace!(
        log,
        "Fonction process_request() appelée avec args: {:?}",
        vec![1, 2, 3]
    );

    println!("\n✅ Fin du test des macros ergonomiques\n");
    Ok(())
}
