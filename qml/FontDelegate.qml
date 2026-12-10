// SPDX-FileCopyrightText: 2026 Nicolas Fella <nicolas.fella@gmx.de>
// SPDX-License-Identifier: GPL-2.0-only OR GPL-3.0-only OR LicenseRef-KDE-Accepted-GPL

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls

import org.kde.configeditor

BaseDelegate {
    id: fontDelegate

    required property string value
    required property string defaultValue

    isDefault: fontTextField.text === fontDelegate.defaultValue

    innerItem: TextField {
        id: fontTextField

        text: fontDelegate.value

        onTextEdited: fontDelegate.value = text
    }
}
