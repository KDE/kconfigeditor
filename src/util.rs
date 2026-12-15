// SPDX-FileCopyrightText: 2026 Nicolas Fella <nicolas.fella@gmx.de>
// SPDX-License-Identifier: GPL-2.0-only OR GPL-3.0-only OR LicenseRef-KDE-Accepted-GPL

use std::path::PathBuf;

use crate::KConfig;
use cxx_qt::casting::Upcast;
use cxx_qt_lib::{QList, QQmlApplicationEngine, QString, QStringList};
use cxx_qt_lib_extras::{QStandardPaths, QStandardPathsLocateOption, QStandardPathsStandardLocation};

use std::fs;
use std::path::Path;

use crate::{
    kconfig::OpenFlags,
};

#[cxx_qt::bridge()]
mod ffi {
    unsafe extern "C++" {
        include!("KFileUtils");

        include!("cxx-qt-lib/qstringlist.h");
        type QStringList = cxx_qt_lib::QStringList;

        include!("cxx-qt-lib/qqmlapplicationengine.h");
        type QQmlApplicationEngine = cxx_qt_lib::QQmlApplicationEngine;

        #[namespace = "KFileUtils"]
        #[rust_name = "find_all_unique_files"]
        pub fn findAllUniqueFiles(dirs: &QStringList, nameFilters: &QStringList) -> QStringList;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("helper.h");
        #[rust_name = "self_test"]
        pub fn doSelfTest();
    }
}

fn kcfg_dirs(location: &QString) -> QStringList {
    if location.is_empty() {
        let mut paths = QStandardPaths::locate_all(
            QStandardPathsStandardLocation::GenericDataLocation,
            &QString::from("config.kcfg"),
            QStandardPathsLocateOption::LocateDirectory.into(),
        );

        if Path::new("/.flatpak-info").exists() {
            paths.append(QString::from("/run/host/usr/share/config.kcfg"));
        }

        paths
    } else {
        let mut path = PathBuf::new();
        path.push(location.to_string());
        path.push("share");
        path.push("config.kcfg");

        QStringList::from(&QString::from(path.to_str().unwrap()))
    }
}

use ffi::find_all_unique_files;
pub use ffi::self_test;

pub fn find_kcfg_files(location: &QString) -> QStringList {
    let mut patterns = QStringList::default();
    patterns.append(QString::from("*.kcfg"));

    let dirs = kcfg_dirs(location);

    find_all_unique_files(&dirs, &patterns)
}
