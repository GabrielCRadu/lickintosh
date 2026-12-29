import Quickshell
import Quickshell.Hyprland
import Quickshell.Wayland
import QtQuick
import qs.services

Scope {
    id: root

    signal requested(string action)

    property var _returnTo: ({})

    function toggleDesktop() {
        var monitor = Hyprland.focusedMonitor
        if (!monitor || !monitor.activeWorkspace) return
        var current = monitor.activeWorkspace
        var desktop = "desktop-" + monitor.name
        var target
        if (current.name === desktop) {
            target = root._returnTo[monitor.name] || "1"
        } else {
            root._returnTo[monitor.name] = current.id > 0 ? String(current.id) : "name:" + current.name
            target = "name:" + desktop
        }
        Hyprland.dispatch('hl.dsp.focus({ workspace = "' + target + '" })')
    }

    GlobalShortcut {
        appid: "lickintosh"
        name: "show-desktop"
        description: "Show desktop"
        onPressed: root.toggleDesktop()
    }

    Variants {
        model: Quickshell.screens

        Scope {
            id: perScreen
            required property var modelData

            Variants {
                model: ["topLeft", "topRight", "bottomLeft", "bottomRight"]
                    .filter(function(c) { return ShellConfig.options.hotCorners[c] !== "none" })

                PanelWindow {
                    id: corner
                    required property string modelData
                    screen: perScreen.modelData
                    anchors {
                        top: corner.modelData.indexOf("top") === 0
                        bottom: corner.modelData.indexOf("bottom") === 0
                        left: corner.modelData.indexOf("Left") > 0
                        right: corner.modelData.indexOf("Right") > 0
                    }
                    implicitWidth: 2
                    implicitHeight: 2
                    color: "transparent"
                    exclusionMode: ExclusionMode.Ignore
                    WlrLayershell.layer: WlrLayer.Overlay
                    WlrLayershell.namespace: "lickintosh:hotcorner"

                    MouseArea {
                        anchors.fill: parent
                        hoverEnabled: true
                        onEntered: _delay.restart()
                        onExited: _delay.stop()
                    }

                    Timer {
                        id: _delay
                        interval: 150
                        onTriggered: root.requested(ShellConfig.options.hotCorners[corner.modelData])
                    }
                }
            }
        }
    }
}
