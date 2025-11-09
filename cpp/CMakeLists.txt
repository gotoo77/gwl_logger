cmake_minimum_required(VERSION 3.15)
project(run_demo LANGUAGES C CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

# --- Détection de l’OS pour extension ---
if(WIN32)
    set(LIB_EXT ".dll")
elseif(APPLE)
    set(LIB_EXT ".dylib")
else()
    set(LIB_EXT ".so")
endif()

set(RUST_DIR "${CMAKE_CURRENT_SOURCE_DIR}/..")
set(RUST_LIB "${RUST_DIR}/target/release/libgwl_logger${LIB_EXT}")

# ==============================================================
# Étape 1 : Build Rust avec FFI
# ==============================================================
add_custom_target(
    gwl_logger_rust_build ALL
    COMMAND cargo build --release --features ffi
    WORKING_DIRECTORY ${RUST_DIR}
    COMMENT "🦀 Building Rust library (with FFI)..."
)

# ==============================================================
# Étape 2 : Génère le header + patch extern "C"
# ============================================================== 
add_custom_command(
    TARGET gwl_logger_rust_build POST_BUILD
    # On exécute cbindgen depuis le dossier Rust (parent)
    COMMAND cbindgen --config cbindgen.toml --lang c --output cpp/gwl_logger.h
    COMMAND python3 patch_header.py cpp/gwl_logger.h
    WORKING_DIRECTORY ${RUST_DIR}
    COMMENT "📄 Generating C header with extern C"
) 

# ==============================================================
# Étape 3 : Demo C basique
# ==============================================================
add_executable(${PROJECT_NAME}_CStandard
    main.c
    gwl_logger.h
    )
add_dependencies(${PROJECT_NAME}_CStandard gwl_logger_rust_build)

target_link_libraries(${PROJECT_NAME}_CStandard PRIVATE
    ${RUST_LIB}
    dl
)

# ==============================================================
# Étape 4 : Demo C++ (wrapper)
# ==============================================================
add_executable(${PROJECT_NAME}_CppWrapper 
    main.cpp 
    GwlLogger.hpp
    gwl_logger.h)
add_dependencies(${PROJECT_NAME}_CppWrapper gwl_logger_rust_build)

target_link_libraries(${PROJECT_NAME}_CppWrapper PRIVATE
    ${RUST_LIB}
    dl
)

# ==============================================================
# Étape 5 : RPATH pour exécution directe (Linux)
# ==============================================================
if(UNIX AND NOT APPLE)
    foreach(tgt IN ITEMS ${PROJECT_NAME}_CStandard ${PROJECT_NAME}_CppWrapper)
        set_target_properties(${tgt} PROPERTIES
            BUILD_RPATH "${RUST_DIR}/target/release"
            INSTALL_RPATH "${RUST_DIR}/target/release"
        )
    endforeach()
endif()

# ==============================================================
# Étape 6 : Cibles de lancement pratiques
# ==============================================================
add_custom_target(run_c_demo
    COMMAND ${CMAKE_COMMAND} -E env LD_LIBRARY_PATH=${RUST_DIR}/target/release ./${PROJECT_NAME}_CStandard
    DEPENDS ${PROJECT_NAME}_CStandard
    WORKING_DIRECTORY ${CMAKE_CURRENT_BINARY_DIR}
    COMMENT "🚀 Running C demo"
)

add_custom_target(run_cpp_demo
    COMMAND ${CMAKE_COMMAND} -E env LD_LIBRARY_PATH=${RUST_DIR}/target/release ./${PROJECT_NAME}_CppWrapper
    DEPENDS ${PROJECT_NAME}_CppWrapper
    WORKING_DIRECTORY ${CMAKE_CURRENT_BINARY_DIR}
    COMMENT "🚀 Running C++ demo"
)

message(STATUS "✅ Build ready!")
message(STATUS "To run: LD_LIBRARY_PATH=${RUST_DIR}/target/release ./${PROJECT_NAME}_CStandard (C)")
message(STATUS "To run: LD_LIBRARY_PATH=${RUST_DIR}/target/release ./${PROJECT_NAME}_CppWrapper (C++)")
