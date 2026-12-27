import QtQuick
import QtQuick.Layouts
import qs.components
import qs.services
import qs.ui.topbar.notch.dashboard

ColumnLayout {
    id: root
    spacing: 8

    GridLayout {
        Layout.fillWidth: true
        Layout.fillHeight: false
        columns: NotchState.verticalPanel ? 1 : 2
        columnSpacing: 8
        rowSpacing: 6

        NotchTabBar {
            id: tabBar
            Layout.fillWidth: true
        }

        AmbientBadges {
            Layout.alignment: (NotchState.verticalPanel ? Qt.AlignHCenter : Qt.AlignRight) | Qt.AlignVCenter
        }
    }

    PageLoader {
        Layout.fillWidth: true
        Layout.fillHeight: true
        index: tabBar.currentIndex
        pages: [dashboardComp, performanceComp]
    }

    Component { id: dashboardComp;   DashboardPage {} }
    Component { id: performanceComp; PerformancePage {} }
}
