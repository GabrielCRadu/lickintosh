pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io

Singleton {
    id: root

    readonly property var colorNames: ({
        "#0088ff": "blue", "#cb30e0": "purple", "#ff2d55": "pink", "#ff383c": "red",
        "#ff8d28": "orange", "#ffcc00": "yellow", "#34c759": "green", "#8e8e93": "gray"
    })
    readonly property string wanted: ShellConfig.options.appearance.tintedIcons
        ? (root.colorNames[ShellConfig.options.appearance.accentOverride] || "blue") + " " + (Theme.isLight ? "light" : "dark")
        : ""

    property string directory: ""
    property var names: ({})

    onWantedChanged: root._apply()
    Component.onCompleted: root._apply()

    function path(name) {
        return root.directory !== "" && root.names[name] === true ? "file://" + root.directory + "/" + name + ".svg" : ""
    }

    function _apply() {
        if (root.wanted === "") {
            root.directory = ""
            root.names = ({})
        } else if (!selector.running) {
            selector.applied = root.wanted
            selector.command = ["python3", Quickshell.shellDir + "/tools/tinted-icons.py", "select"].concat(root.wanted.split(" "))
            selector.running = true
        }
    }

    Process {
        id: selector
        property string applied: ""
        stdout: StdioCollector {
            onStreamFinished: {
                var lines = this.text.split("\n").filter(l => l !== "")
                if (lines.length < 2 || selector.applied !== root.wanted)
                    return
                var set = {}
                for (var i = 1; i < lines.length; i++)
                    set[lines[i]] = true
                root.names = set
                root.directory = lines[0]
            }
        }
        onExited: if (selector.applied !== root.wanted) Qt.callLater(root._apply)
    }
}
