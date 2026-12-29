pub const MIN_AREA: f64 = 34.0 * 26.0;
pub const MAX_TILES: usize = 300;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Frame {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Frame {
    fn max_x(&self) -> f64 {
        self.x + self.width
    }

    fn max_y(&self) -> f64 {
        self.y + self.height
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tile {
    pub item: Option<usize>,
    pub bytes: u64,
    pub other_count: usize,
    pub frame: Frame,
}

pub fn tiles(sizes: &[u64], rect: Frame, min_area: f64, max_tiles: usize) -> Vec<Tile> {
    let mut measured: Vec<(usize, u64)> = sizes.iter().copied().enumerate().filter(|(_, b)| *b > 0).collect();
    measured.sort_by(|a, b| b.1.cmp(&a.1));
    let total = measured.iter().fold(0u64, |s, (_, b)| s.saturating_add(*b));
    if total == 0 || !rect.width.is_finite() || !rect.height.is_finite() || rect.width <= 4.0 || rect.height <= 4.0 {
        return Vec::new();
    }
    let area = rect.width * rect.height;
    let mut kept: Vec<(usize, u64)> = Vec::new();
    let (mut other_bytes, mut other_count) = (0u64, 0usize);
    for &(index, bytes) in &measured {
        let share = bytes as f64 / total as f64 * area;
        if kept.len() < max_tiles.saturating_sub(1) && share >= min_area {
            kept.push((index, bytes));
        } else {
            other_bytes = other_bytes.saturating_add(bytes);
            other_count += 1;
        }
    }
    if other_count == 1 && kept.len() < measured.len() {
        kept.push(measured[kept.len()]);
        other_count = 0;
        other_bytes = 0;
    }
    let mut out: Vec<Tile> = kept.into_iter().map(|(i, bytes)| Tile { item: Some(i), bytes, other_count: 0, frame: Frame::default() }).collect();
    if other_count > 0 {
        let other = Tile { item: None, bytes: other_bytes, other_count, frame: Frame::default() };
        let at = out.iter().position(|t| t.bytes < other_bytes).unwrap_or(out.len());
        out.insert(at, other);
    }
    let values: Vec<f64> = out.iter().map(|t| t.bytes as f64).collect();
    for (tile, frame) in out.iter_mut().zip(squarify(&values, rect)) {
        tile.frame = frame;
    }
    out
}

pub fn squarify(values: &[f64], rect: Frame) -> Vec<Frame> {
    let mut result = vec![Frame::default(); values.len()];
    let Some(areas) = areas(values, rect) else { return result };
    let mut remaining = rect;
    let mut i = 0;
    while i < areas.len() {
        if remaining.width <= 0.0 || remaining.height <= 0.0 {
            let edge = Frame { x: remaining.x, y: remaining.y, width: 0.0, height: 0.0 };
            result[i..].fill(edge);
            break;
        }
        let (end, sum) = row_end(i, &areas, remaining.width.min(remaining.height));
        remaining = lay_out_row(i..end, sum, &areas, end >= areas.len(), remaining, &mut result);
        i = end;
    }
    result
}

fn areas(values: &[f64], rect: Frame) -> Option<Vec<f64>> {
    if values.is_empty() || !rect.width.is_finite() || !rect.height.is_finite() || rect.width <= 0.0 || rect.height <= 0.0 {
        return None;
    }
    if !values.iter().all(|v| v.is_finite() && *v > 0.0) {
        return None;
    }
    let total: f64 = values.iter().sum();
    let scale = rect.width * rect.height / total;
    (total.is_finite() && scale.is_finite() && scale > 0.0).then(|| values.iter().map(|v| v * scale).collect())
}

fn row_end(start: usize, areas: &[f64], side: f64) -> (usize, f64) {
    let worst = |sum: f64, low: f64, high: f64| {
        let (s2, w2) = (sum * sum, side * side);
        (w2 * high / s2).max(s2 / (w2 * low))
    };
    let (mut sum, mut low, mut high) = (areas[start], areas[start], areas[start]);
    let mut current = worst(sum, low, high);
    let mut j = start + 1;
    while j < areas.len() {
        let a = areas[j];
        let candidate = worst(sum + a, low.min(a), high.max(a));
        if candidate > current {
            break;
        }
        sum += a;
        low = low.min(a);
        high = high.max(a);
        current = candidate;
        j += 1;
    }
    (j, sum)
}

fn lay_out_row(row: std::ops::Range<usize>, sum: f64, areas: &[f64], last: bool, remaining: Frame, result: &mut [Frame]) -> Frame {
    if remaining.width >= remaining.height {
        let width = if last { remaining.width } else { remaining.width.min(sum / remaining.height) };
        let mut y = remaining.y;
        for k in row.clone() {
            let room = (remaining.max_y() - y).max(0.0);
            let height = if k == row.end - 1 { room } else if width > 0.0 { room.min(areas[k] / width) } else { 0.0 };
            result[k] = Frame { x: remaining.x, y, width, height };
            y += height;
        }
        return Frame { x: remaining.x + width, y: remaining.y, width: (remaining.width - width).max(0.0), height: remaining.height };
    }
    let height = if last { remaining.height } else { remaining.height.min(sum / remaining.width) };
    let mut x = remaining.x;
    for k in row.clone() {
        let room = (remaining.max_x() - x).max(0.0);
        let width = if k == row.end - 1 { room } else if height > 0.0 { room.min(areas[k] / height) } else { 0.0 };
        result[k] = Frame { x, y: remaining.y, width, height };
        x += width;
    }
    Frame { x: remaining.x, y: remaining.y + height, width: remaining.width, height: (remaining.height - height).max(0.0) }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOX: Frame = Frame { x: 0.0, y: 0.0, width: 600.0, height: 400.0 };

    #[test]
    fn tiles_fill_the_rect_in_proportion() {
        let t = tiles(&[600, 300, 100], BOX, MIN_AREA, MAX_TILES);
        let total: f64 = t.iter().map(|t| t.frame.width * t.frame.height).sum();
        assert!((total - 240_000.0).abs() < 1.0);
        assert!((t[0].frame.width * t[0].frame.height - 144_000.0).abs() < 1.0);
        assert_eq!(t[0].item, Some(0));
    }

    #[test]
    fn tiny_items_are_grouped() {
        let t = tiles(&[1_000_000, 1, 1, 1], BOX, MIN_AREA, MAX_TILES);
        assert_eq!(t.len(), 2);
        assert_eq!(t.iter().find(|t| t.item.is_none()).unwrap().other_count, 3);
    }

    #[test]
    fn a_single_small_item_stays_itself_and_zero_is_skipped() {
        let t = tiles(&[1_000_000, 0, 1], BOX, MIN_AREA, MAX_TILES);
        assert_eq!(t.iter().filter_map(|t| t.item).collect::<Vec<_>>(), vec![0, 2]);
        assert!(tiles(&[], BOX, MIN_AREA, MAX_TILES).is_empty());
    }
}
