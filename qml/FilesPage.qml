// SPDX-FileCopyrightText: 2026 Nicolas Fella <nicolas.fella@gmx.de>
// SPDX-License-Identifier: GPL-2.0-only OR GPL-3.0-only OR LicenseRef-KDE-Accepted-GPL

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls

import org.kde.kirigami as Kirigami
import org.kde.ki18n

import org.kde.configeditor

Kirigami.ScrollablePage {
    id: filesPage

    required property string appId
    required property string location

    title: KI18n.i18n("Files")

    ListView {
        anchors.fill: parent

        model: FilesModel {
            location: filesPage.location
        }

        delegate: ItemDelegate {
            required property string name

            width: ListView.view.width
            text: name

            onClicked: pageStack.push(Qt.resolvedUrl("GroupsPage.qml"), {
                location: filesPage.location,
                fileName: name
            })
        }
    }
}
