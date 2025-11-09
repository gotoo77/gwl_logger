#pragma once
#include "gwl_logger.h"
#include <string>
#include <utility>

namespace gwl {

class Logger {
public:
    explicit Logger(std::string app, std::string level = "info", std::string file = "")
        : app_name(std::move(app)), level_name(std::move(level)), file_path(std::move(file))
    {
        gwl_logger_init(app_name.c_str(), level_name.c_str(),
                        file_path.empty() ? nullptr : file_path.c_str());
    }

    ~Logger() {
        gwl_logger_close();
    }

    // API simple et expressive
    void emerg(const std::string& msg) const { gwl_logger_emerg(msg.c_str()); }
    void alert(const std::string& msg) const { gwl_logger_alert(msg.c_str()); }
    void crit(const std::string& msg) const { gwl_logger_crit(msg.c_str()); }
    void error(const std::string& msg) const { gwl_logger_error(msg.c_str()); }
    void warn(const std::string& msg) const { gwl_logger_warn(msg.c_str()); }
    void notice(const std::string& msg) const { gwl_logger_notice(msg.c_str()); }
    void info(const std::string& msg) const { gwl_logger_info(msg.c_str()); }
    void debug(const std::string& msg) const { gwl_logger_debug(msg.c_str()); }
    void trace(const std::string& msg) const { gwl_logger_trace(msg.c_str()); }

private:
    std::string app_name;
    std::string level_name;
    std::string file_path;
};

} // namespace gwl
