mod common;
use common::make_logger;
use gwl_logger::Result;

fn main() -> Result<()> {
    println!("\n=== Mode Sans Couleurs ===\n");

    // Logger sans couleurs (pour CI/CD, logs texte, etc.)
    let log = make_logger(
        "no_color_demo",
        "debug",
        "full",
        "[]",
        "%Y-%m-%d %H:%M:%S",
        true,       // fichier activé
        false,      // pas de syslog
        "no_color", //  désactive les couleurs console
    )?;

    println!("Mode 'no_color' activé — sortie sans codes ANSI\n");
    log.info("INFO: Application démarrée");
    log.debug("DEBUG: Configuration chargée");
    log.warn("WARN: Espace disque faible");
    log.error("ERROR: Connexion échouée");
    log.crit("CRIT: Situation critique");
    println!("\n✅ Logs sans couleurs affichés ci-dessus\n");

    Ok(())
}
