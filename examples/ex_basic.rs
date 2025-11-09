mod common;
use common::make_logger;
use gwl_logger::Result;

fn main() -> Result<()> {
    println!("\n=== 🦀 GWL Logger - Exemple Basique ===\n");

    // Création du logger via la fonction commune
    let log = make_logger(
        "ex_basic",          // nom du logger
        "trace",             // niveau par défaut
        "full",              // style complet des niveaux
        "[]",                // délimiteur autour du niveau
        "%Y-%m-%d %H:%M:%S", // format d’horodatage
        true,                // activer fichier /tmp/ex_basic.log
        false,               // désactiver syslog
        "color",             // on active les couleurs console
    )?;

    println!("Démonstration de tous les niveaux de log :\n");

    // Logs critiques (syslog 0–2)
    log.emerg("🔥 EMERG: Panique système - arrêt imminent!");
    log.alert("🚨 ALERT: Base de données inaccessible - intervention requise");
    log.crit("❗ CRIT: Mémoire critique - 98% utilisée");

    // Logs d’erreur (syslog 3)
    log.error("💥 ERROR: Échec connexion au serveur Redis");
    log.error("💥 ERROR: Timeout requête API externe après 30s");

    // Avertissements (syslog 4)
    log.warn("⚠️  WARN: Pool de connexions presque plein (45/50)");
    log.warn("⚠️  WARN: Requête lente détectée: 2.5s");

    // Informations normales (syslog 5–6)
    log.notice("ℹ️  NOTICE: Nouveau déploiement v2.1.0 détecté");
    log.info("✅ INFO: Application démarrée avec succès");
    log.info("✅ INFO: 42 utilisateurs connectés");

    // Debug et 🔍 Trace (syslog 7–8)
    log.debug("🐞 DEBUG: Variable user_count = 42");
    log.debug("🐞 DEBUG: Configuration chargée depuis /etc/app/config.toml");
    log.trace("🔍 TRACE: Entrée fonction process_request()");
    log.trace("🔍 TRACE: SQL Query: SELECT * FROM users WHERE id = 123");

    println!("\n✅ Terminé !");
    println!("📝 Logs console (colorés) + fichier /tmp/ex_basic.log\n");

    Ok(())
}
