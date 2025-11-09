mod common;
use common::make_logger;
use gwl_logger::Result;

fn main() -> Result<()> {
    println!("\n=== 🧱 Test: level_style (full vs short) ===\n");

    // Style complet
    let log_full = make_logger(
        "style_full", // nom
        "debug",      // niveau par défaut
        "full",       // style complet (EMERG, ALERT, INFO…)
        "[]",         // délimiteur
        "%H:%M:%S",   // horodatage
        false,        // pas de fichier
        false,        // pas de syslog
        "color",      // on active les couleurs console
    )?;

    println!("Style complet :");
    log_full.info("Serveur initialisé");
    log_full.debug("Configuration chargée");
    log_full.error("Connexion refusée");
    println!();

    // Style abrégé
    let log_short = make_logger(
        "style_short",
        "debug",
        "short", // style abrégé (INF, DBG, ERR…)
        "[]",
        "%H:%M:%S",
        false,
        false,
        "color", // on active les couleurs console
    )?;

    println!("Style abrégé :");
    log_short.info("Serveur initialisé");
    log_short.debug("Configuration chargée");
    log_short.error("Connexion refusée");

    println!("\n✅ Fin du test level_style.\n");
    Ok(())
}
