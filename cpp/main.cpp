#include <iostream>
#include <string>
#include <vector>
#include "gwl_logger.h"

// Structure pour représenter une configuration de démo
struct DemoConfig {
    std::string name;
    std::string level;
    std::string log_file;
};

// Fonction utilitaire pour exécuter une démo avec une configuration donnée
void run_demo(const DemoConfig& cfg) {
    std::cout << "▶ Exécution de la démo: " << cfg.name << " (" << cfg.level << ")\n";

    if (!gwl_logger_init(cfg.name.c_str(), cfg.level.c_str(), cfg.log_file.c_str())) {
        std::cerr << "❌ Impossible d'initialiser le logger pour " << cfg.name << "\n";
        return;
    }

    gwl_logger_info(("[" + cfg.name + "] Début de la démo").c_str());
    gwl_logger_debug("Message de debug — utile pour les tests approfondis.");
    gwl_logger_warn("Petit avertissement amical 😅");
    gwl_logger_error("Erreur simulée !");
    gwl_logger_close();

    std::cout << "✅ Log écrit dans " << cfg.log_file << "\n\n";
}

int main() {
    std::vector<DemoConfig> configs = {
        {"demo_info", "info", "./logs/demo_info.log"},
        {"demo_debug", "debug", "./logs/demo_debug.log"},
        {"demo_error_only", "error", "./logs/demo_error_only.log"},
    };

    for (const auto& cfg : configs) {
        run_demo(cfg);
    }

    std::cout << "🎉 Toutes les démos sont terminées.\n";
    return 0;
}
