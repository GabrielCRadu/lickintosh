.pragma library

function scaleOf(m) {
    var s = Number(m.scale)
    return s > 0 ? Math.round(s * 120) / 120 : 1
}

function size(m) {
    var w = Math.round(m.width / scaleOf(m))
    var h = Math.round(m.height / scaleOf(m))
    return (m.transform || 0) % 2 ? { w: h, h: w } : { w: w, h: h }
}

function placed(m) {
    return !m.disabled && (!m.mirrorOf || m.mirrorOf === "none") && m.width > 0 && m.height > 0
}

function overlaps(a, b) {
    var s = size(a), t = size(b)
    return a.x < b.x + t.w && b.x < a.x + s.w && a.y < b.y + t.h && b.y < a.y + s.h
}

function copy(list) {
    return list.map(function (m) { return Object.assign({}, m) })
}

function find(list, name) {
    for (var i = 0; i < list.length; i++)
        if (list[i].name === name)
            return list[i]
    return null
}

function normalize(list) {
    var active = list.filter(placed)
    if (!active.length)
        return list
    var x = Math.min.apply(null, active.map(function (m) { return m.x }))
    var y = Math.min.apply(null, active.map(function (m) { return m.y }))
    active.forEach(function (m) { m.x -= x; m.y -= y })
    return list
}

function toRight(m, others) {
    if (!others.length)
        return
    var edge = others.reduce(function (a, b) { return a.x + size(a).w >= b.x + size(b).w ? a : b })
    m.x = edge.x + size(edge).w
    m.y = edge.y
}

function separate(list, first) {
    var done = []
    var active = list.filter(placed)
    active.sort(function (a, b) {
        if (a.name === first) return -1
        if (b.name === first) return 1
        return a.x - b.x || a.y - b.y
    })
    active.forEach(function (m) {
        if (done.some(function (o) { return overlaps(m, o) }))
            toRight(m, done)
        done.push(m)
    })
    return normalize(list)
}

function hasOverlap(list) {
    var active = list.filter(placed)
    return active.some(function (a, i) {
        return active.slice(i + 1).some(function (b) { return overlaps(a, b) })
    })
}

function change(list, name, patch) {
    var next = copy(list)
    var m = find(next, name)
    if (!m)
        return next
    var before = find(list, name)
    var was = placed(before)
    var old = was ? size(before) : null
    Object.assign(m, patch)
    var others = next.filter(function (o) { return o !== m && placed(o) })
    if (placed(m) && (!was || patch.auto)) {
        toRight(m, others)
    } else if (was && placed(m)) {
        var now = size(m)
        others.forEach(function (o) {
            if (o.x >= before.x + old.w) o.x += now.w - old.w
            if (o.y >= before.y + old.h) o.y += now.h - old.h
        })
    }
    delete m.auto
    return separate(next, name)
}

function place(list, name, anchor, side) {
    var next = copy(list)
    var m = find(next, name)
    var a = find(next, anchor)
    if (!m || !a || !placed(m) || !placed(a))
        return next
    var s = size(m), t = size(a)
    m.x = side === "left" ? a.x - s.w : side === "right" ? a.x + t.w : a.x
    m.y = side === "up" ? a.y - s.h : side === "down" ? a.y + t.h : a.y
    var others = next.filter(function (o) { return o !== m && o !== a && placed(o) })
    var done = [a, m]
    others.forEach(function (o) {
        if (done.some(function (d) { return overlaps(o, d) }))
            toRight(o, done)
        done.push(o)
    })
    return normalize(next)
}
