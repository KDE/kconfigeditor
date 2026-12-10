// SPDX-FileCopyrightText: 2026 Nicolas Fella <nicolas.fella@gmx.de>
// SPDX-License-Identifier: GPL-2.0-only OR GPL-3.0-only OR LicenseRef-KDE-Accepted-GPL

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls

BaseDelegate {
    id: pathListDelegate

    required property list<string> value
    required property list<string> defaultValue

    isDefault: pathListText.text === pathListDelegate.defaultValue

    innerItem: TextField {
        id: pathListText

        text: pathListDelegate.value.join(";")

        onTextEdited: pathListDelegate.value = text.split(";")
    }
}
