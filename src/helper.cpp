// SPDX-FileCopyrightText: 2026 Nicolas Fella <nicolas.fella@gmx.de>
// SPDX-License-Identifier: GPL-2.0-only OR GPL-3.0-only OR LicenseRef-KDE-Accepted-GPL

#include "helper.h"

#include <QCoreApplication>
#include <QTimer>

using namespace std::literals;

QString readPathEntry(const QString &file, const QString &group, const QString &key, const QString &defaultValue)
{
    KConfig c(file);
    return c.group(group).readPathEntry(key, defaultValue);
}

// you might wonder what is going on here
// at the time of writing cxx-qt didn't support putting a QList<int> into a QVariant, so we have to do this detour through C++
// we receive the default value as string (because that's what we get from the kcfg file), but we need to interpret it as QList<int>. Then we read the entry and
// return it as a QVariant holding a QList<int>
QVariant readIntListEntryAsVariant(const QString &file, const QString &group, const QString &key, const QString &defaultValueString)
{
    QList<int> defaultValue = stringToIntList(defaultValueString);

    KConfig c(file);
    return QVariant::fromValue<QList<int>>(c.group(group).readEntry(key, defaultValue));
}

QList<int> stringToIntList(const QString &s)
{
    QList<int> ret;

    for (const auto s : qTokenize(s, u',')) {
        ret << s.toInt();
    }
    return ret;
}

void doSelfTest()
{
    QTimer::singleShot(std::chrono::milliseconds(500), qApp, &QCoreApplication::quit);
}

void writeEntry(const QString &file, const QString &group, const QString &key, const QVariant &value)
{
    KConfig c(file);
    c.group(group).writeEntry(key, value);
}

void writeEntry(const QString &file, const QString &group, const QString &key, const QList<int> &value)
{
    KConfig c(file);
    c.group(group).writeEntry(key, value);
}

void writePathEntry(const QString &file, const QString &group, const QString &key, const QString &value)
{
    KConfig c(file);
    c.group(group).writePathEntry(key, value);
}

void writePathListEntry(const QString &file, const QString &group, const QString &key, const QStringList &value)
{
    KConfig c(file);
    c.group(group).writePathEntry(key, value);
}
