use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, TimeZone};

const NOISE: &[&str] = &["library", "node_modules", "caches", "deriveddata", "pods", ".git"];
const BUILD: &[&str] = &["target", "dist", "build", "bin", "obj", "out", "coverage"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Folder,
    File,
    Image,
    Video,
    Audio,
    Document,
    Book,
    Comic,
    Code,
    Archive,
    App,
}

impl Kind {
    fn accepts(self, extension: &str, is_dir: bool) -> bool {
        let list: &[&str] = match self {
            Kind::Folder => return is_dir,
            Kind::File => return !is_dir,
            Kind::Image => &["png", "jpg", "jpeg", "gif", "webp", "bmp", "svg", "heic", "tif", "tiff", "avif"],
            Kind::Video => &["mp4", "mkv", "webm", "mov", "avi", "m4v"],
            Kind::Audio => &["mp3", "flac", "ogg", "opus", "wav", "m4a", "aac"],
            Kind::Document => &["txt", "md", "pdf", "doc", "docx", "odt", "rtf", "pages"],
            Kind::Book => &["epub", "mobi", "azw3"],
            Kind::Comic => &["cbz", "cbr"],
            Kind::Code => &["rs", "py", "js", "ts", "jsx", "tsx", "c", "h", "cpp", "go", "java", "kt", "swift", "sh", "fish", "qml", "lua", "css", "html", "toml", "json", "yaml", "yml"],
            Kind::Archive => &["zip", "tar", "gz", "xz", "zst", "bz2", "7z", "rar", "tgz"],
            Kind::App => &["desktop", "appimage"],
        };
        !is_dir && list.contains(&extension)
    }
}

fn kind_named(value: &str) -> Option<Kind> {
    Some(match value {
        "folder" | "folders" | "dir" | "directory" => Kind::Folder,
        "file" | "files" => Kind::File,
        "image" | "images" | "photo" | "photos" | "picture" | "pic" => Kind::Image,
        "video" | "videos" | "movie" | "movies" => Kind::Video,
        "audio" | "music" | "sound" | "song" => Kind::Audio,
        "doc" | "docs" | "document" | "documents" | "text" => Kind::Document,
        "book" | "books" | "ebook" | "ebooks" => Kind::Book,
        "comic" | "comics" => Kind::Comic,
        "code" | "source" | "src" => Kind::Code,
        "archive" | "archives" | "zip" | "compressed" => Kind::Archive,
        "app" | "apps" | "application" | "applications" => Kind::App,
        _ => return None,
    })
}

fn extension_group(value: &str) -> Option<&'static [&'static str]> {
    Some(match value {
        "spreadsheet" | "spreadsheets" => &["xls", "xlsx", "numbers", "csv", "ods", "tsv"],
        "presentation" | "presentations" | "slides" => &["key", "ppt", "pptx", "odp"],
        "diskimage" => &["dmg", "iso", "img", "sparseimage"],
        "pdfs" => &["pdf"],
        _ => return None,
    })
}

pub fn bytes(text: &str) -> Option<u64> {
    const UNITS: [(&str, f64); 14] = [
        ("tib", 1_099_511_627_776.0),
        ("gib", 1_073_741_824.0),
        ("mib", 1_048_576.0),
        ("kib", 1024.0),
        ("tb", 1e12),
        ("gb", 1e9),
        ("mb", 1e6),
        ("kb", 1e3),
        ("t", 1e12),
        ("g", 1e9),
        ("m", 1e6),
        ("k", 1e3),
        ("b", 1.0),
        ("", 1.0),
    ];
    let (suffix, factor) = UNITS.iter().find(|(s, _)| text.ends_with(s))?;
    let number: f64 = text[..text.len() - suffix.len()].parse().ok()?;
    (number.is_finite() && number >= 0.0).then(|| (number * factor) as u64)
}

fn size_range(value: &str) -> (Option<u64>, Option<u64>) {
    if let Some((a, b)) = value.split_once("..") {
        return (bytes(a), bytes(b));
    }
    if let Some(v) = value.strip_prefix(">=") {
        return (bytes(v), None);
    }
    if let Some(v) = value.strip_prefix("<=") {
        return (None, bytes(v));
    }
    if let Some(v) = value.strip_prefix('>') {
        return (bytes(v).map(|b| b.saturating_add(1)), None);
    }
    if let Some(v) = value.strip_prefix('<') {
        return (None, bytes(v).map(|b| b.saturating_sub(1)));
    }
    match value {
        "empty" => (Some(0), Some(0)),
        "tiny" => (Some(0), Some(10_000)),
        "small" => (Some(10_001), Some(1_000_000)),
        "medium" => (Some(1_000_001), Some(100_000_000)),
        "large" => (Some(100_000_001), Some(1_000_000_000)),
        "huge" => (Some(1_000_000_001), None),
        _ => (bytes(value), bytes(value)),
    }
}

fn midnight(date: NaiveDate) -> Option<i64> {
    Local.from_local_datetime(&date.and_hms_opt(0, 0, 0)?).earliest().map(|d| d.timestamp())
}

fn day(text: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(text, "%Y-%m-%d").ok()
}

fn instant(text: &str) -> Option<i64> {
    DateTime::parse_from_rfc3339(&text.to_uppercase()).ok().map(|d| d.timestamp())
}

fn duration(text: &str) -> Option<f64> {
    let unit = match text.chars().last()? {
        'h' => 3600.0,
        'd' => 86_400.0,
        'w' => 7.0 * 86_400.0,
        'm' => 30.0 * 86_400.0,
        'y' => 365.0 * 86_400.0,
        _ => return None,
    };
    let number: f64 = text[..text.len() - 1].parse().ok()?;
    (number.is_finite() && number >= 0.0).then_some(number * unit)
}

fn date_range(value: &str, now: DateTime<Local>) -> (Option<i64>, Option<i64>) {
    if let Some((a, b)) = value.split_once("..") {
        let read = |v: &str| instant(v).or_else(|| day(v).and_then(midnight));
        return (read(a), read(b));
    }
    let today = now.date_naive();
    match value {
        "today" => return (midnight(today), None),
        "yesterday" => return (midnight(today - Duration::days(1)), midnight(today)),
        "thisweek" | "week" => return (Some(now.timestamp() - 7 * 86_400), None),
        "thismonth" | "month" => return (Some(now.timestamp() - 30 * 86_400), None),
        _ => {}
    }
    let operator: String = value.chars().take_while(|c| "<>=".contains(*c)).collect();
    if !operator.is_empty() {
        let amount = &value[operator.len()..];
        let less = operator.starts_with('<');
        if let Some(seconds) = duration(amount) {
            let edge = now.timestamp() - seconds as i64;
            return if less { (Some(edge), None) } else { (None, Some(edge)) };
        }
        if let Some(edge) = instant(amount).or_else(|| day(amount).and_then(midnight)) {
            return if less { (None, Some(edge)) } else { (Some(edge), None) };
        }
    }
    if value.len() == 4
        && let Ok(year) = value.parse::<i32>()
    {
        let start = |y| NaiveDate::from_ymd_opt(y, 1, 1).and_then(midnight);
        return (start(year), start(year.saturating_add(1)));
    }
    match day(value) {
        Some(d) => (midnight(d), midnight(d.with_ordinal(d.ordinal()).unwrap_or(d) + Duration::days(1))),
        None => (None, None),
    }
}

pub fn tokenize(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let (mut raw, mut value) = (false, String::new());
    let (mut quoted, mut escaped) = (false, false);
    for c in text.chars() {
        if c.is_whitespace() && !quoted && !escaped {
            if raw {
                out.push(std::mem::take(&mut value));
            }
            raw = false;
            continue;
        }
        raw = true;
        if escaped {
            if c != '\\' && c != '"' {
                value.push('\\');
            }
            value.push(c);
            escaped = false;
        } else if quoted && c == '\\' {
            escaped = true;
        } else if c == '"' {
            quoted = !quoted;
        } else {
            value.push(c);
        }
    }
    if escaped {
        value.push('\\');
    }
    if raw {
        out.push(value);
    }
    out
}

#[derive(Default, Debug)]
pub struct Query {
    pub terms: Vec<String>,
    pub excluded: Vec<String>,
    pub path_terms: Vec<Vec<String>>,
    pub extensions: Vec<String>,
    pub kind: Option<Kind>,
    pub size: (Option<u64>, Option<u64>),
    pub modified: (Option<i64>, Option<i64>),
    pub scope_path: Option<String>,
    pub scope_names: Vec<String>,
    pub regex: Option<regex::Regex>,
    pub invalid_regex: bool,
    pub case_sensitive: bool,
    pub include_hidden: bool,
    pub include_noise: bool,
}

impl Query {
    pub fn parse(text: &str) -> Self {
        Self::parse_at(text, Local::now())
    }

    pub fn parse_at(text: &str, now: DateTime<Local>) -> Self {
        let tokens = tokenize(text);
        let mut q = Query { case_sensitive: tokens.iter().any(|t| t.eq_ignore_ascii_case("case:")), ..Default::default() };
        let mut pattern = None;
        for token in &tokens {
            let lower = token.to_lowercase();
            if lower == "case:" || lower == "nocase:" {
                continue;
            }
            if lower.starts_with("regex:") || lower.starts_with("re:") {
                let v = token.split_once(':').map(|(_, v)| v).unwrap_or_default();
                if !v.is_empty() {
                    pattern = Some(v.to_string());
                }
                continue;
            }
            if q.filter(&lower, now) {
                continue;
            }
            if lower.starts_with("in:") && token.len() > 3 {
                let v = &token[3..];
                if v.starts_with('/') || v.starts_with('~') {
                    let home = std::env::var("HOME").unwrap_or_default();
                    q.scope_path = Some(v.replacen('~', &home, 1));
                } else {
                    q.scope_names.push(v.to_lowercase());
                }
                continue;
            }
            q.term(token);
        }
        if let Some(p) = pattern {
            match regex::RegexBuilder::new(&p).case_insensitive(!q.case_sensitive).build() {
                Ok(r) => q.regex = Some(r),
                Err(_) => q.invalid_regex = true,
            }
        }
        let mentioned: Vec<String> = q.terms.iter().chain(q.path_terms.iter().flatten()).chain(q.scope_names.iter()).map(|t| t.to_lowercase()).collect();
        q.include_hidden = mentioned.iter().any(|t| t.starts_with('.')) || q.scope_names.iter().any(|s| NOISE.contains(&s.as_str()));
        q.include_noise = mentioned.iter().any(|t| NOISE.contains(&t.as_str())) || q.scope_names.iter().any(|s| BUILD.contains(&s.as_str()));
        q
    }

    fn filter(&mut self, lower: &str, now: DateTime<Local>) -> bool {
        let value = |keys: &[&str]| keys.iter().find_map(|k| lower.strip_prefix(k).filter(|v| !v.is_empty()));
        if let Some(v) = value(&["ext:", "extension:"]) {
            self.extensions.extend(v.split([';', ',', '|']).map(|e| e.trim_matches('.').to_string()).filter(|e| !e.is_empty()));
        } else if let Some(suffix) = lower.strip_prefix("*.").filter(|s| !s.is_empty() && !s.contains('*')) {
            self.extensions.push(suffix.rsplit('.').next().unwrap_or(suffix).to_string());
            if suffix.contains('.') {
                self.terms.push(suffix.to_string());
            }
        } else if let Some(v) = value(&["kind:", "type:", "is:"]) {
            if let Some(kind) = kind_named(v) {
                self.kind = Some(kind);
            } else if let Some(group) = extension_group(v) {
                self.extensions.extend(group.iter().map(|e| e.to_string()));
            } else {
                self.extensions.push(v.to_string());
            }
        } else if let Some(v) = value(&["size:"]) {
            self.size = size_range(v);
        } else if let Some(v) = value(&["modified:", "mod:", "date:", "dm:"]) {
            self.modified = date_range(v, now);
        } else {
            return false;
        }
        true
    }

    fn term(&mut self, token: &str) {
        let folded = if self.case_sensitive { token.to_string() } else { token.to_lowercase() };
        if token.starts_with(['!', '-']) {
            let rest: String = folded.chars().skip(1).collect();
            if !rest.is_empty() {
                self.excluded.push(rest);
            }
        } else if folded.contains('/') {
            let mut parts: Vec<String> = token.to_lowercase().split('/').filter(|p| !p.is_empty()).map(str::to_string).collect();
            if self.case_sensitive
                && parts.len() > 1
                && let Some(last) = token.split('/').rfind(|p| !p.is_empty())
                && let Some(slot) = parts.last_mut()
            {
                *slot = last.to_string();
            }
            match parts.len() {
                0 => {}
                1 => self.terms.push(parts.remove(0)),
                _ => self.path_terms.push(parts),
            }
        } else if !folded.is_empty() {
            self.terms.push(folded);
        }
    }

    pub fn needs_metadata(&self) -> bool {
        self.size != (None, None) || self.modified != (None, None)
    }

    pub fn matches(&self, path: &std::path::Path, is_dir: bool, size: u64, mtime: i64) -> Option<u8> {
        let original = path.file_name()?.to_string_lossy();
        let name = if self.case_sensitive { original.to_string() } else { original.to_lowercase() };
        if self.invalid_regex || self.excluded.iter().any(|t| name.contains(t)) || !self.terms.iter().all(|t| name.contains(t)) {
            return None;
        }
        if self.regex.as_ref().is_some_and(|r| !r.is_match(&original)) {
            return None;
        }
        let extension = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        if !self.extensions.is_empty() && (is_dir || !self.extensions.contains(&extension)) {
            return None;
        }
        if self.kind.is_some_and(|k| !k.accepts(&extension, is_dir)) {
            return None;
        }
        if (self.size != (None, None) && is_dir) || self.size.0.is_some_and(|m| size < m) || self.size.1.is_some_and(|m| size > m) {
            return None;
        }
        if self.modified.0.is_some_and(|m| mtime < m) || self.modified.1.is_some_and(|m| mtime >= m) {
            return None;
        }
        let parents: Vec<String> = path.parent().map(|p| p.components().map(|c| c.as_os_str().to_string_lossy().to_lowercase()).collect()).unwrap_or_default();
        if !self.scope_names.iter().all(|s| parents.iter().any(|p| p == s)) {
            return None;
        }
        for parts in &self.path_terms {
            let (last, folders) = parts.split_last()?;
            let mut wanted = folders.iter().peekable();
            for p in &parents {
                if wanted.peek().is_some_and(|w| p.contains(w.as_str())) {
                    wanted.next();
                }
            }
            if wanted.peek().is_some() || !name.contains(last) {
                return None;
            }
        }
        Some(match self.terms.first() {
            Some(t) if &name == t => 0,
            Some(t) if name.starts_with(t.as_str()) => 1,
            _ => 2,
        })
    }

    pub fn skips(&self, name: &str) -> bool {
        (!self.include_hidden && name.starts_with('.')) || (!self.include_noise && NOISE.contains(&name.to_lowercase().as_str()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn reads_quotes_filters_and_exclusions() {
        let q = Query::parse("\"my file\" -draft ext:pdf;txt size:>1mb in:docs");
        assert_eq!(q.terms, vec!["my file"]);
        assert_eq!(q.excluded, vec!["draft"]);
        assert_eq!(q.extensions, vec!["pdf", "txt"]);
        assert_eq!(q.size, (Some(1_000_001), None));
        assert_eq!(q.scope_names, vec!["docs"]);
    }

    #[test]
    fn matches_kind_size_and_path() {
        let q = Query::parse("kind:image size:small proj/shot");
        assert!(q.matches(Path::new("/h/projects/a/shot.png"), false, 20_000, 0).is_some());
        assert!(q.matches(Path::new("/h/other/shot.png"), false, 20_000, 0).is_none());
        assert!(q.matches(Path::new("/h/projects/shot.png"), false, 5, 0).is_none());
    }

    #[test]
    fn relative_dates_split_at_the_right_edge() {
        let now = Local.with_ymd_and_hms(2026, 6, 15, 12, 0, 0).unwrap();
        let recent = Query::parse_at("modified:<7d", now);
        assert_eq!(recent.modified, (Some(now.timestamp() - 7 * 86_400), None));
        let year = Query::parse_at("date:2025", now);
        assert!(year.modified.0 < year.modified.1);
    }

    #[test]
    fn invalid_regex_matches_nothing() {
        let q = Query::parse("re:(");
        assert!(q.invalid_regex);
        assert!(q.matches(Path::new("/a"), false, 0, 0).is_none());
    }
}
