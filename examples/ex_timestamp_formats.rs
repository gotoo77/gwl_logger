mod common;
use common::make_logger;
use gwl_logger::Result;

fn main() -> Result<()> {
    println!("\n=== 🕰️ Tests des formats de timestamp ===\n");

    // Liste des formats à tester : (pattern chrono, description)
    let formats = [
        ("%Y-%m-%d %H:%M:%S%.3f", "Complet avec millisecondes"),
        ("%H:%M:%S", "Heure uniquement"),
        ("%Y-%m-%dT%H:%M:%S%z", "Format ISO 8601 (avec timezone)"),
        ("%y%m%d_%H%M%S", "Format compact"),
        ("%d/%m/%Y %H:%M:%S", "Format date française"),
    ];

    for (fmt, desc) in formats {
        println!("Format: {fmt}");
        println!("Description: {desc}");

        // --- Création rapide d’un logger via make_logger() ---
        let log = make_logger(
            "timestamp_formats", // nom
            "debug",             // niveau de log
            "short",             // style abrégé
            "[]",                // délimiteur
            fmt,                 // format chrono
            false,               // pas de fichier
            false,               // pas de syslog
            "color",             // on active les couleurs console
        )?;

        log.info(&format!("Exemple horodaté ({desc})"));
        log.debug("Message DEBUG pour test visuel");
        log.warn("Message WARN pour contraste");

        println!(); // ligne vide entre les tests
    }

    println!("✅ Fin du test : tous les formats affichés.\n");
    println!(
        "ℹ️ Voir https://docs.rs/chrono/latest/chrono/format/strftime/ \
        pour la liste complète des tokens chrono."
    );

    Ok(())
}
