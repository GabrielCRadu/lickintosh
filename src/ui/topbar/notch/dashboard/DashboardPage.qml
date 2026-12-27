import QtQuick
import QtQuick.Layouts
import qs.services

Item {
    id: root

    property string expandedKind: ""
    property bool expandedOpen: false

    Connections {
        target: WorkspaceWatcher

        function onChanged() {
            root.expandedOpen = false
        }
    }
    property real originX: 0
    property real originWidth: 0
    readonly property bool vertical: NotchState.verticalPanel
    property real originY: 0
    property real originHeight: 0
    property real progress: root.expandedOpen ? 1 : 0

    Behavior on progress { NumberAnimation { duration: 220; easing.type: Easing.OutCubic } }

    function openExpanded(kind, source) {
        var p = source.mapToItem(root, 0, 0)
        root.originX = p.x
        root.originWidth = source.width
        root.originY = p.y
        root.originHeight = source.height
        root.expandedKind = kind
        root.expandedOpen = true
    }

    component Divider: Rectangle {
        property int slot: 0
        Layout.row: root.vertical ? slot : 0
        Layout.column: root.vertical ? 0 : slot
        Layout.columnSpan: root.vertical ? 2 : 1
        Layout.preferredWidth: root.vertical ? -1 : 1
        Layout.preferredHeight: root.vertical ? 1 : -1
        Layout.fillWidth: root.vertical
        Layout.fillHeight: !root.vertical
        Layout.topMargin: root.vertical ? 0 : 4
        Layout.bottomMargin: root.vertical ? 0 : 4
        color: "#262626"
    }

    Flickable {
        anchors.fill: parent
        anchors.margins: 8
        clip: true
        contentWidth: width
        contentHeight: root.vertical ? Math.max(height, grid.implicitHeight) : height
        boundsBehavior: Flickable.StopAtBounds
        interactive: contentHeight > height

        GridLayout {
            id: grid
            width: parent.width
            height: parent.height
            columnSpacing: 14
            rowSpacing: 8

            MediaModule {
                Layout.row: 0
                Layout.column: 0
                Layout.columnSpan: root.vertical ? 2 : 1
                Layout.fillWidth: root.vertical
                Layout.fillHeight: !root.vertical
                Layout.preferredHeight: root.vertical ? 80 : -1
            }
            Divider { slot: 1 }
            CalendarModule {
                id: calendar
                Layout.row: root.vertical ? 2 : 0
                Layout.column: root.vertical ? 0 : 2
                Layout.columnSpan: root.vertical ? 2 : 1
                Layout.fillWidth: root.vertical
                Layout.fillHeight: !root.vertical
                Layout.preferredHeight: root.vertical ? 100 : -1
                onActivated: root.openExpanded("calendar", calendar)
            }
            Divider { slot: 3 }
            TasksModule {
                id: tasks
                Layout.row: root.vertical ? 4 : 0
                Layout.column: root.vertical ? 0 : 4
                Layout.columnSpan: root.vertical ? 2 : 1
                Layout.fillWidth: root.vertical
                Layout.fillHeight: !root.vertical
                Layout.preferredHeight: root.vertical ? 92 : -1
                onActivated: root.openExpanded("tasks", tasks)
            }
            Divider { slot: 5 }
            FocusModule {
                Layout.row: root.vertical ? 6 : 0
                Layout.column: root.vertical ? 0 : 6
                Layout.fillWidth: root.vertical
                Layout.fillHeight: !root.vertical
                Layout.preferredHeight: root.vertical ? 96 : -1
            }
            Divider { slot: 7; visible: !root.vertical }
            NotesModule {
                Layout.row: root.vertical ? 8 : 0
                Layout.column: root.vertical ? 0 : 8
                Layout.columnSpan: root.vertical ? 2 : 1
                Layout.fillWidth: root.vertical
                Layout.fillHeight: true
                Layout.preferredHeight: root.vertical ? 150 : -1
                Layout.minimumHeight: root.vertical ? 150 : 0
            }
            Divider { slot: 9; visible: !root.vertical }
            ProfilePhotoModule {
                Layout.row: root.vertical ? 6 : 0
                Layout.column: root.vertical ? 1 : 10
                Layout.fillHeight: !root.vertical
                Layout.preferredHeight: root.vertical ? 96 : -1
            }
        }
    }

    Item {
        id: overlay
        visible: root.progress > 0
        opacity: Math.min(1, root.progress * 2.5)
        clip: true
        x: root.vertical ? 0 : root.originX * (1 - root.progress)
        y: root.vertical ? root.originY * (1 - root.progress) : 0
        width: root.vertical ? root.width : root.originWidth + (root.width - root.originWidth) * root.progress
        height: root.vertical ? root.originHeight + (root.height - root.originHeight) * root.progress : root.height

        Rectangle {
            anchors.fill: parent
            color: "#0A0A0A"
        }

        MouseArea {
            anchors.fill: parent
        }

        CalendarExpanded {
            visible: root.expandedKind === "calendar"
            x: -overlay.x
            y: -overlay.y
            width: root.width
            height: root.height
            onCloseRequested: root.expandedOpen = false
        }

        TasksExpanded {
            visible: root.expandedKind === "tasks"
            x: -overlay.x
            y: -overlay.y
            width: root.width
            height: root.height
            onCloseRequested: root.expandedOpen = false
        }
    }
}
