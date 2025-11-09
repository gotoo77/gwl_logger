mod common;
use common::make_logger;
use gwl_logger::Result;

fn main() -> Result<()> {
    println!("\n=== Test: level_delimiter ([], {{}}, ()) ===\n");

    // --- Crochets [] ---
    let log_square = make_logger(
        "delimiter_square", // nom du logger
        "debug",            // niveau par défaut
        "short",            // style abrégé
        "[]",               // délimiteur
        "%H:%M:%S",         // format d'horodatage
        false,              // pas de fichier
        false,              // pas de syslog
        "color",            // on active les couleurs console
    )?;

    println!("Délimiteur [] :");
    log_square.info("Initialisation terminée");
    log_square.debug("Variable x = 42");
    log_square.warn("Connexion lente détectée");
    println!();

    // --- Accolades {} ---
    let log_curly = make_logger(
        "delimiter_curly",
        "debug",
        "short",
        "{}",
        "%H:%M:%S",
        false,
        false,
        "color", // on active les couleurs console
    )?;

    println!("Délimiteur {{}} :");
    log_curly.info("Initialisation terminée");
    log_curly.debug("Variable x = 42");
    log_curly.warn("Connexion lente détectée");
    println!();

    // --- Parenthèses () ---
    let log_paren = make_logger(
        "delimiter_paren",
        "debug",
        "short",
        "()",
        "%H:%M:%S",
        false,
        false,
        "color", // on active les couleurs console
    )?;

    println!("Délimiteur () :");
    log_paren.info("Initialisation terminée");
    log_paren.debug("Variable x = 42");
    log_paren.warn("Connexion lente détectée");

    println!("\n✅ Fin du test level_delimiter.\n");
    Ok(())
}
