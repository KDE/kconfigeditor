# SPDX-License-Identifier: BSD-2-Clause
# SPDX-FileCopyrightText: 2026 Nicolas Fella <nicolas.fella@gmx.de>

cmake_minimum_required(VERSION 3.29)
project(kconfigeditor VERSION 0.1)

find_package(ECM 6.24.0 REQUIRED)
set(CMAKE_MODULE_PATH ${ECM_MODULE_PATH})

include(KDEInstallDirs)
include(KDEClangFormat)
include(KDEGitCommitHooks)
include(ECMFindQmlModule)
include(ECMUninstallTarget)

find_package(Corrosion REQUIRED)

find_package(Qt6 REQUIRED COMPONENTS Core Quick QuickControls2)

find_package(KF6 REQUIRED COMPONENTS Kirigami Config I18n)

ecm_find_qmlmodule(org.kde.kquickcontrols)
ecm_find_qmlmodule(org.kde.ki18n)

corrosion_import_crate(MANIFEST_PATH Cargo.toml)

list(JOIN ECM_ENABLE_SANITIZERS ":" sanitizers)
corrosion_set_env_vars(kconfigeditor KCONFIGEDITOR_SANITIZERS=${sanitizers})

corrosion_install(TARGETS kconfigeditor ${KDE_INSTALL_TARGETS_DEFAULT_ARGS})

ki18n_install(po)

install(FILES org.kde.kconfigeditor.desktop DESTINATION ${KDE_INSTALL_APPDIR})
install(FILES org.kde.kconfigeditor.svg DESTINATION ${KDE_INSTALL_FULL_ICONDIR}/hicolor/scalable/apps)
install(FILES org.kde.kconfigeditor.metainfo.xml DESTINATION ${KDE_INSTALL_METAINFODIR})

file(GLOB_RECURSE ALL_CLANG_FORMAT_SOURCE_FILES *.cpp *.h)
kde_clang_format(${ALL_CLANG_FORMAT_SOURCE_FILES})

kde_configure_git_pre_commit_hook(CHECKS CLANG_FORMAT)

enable_testing()

find_program(APPSTREAMCLI appstreamcli)
function(appstreamtest)
    if(TEST appstreamtest)
        # already configured
    elseif(APPSTREAMCLI)
        add_test(NAME appstreamtest COMMAND ${CMAKE_COMMAND} -DAPPSTREAMCLI=${APPSTREAMCLI} -DINSTALL_FILES=${CMAKE_BINARY_DIR}/install_manifest.txt -P ${ECM_KDE_MODULE_DIR}/appstreamtest.cmake)
    else()
        message(STATUS "Could not set up the appstream test. appstreamcli is missing.")
    endif()
endfunction()

appstreamtest()

add_test(NAME kconfigeditor-self-test COMMAND kconfigeditor --self-test)
