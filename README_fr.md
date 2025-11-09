# 🦜 GWL Logger — “Gotoo Winston-Like Logger” pour Rust

[🇬🇧 English version → README.md](README.md)

Un logger Rust simple, élégant et inspiré de **Winston.js**,  
pensé pour des sorties console lisibles, une config JSON flexible  
et une compatibilité totale Linux / Windows.

---

## ✨ Fonctionnalités

- 🎯 **9 niveaux syslog compatibles**  
  `EMERG, ALERT, CRIT, ERROR, WARN, NOTICE, INFO, DEBUG, TRACE`
- 🧩 **Sorties multiples** : console, fichier, syslog  
- 🎨 **Affichage coloré** automatique (détection TTY)
- ⚙️ **Configuration JSON**  
  chargée depuis un fichier ou la variable d’environnement `GWL_LOGGER_CONFIG`
- 🧵 **Thread-safe** via `Arc<Mutex>`
- 🧪 **18 tests unitaires** réussis
- 🧰 **Menu de dev interactif** en Python (`devmenu.py`)

---

## 🚀 Exemple d’utilisation

```rust
use gwl_logger::Logger;

fn main() {
    let log = Logger::init_auto(None);
    log.info("Application démarrée !");
    log.debug("Mode débogage actif.");
    log.error("Erreur simulée !");
}
```

### Exemple de configuration (`gwl_logger_conf.json`)
```json
{
  "default_level": "info",
  "console": { "enabled": true, "level": "debug" },
  "file": { "enabled": true, "level": "debug", "path": "/tmp/myapp.log" },
  "syslog": { "enabled": false }
}
```

Sortie :
```
[2025-11-08 14:30:25] [INFO] Application démarrée !
[2025-11-08 14:30:25] [DEBUG] Mode débogage actif.
```

---

## 🧮 Menu de développement (Python)

```bash
python devmenu.py
```

- Navigation fluide avec **↑ ↓ ← →** ou touches rapides  
- Exécute facilement build, tests, examples, formatage, doc...  
- Fonctionne aussi sous **Windows PowerShell** ✅

---

## 🧪 Tests

```
✅ 18 tests réussis
├── test_level.rs         (parsing & ordre)
├── test_config.rs        (JSON)
└── test_integration.rs   (comportement complet)
```

Couverture :  
✔ Parsing et filtres  
✔ Écriture console/fichier  
⚠ Syslog testé uniquement sous Unix

---

## 🧭 Roadmap

| Version | Objectif principal | État |
|----------|--------------------|-------|
| **v0.2.0** | Builder pattern, gestion d’erreurs, macros | 🔧 En cours |
| **v0.3.0** | Structured logging, logger global | 🧩 Prévu |
| **v1.0.0** | Rotation fichiers, async, publication crates.io | 🚀 À venir |

---

## 📜 Licence

MIT © 2025 — Gotoo-chan  
Projet libre et open-source, contributions bienvenues 💚
