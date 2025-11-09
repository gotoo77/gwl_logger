# 🦀 GWL Logger — “Gotoo Winston-Like Logger” for Rust

[🇫🇷 Version française → README_fr.md](README_fr.md)

A lightweight yet powerful multi-target logger for Rust, inspired by **Winston.js**.  
Designed for clean console output, JSON configuration, and full cross-platform support.

---

## ✨ Features

- 🎯 **9 syslog-compatible levels**  
  `EMERG, ALERT, CRIT, ERROR, WARN, NOTICE, INFO, DEBUG, TRACE`
- 🧩 **Multiple outputs** — console, file, syslog
- 🎨 **Colorized console output**
- ⚙️ **JSON configuration** (auto-loaded from env or system paths)
- 🧵 **Thread-safe** (`Arc<Mutex>`)
- 🧪 **18 unit tests** passing
- 🧰 **Interactive dev menu** (Python curses UI)

---

## 🚀 Quick Start

```rust
use gwl_logger::Logger;

fn main() {
    let log = Logger::init_auto(None);
    log.info("Application started");
    log.debug("Debugging enabled");
    log.error("Simulated failure");
}
```

### Example Configuration (`gwl_logger_conf.json`)
```json
{
  "default_level": "info",
  "console": { "enabled": true, "level": "debug" },
  "file": { "enabled": true, "level": "debug", "path": "/var/log/myapp.log" },
  "syslog": { "enabled": false }
}
```

Output:
```
[2025-11-08 14:30:25] [INFO] Application started
[2025-11-08 14:30:25] [DEBUG] Debugging enabled
```

---

## 🧮 Dev Menu (Python)

Launch the interactive development menu:

```bash
python devmenu.py
```

Navigate with ↑↓ → ← or letter shortcuts.  
Run builds, tests, examples, or docs instantly.

---

## 🧪 Tests

```
✅ 18 tests passing
├── test_level.rs          (parsing & ordering)
├── test_config.rs        (JSON deserialization)
└── test_integration.rs   (full logger behavior)
```

Coverage:  
✔ Config parsing  
✔ Level ordering  
✔ File & console outputs  
⚠ Syslog (Unix only)

---

## 🧭 Roadmap

| Version | Focus | Status |
|----------|--------|---------|
| **v0.2.0** | Builder pattern, error handling, macros | 🔧 In progress |
| **v0.3.0** | Structured logging, global logger | 🧩 Planned |
| **v1.0.0** | File rotation, async, crates.io release | 🧠 Upcoming |

---

## 📜 License

MIT © 2025 — Gotoo-chan  
Feel free to fork, contribute, and use in your Rust projects.  
Contributions and feedback are warmly welcome 💚
