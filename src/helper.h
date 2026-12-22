// SPDX-FileCopyrightText: 2026 Nicolas Fella <nicolas.fella@gmx.de>
// SPDX-License-Identifier: GPL-2.0-only OR GPL-3.0-only OR LicenseRef-KDE-Accepted-GPL

#pragma once

#include <QVariant>

#include <KConfig>
#include <KConfigGroup>
#include <QString>

template<typename T>
QVariant typeToVariant(T type)
{
    return QVariant::fromValue(type);
}

template<typename T>
T readEntry(const QString &file, const QString &group, const QString &key, T defaultValue)
{
    KConfig c(file);
    return c.group(group).readEntry<T>(key, defaultValue);
}

template<typename T>
T readEntryDefault(const QString &file, const QString &group, const QString &key, T defaultValue)
{
    KConfig c(file);
    c.setReadDefaults(true);
    return c.group(group).readEntry<T>(key, defaultValue);
}

template<typename T>
T readEntry(const QString &file, const QString &group, const QString &key, const T &defaultValue)
{
    KConfig c(file);
    return c.group(group).readEntry<T>(key, defaultValue);
}

QString readPathEntry(const QString &file, const QString &group, const QString &key, const QString &defaultValue);

QVariant readIntListEntryAsVariant(const QString &file, const QString &group, const QString &key, const QString &defaultValueString);

QList<int> stringToIntList(const QString &s);

template<typename T>
void writeEntry(const QString &file, const QString &group, const QString &key, const T &value)
{
    KConfig c(file);
    c.group(group).writeEntry(key, value);
}

void revertToDefault(const QString &file, const QString &group, const QString &key);

void writePathEntry(const QString &file, const QString &group, const QString &key, const QString &value);

void writePathListEntry(const QString &file, const QString &group, const QString &key, const QStringList &value);

void doSelfTest();
