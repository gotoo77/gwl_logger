mod common;
use common::make_logger;
use gwl_logger::Result;
use std::thread;
use std::time::Duration;

fn main() -> Result<()> {
    println!("\n=== 🌐 Simulation Serveur Web ===\n");

    // Logger de style "serveur web" (coloré + fichier)
    let log = make_logger(
        "webserver",             // nom
        "debug",                 // niveau minimal
        "full",                  // style complet
        "[]",                    // délimiteur
        "%Y-%m-%d %H:%M:%S%.3f", // format timestamp
        true,                    // log fichier (/tmp ou %TEMP%)
        false,                   // syslog désactivé
        "color",                 // on active les couleurs console
    )?;

    // Démarrage
    log.info("🚀 Serveur web démarré sur http://localhost:8080");
    log.debug("Configuration chargée depuis /etc/app/config.toml");
    thread::sleep(Duration::from_millis(500));

    // Requêtes normales
    log.info("GET /api/users - 200 OK - 45ms");
    log.debug("Cache hit pour /api/users");
    thread::sleep(Duration::from_millis(300));

    log.info("POST /api/login - 200 OK - 123ms");
    log.notice("Nouvelle connexion utilisateur: alice@example.com");
    thread::sleep(Duration::from_millis(400));

    // Avertissements
    log.warn("GET /api/products - 200 OK - 2456ms (lent!)");
    log.warn("Pool de connexions DB à 85% de capacité");
    thread::sleep(Duration::from_millis(300));

    // Erreurs
    log.error("POST /api/payment - 500 Internal Server Error");
    log.error("Échec connexion à payment-gateway.example.com");
    thread::sleep(Duration::from_millis(500));

    // Erreurs critiques
    log.crit("Mémoire disponible < 100MB");
    log.crit("Impossible de créer nouveau worker thread");
    thread::sleep(Duration::from_millis(300));

    // Alertes
    log.alert("Circuit breaker OPEN pour service externe");
    log.alert("Taux d'erreur > 50% sur les 5 dernières minutes");
    thread::sleep(Duration::from_millis(500));

    // Debug & Trace détaillés
    log.debug("Headers: {User-Agent: Mozilla/5.0, Accept: application/json}");
    log.trace("SQL Query: SELECT * FROM users WHERE id = $1");
    log.trace("Response body: {\"status\":\"ok\",\"data\":[...]}");

    println!("\n=== ✅ Simulation terminée ===");
    println!("📝 Logs écrits dans /tmp/webserver.log (ou %TEMP%/webserver.log sous Windows)\n");

    Ok(())
}
