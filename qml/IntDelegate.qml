// SPDX-FileCopyrightText: 2026 Nicolas Fella <nicolas.fella@gmx.de>
// SPDX-License-Identifier: GPL-2.0-only OR GPL-3.0-only OR LicenseRef-KDE-Accepted-GPL

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls

BaseDelegate {
    id: intDelegate

    required property int value
    required property int defaultValue

    required property int min
    required property int max

    isDefault: spinBox.value === intDelegate.defaultValue

    innerItem: SpinBox {
        id: spinBox

        from: intDelegate.min
        to: intDelegate.max
        value: intDelegate.value

        onValueModified: intDelegate.value = value
    }
}
