// SPDX-FileCopyrightText: 2026 Nicolas Fella <nicolas.fell@gmx.de>
// SPDX-License-Identifier: MPL-2.0

use crate::kconfig::KConfig;
use bitflags::bitflags;

#[cxx_qt::bridge]
mod ffi {
    unsafe extern "C++" {

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qstringlist.h");
        type QStringList = cxx_qt_lib::QStringList;

        include!("cxx-qt-lib/qvariant.h");
        type QVariant = cxx_qt_lib::QVariant;

        include!("cxx-qt-lib/qrect.h");
        type QRect = cxx_qt_lib::QRect;

        include!("cxx-qt-lib/qrectf.h");
        type QRectF = cxx_qt_lib::QRectF;

        include!("cxx-qt-lib/qfont.h");
        type QFont = cxx_qt_lib::QFont;

        include!("cxx-qt-lib/qcolor.h");
        type QColor = cxx_qt_lib::QColor;

        include!("cxx-qt-lib/qsize.h");
        type QSize = cxx_qt_lib::QSize;

        include!("cxx-qt-lib/qsizef.h");
        type QSizeF = cxx_qt_lib::QSizeF;

        include!("cxx-qt-lib/qpoint.h");
        type QPoint = cxx_qt_lib::QPoint;

        include!("cxx-qt-lib/qpointf.h");
        type QPointF = cxx_qt_lib::QPointF;

        include!("cxx-qt-lib/qdatetime.h");
        type QDateTime = cxx_qt_lib::QDateTime;

        include!("cxx-qt-lib/qtime.h");
        type QTime = cxx_qt_lib::QTime;

        include!("cxx-qt-lib/qlist.h");
        type QList_i32 = cxx_qt_lib::QList<i32>;

        include!("kconfig.h");
        type KConfig = crate::kconfig::KConfig;

        include!("kconfiggroup.h");
        type KConfigGroup = super::KConfigGroup;
        type WriteConfigFlag;
        type WriteConfigFlags = super::WriteConfigFlags;

        #[rust_name = "read_entry_string"]
        fn readEntry(self: &KConfigGroup, key: &QString, aDefault: &QString) -> QString;

        #[rust_name = "read_entry_string_list"]
        fn readEntry(self: &KConfigGroup, key: &QString, aDefault: &QStringList) -> QStringList;

        #[rust_name = "read_entry_int"]
        fn readEntry(self: &KConfigGroup, key: &QString, aDefault: &i32) -> i32;

        #[rust_name = "read_entry_uint"]
        fn readEntry(self: &KConfigGroup, key: &QString, aDefault: &u32) -> u32;

        #[rust_name = "read_entry_bool"]
        fn readEntry(self: &KConfigGroup, key: &QString, aDefault: &bool) -> bool;

        #[rust_name = "read_entry_variant"]
        fn readEntry(self: &KConfigGroup, key: &QString, aDefault: &QVariant) -> QVariant;

        #[rust_name = "read_entry_int_list"]
        fn readEntry(self: &KConfigGroup, key: &QString, aDefault: &QList_i32) -> QList_i32;

        #[rust_name = "read_entry_longlong"]
        fn readEntry(self: &KConfigGroup, key: &QString, aDefault: &i64) -> i64;

        #[rust_name = "read_entry_ulonglong"]
        fn readEntry(self: &KConfigGroup, key: &QString, aDefault: &u64) -> u64;

        #[rust_name = "read_entry_path_list"]
        fn readPathEntry(self: &KConfigGroup, key: &QString, aDefault: &QStringList)
            -> QStringList;

        #[rust_name = "read_entry_path"]
        fn readPathEntry(self: &KConfigGroup, key: &QString, aDefault: &QString) -> QString;

        #[rust_name = "read_entry_double"]
        fn readEntry(self: &KConfigGroup, key: &QString, aDefault: &f64) -> f64;

        #[rust_name = "read_entry_rect"]
        fn readEntry(self: &KConfigGroup, key: &QString, aDefault: &QRect) -> QRect;

        #[rust_name = "read_entry_rectf"]
        fn readEntry(self: &KConfigGroup, key: &QString, aDefault: &QRectF) -> QRectF;

        #[rust_name = "read_entry_size"]
        fn readEntry(self: &KConfigGroup, key: &QString, aDefault: &QSize) -> QSize;

        #[rust_name = "read_entry_sizef"]
        fn readEntry(self: &KConfigGroup, key: &QString, aDefault: &QSizeF) -> QSizeF;

        #[rust_name = "read_entry_point"]
        fn readEntry(self: &KConfigGroup, key: &QString, aDefault: &QPoint) -> QPoint;

        #[rust_name = "read_entry_pointf"]
        fn readEntry(self: &KConfigGroup, key: &QString, aDefault: &QPointF) -> QPointF;

        #[rust_name = "read_entry_time"]
        fn readEntry(self: &KConfigGroup, key: &QString, aDefault: &QTime) -> QTime;

        #[rust_name = "read_entry_color"]
        fn readEntry(self: &KConfigGroup, key: &QString, aDefault: &QColor) -> QColor;

        #[rust_name = "read_entry_datetime"]
        fn readEntry(self: &KConfigGroup, key: &QString, aDefault: &QDateTime) -> QDateTime;

        #[rust_name = "read_entry_font"]
        fn readEntry(self: &KConfigGroup, key: &QString, aDefault: &QFont) -> QFont;

        fn writeEntry(
            self: &mut KConfigGroup,
            key: &QString,
            value: &QString,
            flags: WriteConfigFlags,
        );

        fn exists(self: &KConfigGroup) -> bool;

        fn isValid(self: &KConfigGroup) -> bool;

        fn name(self: &KConfigGroup) -> QString;

        fn config(self: &KConfigGroup) -> *const KConfig;

        // void copyTo(KConfigBase *other, WriteConfigFlags pFlags = Normal) const;

        fn moveValuesTo(self: &mut KConfigGroup, other: &mut KConfigGroup, flags: WriteConfigFlags);

        fn parent(self: &KConfigGroup) -> KConfigGroup;

        #[rust_name = "key_list"]
        fn keyList(self: &KConfigGroup) -> QStringList;

        fn deleteGroup(self: &mut KConfigGroup, group: &QString, flags: WriteConfigFlags);

        fn hasDefault(self: &KConfigGroup, key: &QString) -> bool;

        fn revertToDefault(self: &mut KConfigGroup, key: &QString, flags: WriteConfigFlags);

        fn isEntryImmutable(self: &KConfigGroup, key: &QString) -> bool;

    }

    #[namespace = "rust::kf6"]
    unsafe extern "C++" {
        fn config_mut(self_: &mut KConfigGroup) -> *mut KConfig;
    }

    #[derive(Debug)]
    #[repr(u32)]
    enum WriteConfigFlag {
        Persistent = 1,
        Global = 2,
        Localized = 4,
        Notify = 9,
        Normal = 1,
    }

    #[namespace = "rust::cxxqtlib1"]
    unsafe extern "C++" {
        include!("cxx-qt-lib/common.h");

        #[doc(hidden)]
        #[rust_name = "kconfiggroup_init_default"]
        fn construct() -> KConfigGroup;

        #[doc(hidden)]
        #[rust_name = "kconfiggroup_drop"]
        fn drop(format: &mut KConfigGroup);
    }
}

bitflags! {
    #[repr(C)]
    pub struct WriteConfigFlags: u32 {
        const Persistent = 1;
        const Global = 2;
        const Localized = 4;
        const Notify = 9;
        const Normal = 1;
    }
}

use cxx::{type_id, ExternType};
use std::mem::MaybeUninit;

pub use ffi::WriteConfigFlag;

pub struct KConfigGroup {
    _cspec: MaybeUninit<usize>,
    _cspec2: MaybeUninit<usize>,
}

impl Drop for KConfigGroup {
    fn drop(&mut self) {
        ffi::kconfiggroup_drop(self);
    }
}

impl KConfigGroup {
    pub fn config_mut(self: &mut KConfigGroup) -> *mut KConfig {
        ffi::config_mut(self)
    }
}

// Safety:

// Static checks on the C++ side ensure that KConfigGroup is trivial.
unsafe impl ExternType for KConfigGroup {
    type Id = type_id!("KConfigGroup");
    type Kind = cxx::kind::Trivial;
}

unsafe impl ExternType for WriteConfigFlags {
    type Id = type_id!("WriteConfigFlags");
    type Kind = cxx::kind::Trivial;
}
