#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "gwl_logger.h"

int main(void) {
    // --------------------------------------------------
    // Construire un chemin de log portable
    // --------------------------------------------------
    char log_path[512];

#ifdef _WIN32
    // Sur Windows : fichier local dans le répertoire courant
    snprintf(log_path, sizeof(log_path), ".\\run_demo_CStandard.log");
#else
    // Sur Linux/macOS : fichier local aussi
    snprintf(log_path, sizeof(log_path), "./run_demo_CStandard.log");
#endif

    // --------------------------------------------------
    // Initialiser le logger
    // --------------------------------------------------
    if (!gwl_logger_init("run_demo_CStandard", "debug", log_path)) {
        fprintf(stderr, "❌ Impossible d'initialiser le logger.\n");
        return EXIT_FAILURE;
    }

    // --------------------------------------------------
    // Démonstration de logs
    // --------------------------------------------------
    gwl_logger_info("Hello depuis le monde C standard !");
    gwl_logger_warn("Attention, ceci est un warning !");
    gwl_logger_error("Erreur fatale simulée pour la démo !");

    // --------------------------------------------------
    // Nettoyage
    // --------------------------------------------------
    gwl_logger_close();

    printf("✅ Log écrit dans : %s\n", log_path);
    return EXIT_SUCCESS;
}
