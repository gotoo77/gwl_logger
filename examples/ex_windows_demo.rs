mod common;
use common::make_logger;
use gwl_logger::Result;
use std::{fs, path::Path, thread, time::Duration};

fn main() -> Result<()> {
    println!("\n=== Démonstration GWL Logger (Windows/Linux) ===\n");

    // Détermination du chemin de log selon la plateforme
    #[cfg(windows)]
    let log_path: &str = "C:\\Temp\\gwl_logger.log";
    #[cfg(unix)]
    let log_path = "/tmp/gwl_logger.log";

    // Création du dossier parent si nécessaire
    let log_dir = Path::new(log_path).parent().unwrap();
    if !log_dir.exists() {
        match fs::create_dir_all(log_dir) {
            Ok(_) => println!("📁 Dossier créé : {}", log_dir.display()),
            Err(e) => eprintln!(
                "⚠️  Impossible de créer le dossier {} : {}",
                log_dir.display(),
                e
            ),
        }
    }

    // Initialisation via helper `make_logger`
    let log = make_logger(
        "windows_demo",      // nom du logger
        "debug",             // niveau minimal
        "short",             // style abrégé
        "[]",                // délimiteur
        "%Y-%m-%d %H:%M:%S", // format horodatage
        true,                // fichier log activé
        true,                // syslog (ignoré sous Windows)
        "color",             // on active les couleurs console
    )?;

    // Détection de plateforme
    #[cfg(windows)]
    println!("Plateforme détectée : Windows");
    #[cfg(unix)]
    println!("Plateforme détectée : Unix/Linux");

    println!("\n🧾 Exemple de logs :\n");

    // Tableau des niveaux à tester
    let log_samples: &[(&str, fn(&gwl_logger::Logger, &str), &str)] = &[
        (
            "EMERG",
            gwl_logger::Logger::emerg,
            "🔥 Panique système — arrêt immédiat !",
        ),
        (
            "ALERT",
            gwl_logger::Logger::alert,
            "🚨 Base de données inaccessible — intervention requise !",
        ),
        (
            "CRIT",
            gwl_logger::Logger::crit,
            "❗ Ressources critiques — disque plein !",
        ),
        (
            "ERROR",
            gwl_logger::Logger::error,
            "💥 Échec de connexion au service distant",
        ),
        (
            "WARN",
            gwl_logger::Logger::warn,
            "⚠️  Latence réseau supérieure à 500ms",
        ),
        (
            "NOTICE",
            gwl_logger::Logger::notice,
            "ℹ️  Nouvelle version détectée (v2.1.3)",
        ),
        ("INFO", gwl_logger::Logger::info, "✅ Application démarrée"),
        (
            "DEBUG",
            gwl_logger::Logger::debug,
            "🐞 Variable user_count = 42",
        ),
        (
            "TRACE",
            gwl_logger::Logger::trace,
            "🔍 Entrée dans handle_request(user_id=123)",
        ),
    ];

    // Boucle d'affichage progressive
    for (level, func, msg) in log_samples {
        println!("➡️  Test niveau {:<7}: {}", level, msg);
        func(&log, msg);
        thread::sleep(Duration::from_millis(150));
    }

    println!("\n📊 Fin de la démonstration des niveaux de log.\n");

    // 🔎 Vérification du fichier log
    match fs::metadata(log_path) {
        Ok(meta) => println!(
            "📄 Fichier log : {} (taille: {} octets)",
            log_path,
            meta.len()
        ),
        Err(_) => println!("⚠️  Fichier log introuvable — fallback console uniquement."),
    }

    // 💡 Informations spécifiques à l’OS
    #[cfg(windows)]
    {
        println!("\n💡 Sous Windows :");
        println!("  - Syslog ignoré (pas de support natif)");
        println!("  - Fichier de logs : {}", log_path);
        println!("  - 📘 Future évolution : support du Windows Event Log");
    }

    #[cfg(unix)]
    {
        println!("\n💡 Sous Unix/Linux :");
        println!("  - Syslog activé");
        println!("  - Fichier de logs : {}", log_path);
    }

    println!("\n✅ Démo terminée avec succès !\n");
    Ok(())
}
