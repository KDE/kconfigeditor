// SPDX-FileCopyrightText: 2026 Nicolas Fella <nicolas.fella@gmx.de>
// SPDX-License-Identifier: GPL-2.0-only OR GPL-3.0-only OR LicenseRef-KDE-Accepted-GPL

use cxx_qt::casting::Upcast;
use cxx_qt_lib::{
    QColor, QDateTime, QFont, QList, QPoint, QPointF, QRect, QRectF, QSize, QSizeF, QString, QTime,
    QUrl, QVariant, QVariantValue,
};
use entrymodel::EntryRoles;
use std::path::PathBuf;
use std::pin::Pin;

use std::fs;

use crate::config;
use crate::config::{Entry, Group, Kcfg, Label, Type};
use crate::util;
use crate::{KConfig, KConfigGroup, OpenFlags};

#[cxx_qt::bridge]
mod entrymodel {
    unsafe extern "C++" {
        include!(< QAbstractListModel >);
        type QAbstractListModel;

        include!("cxx-qt-lib/qmodelindex.h");
        type QModelIndex = cxx_qt_lib::QModelIndex;

        include!("cxx-qt-lib/qvariant.h");
        type QVariant = cxx_qt_lib::QVariant;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qstringlist.h");
        type QStringList = cxx_qt_lib::QStringList;

        include!("cxx-qt-lib/qfont.h");
        type QFont = cxx_qt_lib::QFont;

        include!("cxx-qt-lib/qcolor.h");
        type QColor = cxx_qt_lib::QColor;

        include!("cxx-qt-lib/qhash.h");
        type QHash_i32_QByteArray = cxx_qt_lib::QHash<cxx_qt_lib::QHashPair_i32_QByteArray>;

        include!("cxx-qt-lib/qdatetime.h");
        type QDateTime = cxx_qt_lib::QDateTime;

        include!("cxx-qt-lib/qtime.h");
        type QTime = cxx_qt_lib::QTime;

        include!("cxx-qt-lib/qrect.h");
        type QRect = cxx_qt_lib::QRect;

        include!("cxx-qt-lib/qrectf.h");
        type QRectF = cxx_qt_lib::QRectF;

        include!("cxx-qt-lib/qsize.h");
        type QSize = cxx_qt_lib::QSize;

        include!("cxx-qt-lib/qsizef.h");
        type QSizeF = cxx_qt_lib::QSizeF;

        include!("cxx-qt-lib/qurl.h");
        type QUrl = cxx_qt_lib::QUrl;

        include!("cxx-qt-lib/qpoint.h");
        type QPoint = cxx_qt_lib::QPoint;

        include!("cxx-qt-lib/qpointf.h");
        type QPointF = cxx_qt_lib::QPointF;

        include!("cxx-qt-lib/qlist.h");
        type QList_i32 = cxx_qt_lib::QList<i32>;

        include!("helper.h");
        #[rust_name = "entrytypes_to_variant"]
        fn typeToVariant(types: EntryTypes) -> QVariant;

        #[rust_name = "read_entry_string"]
        fn readEntry(
            file: &QString,
            group: &QString,
            key: &QString,
            defaultValue: &QString,
        ) -> QString;

        #[rust_name = "read_entry_int"]
        fn readEntry(file: &QString, group: &QString, key: &QString, defaultValue: i32) -> i32;

        #[rust_name = "read_entry_int_default"]
        fn readEntryDefault(
            file: &QString,
            group: &QString,
            key: &QString,
            defaultValue: i32,
        ) -> i32;

        #[rust_name = "read_entry_uint"]
        fn readEntry(file: &QString, group: &QString, key: &QString, defaultValue: u32) -> u32;

        #[rust_name = "read_entry_double"]
        fn readEntry(file: &QString, group: &QString, key: &QString, defaultValue: f64) -> f64;

        #[rust_name = "read_entry_bool"]
        fn readEntry(file: &QString, group: &QString, key: &QString, defaultValue: bool) -> bool;

        #[rust_name = "read_entry_font"]
        fn readEntry(file: &QString, group: &QString, key: &QString, defaultValue: QFont) -> QFont;

        #[rust_name = "read_entry_longlong"]
        fn readEntry(file: &QString, group: &QString, key: &QString, defaultValue: i64) -> i64;

        #[rust_name = "read_entry_rect"]
        fn readEntry(file: &QString, group: &QString, key: &QString, defaultValue: QRect) -> QRect;

        #[rust_name = "read_entry_path"]
        fn readPathEntry(
            file: &QString,
            group: &QString,
            key: &QString,
            defaultValue: &QString,
        ) -> QString;

        #[rust_name = "read_entry_rectf"]
        fn readEntry(
            file: &QString,
            group: &QString,
            key: &QString,
            defaultValue: QRectF,
        ) -> QRectF;

        #[rust_name = "read_entry_size"]
        fn readEntry(file: &QString, group: &QString, key: &QString, defaultValue: QSize) -> QSize;

        #[rust_name = "read_entry_sizef"]
        fn readEntry(
            file: &QString,
            group: &QString,
            key: &QString,
            defaultValue: QSizeF,
        ) -> QSizeF;

        #[rust_name = "read_entry_point"]
        fn readEntry(
            file: &QString,
            group: &QString,
            key: &QString,
            defaultValue: QPoint,
        ) -> QPoint;

        #[rust_name = "read_entry_pointf"]
        fn readEntry(
            file: &QString,
            group: &QString,
            key: &QString,
            defaultValue: QPointF,
        ) -> QPointF;

        #[rust_name = "read_entry_time"]
        fn readEntry(file: &QString, group: &QString, key: &QString, defaultValue: QTime) -> QTime;

        #[rust_name = "read_entry_url"]
        fn readEntry(file: &QString, group: &QString, key: &QString, defaultValue: QUrl) -> QUrl;

        #[rust_name = "read_entry_ulonglong"]
        fn readEntry(file: &QString, group: &QString, key: &QString, defaultValue: u64) -> u64;

        #[rust_name = "read_entry_int_list_as_variant"]
        fn readIntListEntryAsVariant(
            file: &QString,
            group: &QString,
            key: &QString,
            defaultValue: &QString,
        ) -> QVariant;

        #[rust_name = "read_entry_color"]
        fn readEntry(
            file: &QString,
            group: &QString,
            key: &QString,
            defaultValue: QColor,
        ) -> QColor;

        #[rust_name = "read_entry_datetime"]
        fn readEntry(
            file: &QString,
            group: &QString,
            key: &QString,
            defaultValue: QDateTime,
        ) -> QDateTime;

        #[rust_name = "read_entry_string_list"]
        fn readEntry(
            file: &QString,
            group: &QString,
            key: &QString,
            defaultValue: QStringList,
        ) -> QStringList;

        #[rust_name = "write_entry"]
        fn writeEntry(file: &QString, group: &QString, key: &QString, value: &QVariant);

        #[rust_name = "revert_to_default"]
        fn revertToDefault(file: &QString, group: &QString, key: &QString);

        #[rust_name = "write_path_entry"]
        fn writePathEntry(file: &QString, group: &QString, key: &QString, value: &QString);

        #[rust_name = "write_path_list_entry"]
        fn writePathListEntry(file: &QString, group: &QString, key: &QString, value: &QStringList);

        #[rust_name = "write_int_list_entry"]
        fn writeEntry(file: &QString, group: &QString, key: &QString, value: &QList_i32);

        #[rust_name = "write_font_entry"]
        fn writeEntry(file: &QString, group: &QString, key: &QString, value: &QFont);

        #[rust_name = "string_to_int_list"]
        fn stringToIntList(s: &QString) -> QList_i32;

    }

    #[qenum(EntryModel)]
    enum EntryRoles {
        Name,
        Type,
        Value,
        Choices,
        Label,
        Min,
        Max,
        DefaultValue,
    }

    #[qenum(EntryModel)]
    enum EntryTypes {
        String,
        Bool,
        Int,
        UInt,
        Enum,
        Font,
        IntList,
        StringList,
        DateTime,
        PathList,
        Double,
        Path,
        Color,
        Rect,
        LongLong,
        Size,
        Point,
        Url,
        Password,
        ULongLong,
        Time,
        RectF,
        PointF,
        SizeF,
        UrlList,
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, group_name, cxx_name="groupName", READ, WRITE = set_group_name, NOTIFY = group_name_changed)]
        #[qproperty(QString, file_name, cxx_name="fileName", READ, WRITE = set_file_name, NOTIFY = file_name_changed)]
        #[qproperty(QString, location, READ, WRITE = set_location, NOTIFY = location_changed)]
        #[base = QAbstractListModel]
        type EntryModel = super::EntryModelRust;

        #[cxx_override]
        #[rust_name = "row_count"]
        fn rowCount(&self, parent: &QModelIndex) -> i32;

        #[cxx_override]
        fn data(&self, index: &QModelIndex, role: i32) -> QVariant;

        #[cxx_override]
        #[rust_name = "set_data"]
        fn setData(self: Pin<&mut Self>, index: &QModelIndex, value: &QVariant, role: i32) -> bool;

        #[cxx_override]
        #[rust_name = "role_names"]
        fn roleNames(&self) -> QHash_i32_QByteArray;

        #[inherit]
        #[rust_name = "begin_reset_model"]
        fn beginResetModel(self: Pin<&mut Self>);

        #[inherit]
        #[rust_name = "end_reset_model"]
        fn endResetModel(self: Pin<&mut Self>);

        #[inherit]
        fn index(self: &Self, row: i32, column: i32, parent: &QModelIndex) -> QModelIndex;

        fn set_group_name(self: Pin<&mut Self>, group_name: QString);

        fn set_file_name(self: Pin<&mut Self>, file_name: QString);

        fn set_location(self: Pin<&mut Self>, location: QString);

        #[qsignal]
        #[cxx_name = "groupNameChanged"]
        fn group_name_changed(self: Pin<&mut Self>);

        #[qsignal]
        #[cxx_name = "fileNameChanged"]
        fn file_name_changed(self: Pin<&mut Self>);

        #[qsignal]
        #[cxx_name = "locationChanged"]
        fn location_changed(self: Pin<&mut Self>);

        #[inherit]
        #[qsignal]
        #[cxx_name = "dataChanged"]
        fn data_changed(
            self: Pin<&mut Self>,
            top_left: &QModelIndex,
            bottom_right: &QModelIndex,
            roles: &QList_i32,
        );

        #[qinvokable]
        #[cxx_name = "revertToDefault"]
        fn revert_to_default(self: Pin<&mut Self>, index: i32);
    }
}

pub struct EntryModelRust {
    entries: Vec<Entry>,
    group_name: QString,
    file_name: QString,
    location: QString,
}

impl Default for EntryModelRust {
    fn default() -> Self {
        Self {
            entries: vec![],
            group_name: QString::from(""),
            file_name: QString::from(""),
            location: QString::from(""),
        }
    }
}

use cxx_qt::CxxQtType;
use entrymodel::*;

impl entrymodel::EntryModel {
    fn row_count(&self, _parent: &QModelIndex) -> i32 {
        self.entries.len() as i32
    }

    fn data(&self, index: &QModelIndex, role: i32) -> QVariant {
        let role = EntryRoles { repr: role };

        if let Some(entry) = self.entries.get(index.row() as usize) {
            match role {
                EntryRoles::Name => {
                    return QVariant::from(&QString::from(
                        &entry
                            .name
                            .clone()
                            .unwrap_or(entry.key.clone().unwrap_or_default()),
                    ));
                }
                EntryRoles::Type => {
                    return match entry.the_type {
                        Type::Int => entrytypes_to_variant(EntryTypes::Int),
                        Type::UInt => entrytypes_to_variant(EntryTypes::UInt),
                        Type::String => entrytypes_to_variant(EntryTypes::String),
                        Type::Bool => entrytypes_to_variant(EntryTypes::Bool),
                        Type::Font => entrytypes_to_variant(EntryTypes::Font),
                        Type::IntList => entrytypes_to_variant(EntryTypes::IntList),
                        Type::StringList => entrytypes_to_variant(EntryTypes::StringList),
                        Type::DateTime => entrytypes_to_variant(EntryTypes::DateTime),
                        Type::Enum => entrytypes_to_variant(EntryTypes::Enum),
                        Type::PathList => entrytypes_to_variant(EntryTypes::PathList),
                        Type::Double => entrytypes_to_variant(EntryTypes::Double),
                        Type::Path => entrytypes_to_variant(EntryTypes::Path),
                        Type::Color => entrytypes_to_variant(EntryTypes::Color),
                        Type::Rect => entrytypes_to_variant(EntryTypes::Rect),
                        Type::LongLong => entrytypes_to_variant(EntryTypes::LongLong),
                        Type::Size => entrytypes_to_variant(EntryTypes::Size),
                        Type::Point => entrytypes_to_variant(EntryTypes::Point),
                        Type::Url => entrytypes_to_variant(EntryTypes::Url),
                        Type::Password => entrytypes_to_variant(EntryTypes::Password),
                        Type::ULongLong => entrytypes_to_variant(EntryTypes::ULongLong),
                        Type::Time => entrytypes_to_variant(EntryTypes::Time),
                        Type::RectF => entrytypes_to_variant(EntryTypes::RectF),
                        Type::PointF => entrytypes_to_variant(EntryTypes::PointF),
                        Type::SizeF => entrytypes_to_variant(EntryTypes::SizeF),
                        Type::UrlList => entrytypes_to_variant(EntryTypes::UrlList),
                    };
                }
                EntryRoles::Value => {
                    let mut config = KConfig::from(&self.file_name, OpenFlags::FullConfig);
                    config.as_mut().unwrap().set_read_defaults(true);

                    let group = config.group(&self.group_name);

                    return Self::read_value(&group, &entry);
                }
                EntryRoles::Label => {
                    return QVariant::from(&QString::from(
                        entry.label.clone().unwrap_or_default().label(),
                    ));
                }
                EntryRoles::Choices => {
                    let choices = entry
                        .choices
                        .clone()
                        .unwrap_or_default()
                        .choice
                        .unwrap_or_default();

                    let names = choices
                        .iter()
                        .map(|choice| QString::from(&choice.name))
                        .collect::<QStringList>();

                    return QVariant::from(&names);
                }
                EntryRoles::DefaultValue => {
                    let mut config = KConfig::from(&self.file_name, OpenFlags::FullConfig);
                    config.as_mut().unwrap().set_read_defaults(true);

                    let group = config.group(&self.group_name);

                    return Self::read_value(&group, &entry);
                }
                EntryRoles::Min => {
                    if entry.the_type == Type::Int {
                        if let Some(min) = &entry.min {
                            let foo = min.0.parse::<i32>().unwrap();
                            return QVariant::from(&foo);
                        }

                        return QVariant::from(&-2147483648);
                    }

                    if entry.the_type == Type::UInt {
                        if let Some(min) = &entry.min {
                            let foo = min.0.parse::<u32>().unwrap();
                            return QVariant::from(&foo);
                        }

                        return QVariant::from(&0);
                    }

                    return QVariant::default();
                }
                EntryRoles::Max => {
                    if entry.the_type == Type::Int {
                        if let Some(max) = &entry.max {
                            let foo = max.0.parse::<i32>().unwrap();
                            return QVariant::from(&foo);
                        }

                        return QVariant::from(&2147483647);
                    }

                    if entry.the_type == Type::UInt {
                        if let Some(max) = &entry.max {
                            let foo = max.0.parse::<u32>().unwrap();
                            return QVariant::from(&foo);
                        }

                        return QVariant::from(&2147483647);
                    }

                    return QVariant::default();
                }
                _ => {}
            }
        }
        QVariant::default()
    }

    fn set_data(self: Pin<&mut Self>, index: &QModelIndex, value: &QVariant, role: i32) -> bool {
        let role = EntryRoles { repr: role };

        if role == EntryRoles::Value {
            if let Some(entry) = self.entries.get(index.row() as usize) {
                let key = entry
                    .key
                    .clone()
                    .unwrap_or(entry.name.clone().unwrap_or_default());

                if entry.the_type == Type::Path {
                    write_path_entry(
                        &self.file_name,
                        &self.group_name,
                        &QString::from(key),
                        &value.value_or_default(),
                    );
                } else if entry.the_type == Type::PathList {
                    write_path_list_entry(
                        &self.file_name,
                        &self.group_name,
                        &QString::from(key),
                        &value.value_or_default(),
                    );
                } else if entry.the_type == Type::IntList {
                    write_int_list_entry(
                        &self.file_name,
                        &self.group_name,
                        &QString::from(key),
                        &value.value_or_default(),
                    );
                } else if entry.the_type == Type::Font {
                    let mut font = QFont::default();
                    font.from_string(&value.value_or_default());

                    write_font_entry(
                        &self.file_name,
                        &self.group_name,
                        &QString::from(key),
                        &font,
                    );
                } else {
                    write_entry(
                        &self.file_name,
                        &self.group_name,
                        &QString::from(key),
                        value,
                    );
                }
            }
        }

        false
    }

    fn default_value<T>(entry: &Entry) -> QVariant
    where
        T: QVariantValue,
    {
        let default_value = match &entry.default {
            None => QVariant::default(),
            Some(defs) => {
                if defs[0].code.unwrap_or_default() {
                    QVariant::default()
                } else {
                    QVariant::from(&QString::from(&defs[0].value.clone().unwrap_or_default()))
                }
            }
        };

        let value: T = default_value.value_or_default();

        QVariant::from(&value)
    }

    fn default_value_int_list(entry: &Entry) -> QVariant {
        match &entry.default {
            None => QVariant::default(),
            Some(defs) => QVariant::from(&string_to_int_list(&QString::from(
                defs[0].value.clone().unwrap_or_default(),
            ))),
        }
    }

    fn role_names(&self) -> QHash_i32_QByteArray {
        let mut hash = QHash_i32_QByteArray::default();
        hash.insert(EntryRoles::Name.repr, "name".into());
        hash.insert(EntryRoles::Type.repr, "type".into());
        hash.insert(EntryRoles::Value.repr, "value".into());
        hash.insert(EntryRoles::Label.repr, "label".into());
        hash.insert(EntryRoles::DefaultValue.repr, "defaultValue".into());
        hash.insert(EntryRoles::Choices.repr, "choices".into());
        hash.insert(EntryRoles::Min.repr, "min".into());
        hash.insert(EntryRoles::Max.repr, "max".into());
        hash
    }

    fn rebuild(mut self: Pin<&mut Self>) {
        self.as_mut().begin_reset_model();

        let kcfg_files = util::find_kcfg_files(&self.location);

        let configs: Vec<_> = Upcast::<QList<QString>>::upcast(&kcfg_files)
            .iter()
            .flat_map(|path| config::parse(path.to_string().as_str()))
            .filter(|config| config.kcfgfile.as_ref().is_some())
            .filter(|config| {
                config
                    .kcfgfile
                    .as_ref()
                    .unwrap()
                    .name
                    .clone()
                    .unwrap_or_default()
                    == self.file_name.to_string()
            })
            .collect();

        self.as_mut().rust_mut().entries = configs
            .iter()
            .flat_map(|config| config.group.clone())
            .filter(|group| group.name == self.group_name.to_string())
            .flat_map(|group| group.entry.unwrap_or_default())
            .collect();

        // TODO merge duplicate entries

        self.end_reset_model();
    }

    pub fn set_group_name(mut self: Pin<&mut Self>, group_name: QString) {
        self.as_mut().rust_mut().group_name = group_name;
        self.as_mut().group_name_changed();

        self.rebuild();
    }

    pub fn set_file_name(mut self: Pin<&mut Self>, file_name: QString) {
        self.as_mut().rust_mut().file_name = file_name;
        self.as_mut().file_name_changed();

        self.rebuild();
    }

    pub fn set_location(mut self: Pin<&mut Self>, location: QString) {
        self.as_mut().rust_mut().location = location;
        self.as_mut().location_changed();

        self.rebuild();
    }

    pub fn revert_to_default(mut self: Pin<&mut Self>, index: i32) {
        if let Some(entry) = self.entries.get(index as usize) {
            let key = entry
                .key
                .clone()
                .unwrap_or(entry.name.clone().unwrap_or_default());

            revert_to_default(&self.file_name, &self.group_name, &QString::from(key));

            let model_index = self.index(index, 0, &QModelIndex::default());
            let mut roles = QList::<i32>::default();
            roles.append(EntryRoles::Value.repr);
            self.as_mut()
                .data_changed(&model_index, &model_index, &roles);
        }
    }

    fn read_value(group: &KConfigGroup, entry: &Entry) -> QVariant {
        let key = QString::from(
            entry
                .key
                .clone()
                .unwrap_or(entry.name.clone().unwrap_or_default()),
        );

        return match entry.the_type {
            Type::Int => QVariant::from(&group.read_entry_int(&key, &builtin_default_int(&entry))),
            Type::UInt => {
                QVariant::from(&group.read_entry_uint(&key, &builtin_default_uint(&entry)))
            }
            Type::String => {
                QVariant::from(&group.read_entry_string(&key, &builtin_default_string(&entry)))
            }
            Type::Bool => {
                QVariant::from(&group.read_entry_bool(&key, &builtin_default_bool(&entry)))
            }
            Type::Font => {
                QVariant::from(&group.read_entry_font(&key, &builtin_default_font(&entry)))
            }
            Type::IntList => {
                QVariant::from(&group.read_entry_int_list(&key, &builtin_default_int_list(&entry)))
            }
            Type::StringList => QVariant::from(
                &group.read_entry_string_list(&key, &builtin_default_string_list(&entry)),
            ),
            Type::DateTime => {
                QVariant::from(&group.read_entry_datetime(&key, &builtin_default_datetime(&entry)))
            }
            Type::Enum => {
                QVariant::from(&group.read_entry_string(&key, &builtin_default_string(&entry)))
            }
            Type::PathList => QVariant::from(
                &group.read_entry_path_list(&key, &builtin_default_string_list(&entry)),
            ),
            Type::Path => {
                QVariant::from(&group.read_entry_path(&key, &builtin_default_string(&entry)))
            }
            Type::Double => {
                QVariant::from(&group.read_entry_double(&key, &builtin_default_double(&entry)))
            }
            Type::Color => {
                QVariant::from(&group.read_entry_color(&key, &builtin_default_color(&entry)))
            }
            Type::Rect => {
                QVariant::from(&group.read_entry_rect(&key, &builtin_default_rect(&entry)))
            }
            Type::LongLong => {
                QVariant::from(&group.read_entry_longlong(&key, &builtin_default_longlong(&entry)))
            }
            Type::Size => {
                QVariant::from(&group.read_entry_size(&key, &builtin_default_size(&entry)))
            }
            Type::Point => {
                QVariant::from(&group.read_entry_point(&key, &builtin_default_point(&entry)))
            }
            Type::Url => {
                QVariant::from(&group.read_entry_string(&key, &builtin_default_string(&entry)))
            }
            Type::Password => {
                QVariant::from(&group.read_entry_string(&key, &builtin_default_string(&entry)))
            }
            Type::ULongLong => QVariant::from(
                &group.read_entry_ulonglong(&key, &builtin_default_ulonglong(&entry)),
            ),
            Type::RectF => {
                QVariant::from(&group.read_entry_rectf(&key, &builtin_default_rectf(&entry)))
            }
            Type::SizeF => {
                QVariant::from(&group.read_entry_sizef(&key, &builtin_default_sizef(&entry)))
            }
            Type::PointF => {
                QVariant::from(&group.read_entry_pointf(&key, &builtin_default_pointf(&entry)))
            }
            Type::Time => {
                QVariant::from(&group.read_entry_time(&key, &builtin_default_time(&entry)))
            }
            Type::UrlList => QVariant::from(
                &group.read_entry_string_list(&key, &builtin_default_string_list(&entry)),
            ),
        };
    }
}

fn builtin_default_int(entry: &Entry) -> i32 {
    match &entry.default {
        None => 0,
        Some(defs) => {
            if defs[0].code.unwrap_or_default() {
                0
            } else {
                defs[0]
                    .value
                    .clone()
                    .unwrap_or_default()
                    .parse::<i32>()
                    .unwrap_or_default()
            }
        }
    }
}

fn builtin_default_uint(entry: &Entry) -> u32 {
    match &entry.default {
        None => 0,
        Some(defs) => {
            if defs[0].code.unwrap_or_default() {
                0
            } else {
                defs[0]
                    .value
                    .clone()
                    .unwrap_or_default()
                    .parse::<u32>()
                    .unwrap_or_default()
            }
        }
    }
}

fn builtin_default_double(entry: &Entry) -> f64 {
    match &entry.default {
        None => 0.0,
        Some(defs) => {
            if defs[0].code.unwrap_or_default() {
                0.0
            } else {
                defs[0]
                    .value
                    .clone()
                    .unwrap_or_default()
                    .parse::<f64>()
                    .unwrap_or_default()
            }
        }
    }
}

fn builtin_default_longlong(entry: &Entry) -> i64 {
    match &entry.default {
        None => 0,
        Some(defs) => {
            if defs[0].code.unwrap_or_default() {
                0
            } else {
                defs[0]
                    .value
                    .clone()
                    .unwrap_or_default()
                    .parse::<i64>()
                    .unwrap_or_default()
            }
        }
    }
}

fn builtin_default_ulonglong(entry: &Entry) -> u64 {
    match &entry.default {
        None => 0,
        Some(defs) => {
            if defs[0].code.unwrap_or_default() {
                0
            } else {
                defs[0]
                    .value
                    .clone()
                    .unwrap_or_default()
                    .parse::<u64>()
                    .unwrap_or_default()
            }
        }
    }
}

fn builtin_default_string(entry: &Entry) -> QString {
    match &entry.default {
        None => QString::default(),
        Some(defs) => {
            if defs[0].code.unwrap_or_default() {
                QString::default()
            } else {
                defs[0].value.clone().unwrap_or_default().into()
            }
        }
    }
}

fn builtin_default_bool(entry: &Entry) -> bool {
    match &entry.default {
        None => false,
        Some(defs) => {
            if defs[0].code.unwrap_or_default() {
                false
            } else {
                QVariant::from(&QString::from(&defs[0].value.clone().unwrap_or_default()))
                    .value_or_default()
            }
        }
    }
}

fn builtin_default_int_list(entry: &Entry) -> QList_i32 {
    match &entry.default {
        None => QList_i32::default(),
        Some(defs) => {
            if defs[0].code.unwrap_or_default() {
                QList_i32::default()
            } else {
                defs[0]
                    .value
                    .clone()
                    .unwrap_or_default()
                    .split(",")
                    .map(|s| s.parse::<i32>().unwrap_or_default())
                    .collect()
            }
        }
    }
}

fn builtin_default_string_list(entry: &Entry) -> QStringList {
    match &entry.default {
        None => QStringList::default(),
        Some(defs) => {
            if defs[0].code.unwrap_or_default() {
                QStringList::default()
            } else {
                defs[0]
                    .value
                    .clone()
                    .unwrap_or_default()
                    .split(",")
                    .map(|s| QString::from(s))
                    .collect()
            }
        }
    }
}

fn builtin_default_datetime(entry: &Entry) -> QDateTime {
    match &entry.default {
        None => QDateTime::default(),
        Some(defs) => {
            if defs[0].code.unwrap_or_default() {
                QDateTime::default()
            } else {
                todo!();
            }
        }
    }
}

fn builtin_default_color(entry: &Entry) -> QColor {
    match &entry.default {
        None => QColor::default(),
        Some(defs) => {
            if defs[0].code.unwrap_or_default() {
                QColor::default()
            } else {
                todo!();
            }
        }
    }
}

fn builtin_default_font(entry: &Entry) -> QFont {
    match &entry.default {
        None => QFont::default(),
        Some(defs) => {
            if defs[0].code.unwrap_or_default() {
                QFont::default()
            } else {
                todo!();
            }
        }
    }
}

fn builtin_default_rect(entry: &Entry) -> QRect {
    match &entry.default {
        None => QRect::default(),
        Some(defs) => {
            if defs[0].code.unwrap_or_default() {
                QRect::default()
            } else {
                todo!();
            }
        }
    }
}

fn builtin_default_rectf(entry: &Entry) -> QRectF {
    match &entry.default {
        None => QRectF::default(),
        Some(defs) => {
            if defs[0].code.unwrap_or_default() {
                QRectF::default()
            } else {
                todo!();
            }
        }
    }
}

fn builtin_default_size(entry: &Entry) -> QSize {
    match &entry.default {
        None => QSize::default(),
        Some(defs) => {
            if defs[0].code.unwrap_or_default() {
                QSize::default()
            } else {
                todo!();
            }
        }
    }
}

fn builtin_default_sizef(entry: &Entry) -> QSizeF {
    match &entry.default {
        None => QSizeF::default(),
        Some(defs) => {
            if defs[0].code.unwrap_or_default() {
                QSizeF::default()
            } else {
                todo!();
            }
        }
    }
}

fn builtin_default_point(entry: &Entry) -> QPoint {
    match &entry.default {
        None => QPoint::default(),
        Some(defs) => {
            if defs[0].code.unwrap_or_default() {
                QPoint::default()
            } else {
                todo!();
            }
        }
    }
}

fn builtin_default_pointf(entry: &Entry) -> QPointF {
    match &entry.default {
        None => QPointF::default(),
        Some(defs) => {
            if defs[0].code.unwrap_or_default() {
                QPointF::default()
            } else {
                todo!();
            }
        }
    }
}

fn builtin_default_time(entry: &Entry) -> QTime {
    match &entry.default {
        None => QTime::default(),
        Some(defs) => {
            if defs[0].code.unwrap_or_default() {
                QTime::default()
            } else {
                todo!();
            }
        }
    }
}
