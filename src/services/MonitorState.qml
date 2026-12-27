pragma Singleton
pragma ComponentBehavior: Bound

import QtQuick
import Quickshell
import Quickshell.Io
import "monitorLayout.js" as MonitorLayout

Singleton {
    id: root

    readonly property string monitorsLuaPath: (Quickshell.env("LICKINTOSH_HYPR") || (Quickshell.env("HOME") + "/.config/hypr")) + "/hyprlua/monitors.lua"

    property var monitors: []
    property bool loading: false

    readonly property int activeCount: {
        var n = 0
        for (var i = 0; i < root.monitors.length; i++) {
            if (!root.monitors[i].disabled) n++
        }
        return n
    }

    function refresh() {
        root.loading = true
        _listProc.running = true
    }

    Process {
        id: _listProc
        command: ["hyprctl", "monitors", "all", "-j"]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    root.monitors = JSON.parse(text)
                } catch (e) {
                    root.monitors = []
                }
                root.loading = false
                if (MonitorLayout.hasOverlap(root.monitors) && root._repairs < 1) {
                    root._repairs++
                    root._commit(MonitorLayout.separate(MonitorLayout.copy(root.monitors), ""))
                }
            }
        }
    }

    property int _repairs: 0

    function _quoteLua(str) {
        return "\"" + String(str).replace(/\\/g, "\\\\").replace(/"/g, "\\\"") + "\""
    }

    function _monitorSpecToLua(m) {
        var fields = []
        fields.push("output = " + root._quoteLua(m.output))

        if (m.disabled) {
            fields.push("disabled = true")
            return "hl.monitor({ " + fields.join(", ") + " })"
        }

        fields.push("mode = " + root._quoteLua(m.mode))
        fields.push("position = " + root._quoteLua(m.position))
        fields.push("scale = " + (m.scale === "auto" ? root._quoteLua("auto") : m.scale))

        fields.push("vrr = " + (m.vrr ? 1 : 0))
        fields.push("bitdepth = " + (m.bitdepth === 10 ? 10 : 8))

        if (m.transform !== undefined && m.transform !== 0) {
            fields.push("transform = " + m.transform)
        }
        if (m.cm && m.cm !== "auto") {
            fields.push("cm = " + root._quoteLua(m.cm))
        }
        if (m.sdrbrightness !== undefined && m.sdrbrightness !== 1) {
            fields.push("sdrbrightness = " + m.sdrbrightness)
        }
        if (m.sdrsaturation !== undefined && m.sdrsaturation !== 1) {
            fields.push("sdrsaturation = " + m.sdrsaturation)
        }
        if (m.mirror && m.mirror !== "none") {
            fields.push("mirror = " + root._quoteLua(m.mirror))
        }

        return "hl.monitor({ " + fields.join(", ") + " })"
    }

    Process {
        id: _applyProc
        onExited: function(code) {
            if (code === 0) root.refresh()
        }
    }

    function _spec(m) {
        return {
            output: m.name,
            mode: m.width && m.height ? (m.width + "x" + m.height + "@" + (m.refreshRate ? m.refreshRate.toFixed(2) : "60")) : "preferred",
            position: MonitorLayout.placed(m) ? (m.x + "x" + m.y) : "auto",
            scale: MonitorLayout.scaleOf(m),
            transform: m.transform || 0,
            vrr: m.vrr ? 1 : 0,
            bitdepth: m.bitdepth === 10 ? 10 : 8,
            cm: m.cm || m.colorManagementPreset,
            sdrbrightness: m.sdrbrightness !== undefined ? m.sdrbrightness : m.sdrBrightness,
            sdrsaturation: m.sdrsaturation !== undefined ? m.sdrsaturation : m.sdrSaturation,
            mirror: m.mirror !== undefined ? m.mirror : m.mirrorOf,
            disabled: m.disabled || false
        }
    }

    function _commit(list) {
        root.monitors = list
        var calls = list.map(function(m) { return root._monitorSpecToLua(root._spec(m)) })
        _applyProc.command = ["hyprctl", "eval", calls.join("\n")]
        _applyProc.running = true
        var fallback = "hl.monitor({ output = \"\", mode = \"preferred\", position = \"auto\", scale = \"auto\" })"
        _luaFileView.setText("---@module 'hl'\n\n" + [fallback].concat(calls).join("\n") + "\n")
    }

    function applyAndPersist(spec) {
        var patch = Object.assign({}, spec)
        delete patch.output
        delete patch.position
        delete patch.mode
        if (spec.position === "auto")
            patch.auto = true
        var mode = /^(\d+)x(\d+)@([\d.]+)/.exec(spec.mode || "")
        if (mode) {
            patch.width = Number(mode[1])
            patch.height = Number(mode[2])
            patch.refreshRate = Number(mode[3])
        }
        if (patch.scale === "auto")
            patch.scale = 1
        if (patch.mirror !== undefined)
            patch.mirrorOf = patch.mirror || "none"
        root._repairs = 0
        root._commit(MonitorLayout.change(root.monitors, spec.output, patch))
    }

    function place(name, anchor, side) {
        root._repairs = 0
        root._commit(MonitorLayout.place(root.monitors, name, anchor, side))
    }

    FileView {
        id: _luaFileView
        path: root.monitorsLuaPath
    }

    function toggleDisabled(output, disabled) {
        root.applyAndPersist({ output: output, disabled: disabled })
    }

    Component.onCompleted: root.refresh()
}
