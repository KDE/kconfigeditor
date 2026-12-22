// SPDX-FileCopyrightText: 2026 Nicolas Fella <nicolas.fella@gmx.de>
// SPDX-License-Identifier: GPL-2.0-only OR GPL-3.0-only OR LicenseRef-KDE-Accepted-GPL

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls

BaseDelegate {
    id: intListDelegate

    required property list<int> value
    required property list<int> defaultValue

    isDefault: intListText.text === intListDelegate.defaultValue.join(",")

    innerItem: TextField {
        id: intListText

        text: intListDelegate.value.join(",")

        onTextEdited: intListDelegate.value = text.split(",")
    }
}
