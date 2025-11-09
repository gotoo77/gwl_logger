/**
 * ==============================================================
 *  GWL Logger FFI (auto-generated)
 *  Build: Cargo + cbindgen
 *  Compatible C / C++
 * ==============================================================
 */


#ifndef GWL_LOGGER_H
#define GWL_LOGGER_H

#pragma once

#ifdef __cplusplus
extern "C" {
#endif


#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>
#include "stdbool.h"

/**
 * Initialise le logger côté C.
 *
 * - `app_name`: nom de l’application (tag dans les logs)
 * - `level`: niveau minimum ("trace", "debug", "info", ...)
 * - `file_path`: chemin du fichier log (ou NULL / "" pour désactiver)
 *
 * Retourne `true` si le logger est prêt, `false` en cas d’erreur.
 */
bool gwl_logger_init(const char *app_name, const char *level, const char *file_path);

void gwl_logger_emerg(const char *msg);

void gwl_logger_alert(const char *msg);

void gwl_logger_crit(const char *msg);

void gwl_logger_error(const char *msg);

void gwl_logger_warn(const char *msg);

void gwl_logger_notice(const char *msg);

void gwl_logger_info(const char *msg);

void gwl_logger_debug(const char *msg);

void gwl_logger_trace(const char *msg);

/**
 * API de fermeture pour C (actuellement no-op).
 * Utile si plus tard tu ajoutes du flush explicite.
 */
void gwl_logger_close(void);

#endif  /* GWL_LOGGER_H */

#ifdef __cplusplus
}
#endif
