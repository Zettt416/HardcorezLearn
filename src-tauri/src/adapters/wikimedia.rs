use serde::{Deserialize, Serialize};
use std::time::Duration;

const USER_AGENT: &str = "HardcorezLearn/0.5.3 (Personal Offline Study Desk)";
const ALLOWED_SITES: &[&str] = &["wikipedia", "wikibooks"];
const ALLOWED_LANGS: &[&str] = &["en", "id", "ja", "es", "fr", "de"];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WikimediaSearchHit {
    pub site: String,
    pub lang: String,
    pub title: String,
    pub snippet: String,
    pub page_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WikimediaPreview {
    pub title: String,
    pub page_url: String,
    pub markdown_excerpt: String,
    pub chapters: Vec<String>,
}

pub fn truncate_markdown_excerpt(md: &str, max_chars: usize) -> String {
    let char_count = md.chars().count();
    if char_count <= max_chars {
        return md.to_string();
    }
    let slice: String = md.chars().take(max_chars).collect();
    let cut = slice
        .rfind('\n')
        .filter(|&pos| pos > slice.len() / 2)
        .unwrap_or(slice.len());
    let mut out = slice[..cut].trim_end().to_string();
    out.push_str("\n\n*(Preview truncated — save offline to read the full document.)*");
    out
}

pub fn validate_site_and_lang<'a>(site: &'a str, lang: &'a str) -> Result<(&'a str, &'a str), String> {
    let s = site.trim();
    let l = lang.trim();
    if !ALLOWED_SITES.contains(&s) {
        return Err(format!("Unsupported Wikimedia site '{s}'. Use 'wikipedia' or 'wikibooks'."));
    }
    if !ALLOWED_LANGS.contains(&l) {
        return Err(format!("Unsupported Wikimedia language '{l}'."));
    }
    Ok((s, l))
}

fn api_endpoint(site: &str, lang: &str) -> String {
    format!("https://{lang}.{site}.org/w/api.php")
}

pub fn page_url_for(site: &str, lang: &str, title: &str) -> String {
    format!(
        "https://{lang}.{site}.org/wiki/{}",
        title.trim().replace(' ', "_")
    )
}

fn decode_html_entities(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let after = &rest[amp + 1..];
        let Some(semi) = after.find(';') else {
            out.push('&');
            rest = after;
            continue;
        };
        // Avoid treating stray '& ... ;' across long prose as an entity.
        if semi == 0 || semi > 12 {
            out.push('&');
            rest = after;
            continue;
        }
        let ent = &after[..semi];
        let decoded = if let Some(hex) = ent.strip_prefix("#x").or_else(|| ent.strip_prefix("#X")) {
            u32::from_str_radix(hex, 16)
                .ok()
                .and_then(char::from_u32)
                .map(|c| c.to_string())
        } else if let Some(dec) = ent.strip_prefix('#') {
            dec.parse::<u32>()
                .ok()
                .and_then(char::from_u32)
                .map(|c| c.to_string())
        } else {
            match ent {
                "nbsp" => Some(" ".to_string()),
                "amp" => Some("&".to_string()),
                "lt" => Some("<".to_string()),
                "gt" => Some(">".to_string()),
                "quot" => Some("\"".to_string()),
                "apos" => Some("'".to_string()),
                "times" => Some("×".to_string()),
                "divide" => Some("÷".to_string()),
                "minus" => Some("−".to_string()),
                "ndash" => Some("–".to_string()),
                "mdash" => Some("—".to_string()),
                "hellip" => Some("…".to_string()),
                "plusmn" => Some("±".to_string()),
                "le" => Some("≤".to_string()),
                "ge" => Some("≥".to_string()),
                "ne" => Some("≠".to_string()),
                "approx" => Some("≈".to_string()),
                "rarr" => Some("→".to_string()),
                "larr" => Some("←".to_string()),
                "middot" => Some("·".to_string()),
                "sdot" => Some("⋅".to_string()),
                _ => None,
            }
        };
        if let Some(d) = decoded {
            out.push_str(&d);
            rest = &after[semi + 1..];
        } else {
            out.push('&');
            rest = after;
        }
    }
    out.push_str(rest);
    out.replace('\u{00A0}', " ")
}

fn escape_html_minimal(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn collapse_inline_spaces(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn normalize_numbered_spacing(line: &str) -> String {
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i > 0 && i + 1 < bytes.len() && bytes[i] == b'.' && bytes[i + 1].is_ascii_alphabetic() {
        format!("{}. {}", &line[..i], &line[i + 1..])
    } else {
        line.to_string()
    }
}

fn strip_html_and_decode(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        if ch == '<' {
            in_tag = true;
            continue;
        }
        if ch == '>' {
            in_tag = false;
            continue;
        }
        if !in_tag {
            out.push(ch);
        }
    }
    collapse_inline_spaces(&decode_html_entities(&out))
}

fn find_tag_close(s: &str, start: usize) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut i = start;
    let mut quote: Option<u8> = None;
    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote {
            if b == q {
                quote = None;
            }
        } else if b == b'"' || b == b'\'' {
            quote = Some(b);
        } else if b == b'>' {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn parse_open_tag_name(tag_inner: &str) -> Option<&str> {
    let trimmed = tag_inner.trim_start();
    if trimmed.is_empty() || trimmed.starts_with('/') || trimmed.starts_with('!') || trimmed.starts_with('?') {
        return None;
    }
    let end = trimmed
        .find(|c: char| c.is_ascii_whitespace() || c == '/' || c == '>')
        .unwrap_or(trimmed.len());
    if end == 0 {
        None
    } else {
        Some(&trimmed[..end])
    }
}

fn parse_close_tag_name(tag_inner: &str) -> Option<&str> {
    let trimmed = tag_inner.trim_start();
    let rest = trimmed.strip_prefix('/')?.trim_start();
    let end = rest
        .find(|c: char| c.is_ascii_whitespace() || c == '>')
        .unwrap_or(rest.len());
    if end == 0 {
        None
    } else {
        Some(&rest[..end])
    }
}

fn extract_attr<'a>(tag_inner: &'a str, attr_name: &str) -> Option<&'a str> {
    let lower = tag_inner.to_ascii_lowercase();
    let needle = attr_name.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let nbytes = needle.as_bytes();
    let mut i = 0;
    while i + nbytes.len() <= bytes.len() {
        if let Some(pos) = lower[i..].find(&needle) {
            let abs = i + pos;
            let before_ok = abs == 0 || bytes[abs - 1].is_ascii_whitespace();
            let mut cursor = abs + nbytes.len();
            if before_ok {
                while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
                    cursor += 1;
                }
                if cursor < bytes.len() && bytes[cursor] == b'=' {
                    cursor += 1;
                    while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
                        cursor += 1;
                    }
                    if cursor < bytes.len() && (bytes[cursor] == b'"' || bytes[cursor] == b'\'') {
                        let q = bytes[cursor];
                        let val_start = cursor + 1;
                        if let Some(rel_end) = tag_inner[val_start..].find(q as char) {
                            return Some(&tag_inner[val_start..val_start + rel_end]);
                        }
                    } else {
                        let val_start = cursor;
                        let rel_end = tag_inner[val_start..]
                            .find(|c: char| c.is_ascii_whitespace() || c == '>')
                            .unwrap_or(tag_inner.len() - val_start);
                        return Some(&tag_inner[val_start..val_start + rel_end]);
                    }
                }
            }
            i = abs + nbytes.len();
        } else {
            break;
        }
    }
    None
}

fn has_class_token(tag_inner: &str, token: &str) -> bool {
    let Some(cls) = extract_attr(tag_inner, "class") else {
        return false;
    };
    cls.split_ascii_whitespace()
        .any(|t| t.eq_ignore_ascii_case(token))
}

fn find_matching_close(html: &str, tag_name: &str, content_start: usize) -> Option<(usize, usize)> {
    let mut depth = 1usize;
    let mut cursor = content_start;
    while let Some(rel_lt) = html[cursor..].find('<') {
        let lt = cursor + rel_lt;
        let Some(gt) = find_tag_close(html, lt + 1) else {
            break;
        };
        let inner = &html[lt + 1..gt];
        if inner.starts_with("!--") {
            if let Some(rel_end) = html[lt + 4..].find("-->") {
                cursor = lt + 4 + rel_end + 3;
                continue;
            }
            break;
        }
        if let Some(close_name) = parse_close_tag_name(inner) {
            if close_name.eq_ignore_ascii_case(tag_name) {
                depth -= 1;
                if depth == 0 {
                    return Some((lt, gt + 1));
                }
            }
        } else if let Some(open_name) = parse_open_tag_name(inner) {
            let self_closing = inner.trim_end().ends_with('/');
            if !self_closing && open_name.eq_ignore_ascii_case(tag_name) {
                depth += 1;
            }
        }
        cursor = gt + 1;
    }
    None
}

fn is_boilerplate_table(tag_inner: &str) -> bool {
    let Some(cls) = extract_attr(tag_inner, "class") else {
        return false;
    };
    let lower = cls.to_ascii_lowercase();
    lower.split_ascii_whitespace().any(|tok| {
        matches!(
            tok,
            "navbox"
                | "ambox"
                | "mbox"
                | "tmbox"
                | "ombox"
                | "cmbox"
                | "metadata"
                | "sistersitebox"
        ) || tok.starts_with("navbox-")
            || tok.starts_with("mbox-")
    })
}

fn strip_non_content_html(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut cursor = 0usize;
    while cursor < raw.len() {
        let Some(rel_lt) = raw[cursor..].find('<') else {
            out.push_str(&raw[cursor..]);
            break;
        };
        let lt = cursor + rel_lt;
        out.push_str(&raw[cursor..lt]);

        if raw[lt..].starts_with("<!--") {
            if let Some(rel_end) = raw[lt + 4..].find("-->") {
                cursor = lt + 4 + rel_end + 3;
                continue;
            }
            break;
        }

        let Some(gt) = find_tag_close(raw, lt + 1) else {
            out.push_str(&raw[lt..]);
            break;
        };
        let inner = &raw[lt + 1..gt];
        let self_closing = inner.trim_end().ends_with('/');

        if let Some(tag_name) = parse_open_tag_name(inner) {
            let lower_name = tag_name.to_ascii_lowercase();
            let should_strip = matches!(lower_name.as_str(), "style" | "script" | "noscript")
                || (lower_name == "div"
                    && (extract_attr(inner, "id")
                        .map(|id| id.eq_ignore_ascii_case("toc"))
                        .unwrap_or(false)
                        || has_class_token(inner, "toc")))
                || (lower_name == "span"
                    && (has_class_token(inner, "mw-editsection")
                        || has_class_token(inner, "reference")))
                || (lower_name == "sup" && has_class_token(inner, "reference"))
                || (lower_name == "table" && is_boilerplate_table(inner));

            if should_strip {
                if self_closing {
                    cursor = gt + 1;
                } else if let Some((_, after_close)) = find_matching_close(raw, &lower_name, gt + 1)
                {
                    cursor = after_close;
                } else {
                    cursor = gt + 1;
                }
                continue;
            }
        }

        out.push_str(&raw[lt..=gt]);
        cursor = gt + 1;
    }
    out
}

fn map_superscript(s: &str) -> String {
    let mut chars = s.chars();
    if let (Some(ch), None) = (chars.next(), chars.next()) {
        return match ch {
            '0' => "⁰".to_string(),
            '1' => "¹".to_string(),
            '2' => "²".to_string(),
            '3' => "³".to_string(),
            '4' => "⁴".to_string(),
            '5' => "⁵".to_string(),
            '6' => "⁶".to_string(),
            '7' => "⁷".to_string(),
            '8' => "⁸".to_string(),
            '9' => "⁹".to_string(),
            'n' => "ⁿ".to_string(),
            'i' => "ⁱ".to_string(),
            _ => format!("^{ch}"),
        };
    }
    format!("^({s})")
}

fn map_subscript(s: &str) -> String {
    let mut chars = s.chars();
    if let (Some(ch), None) = (chars.next(), chars.next()) {
        return match ch {
            '0' => "₀".to_string(),
            '1' => "₁".to_string(),
            '2' => "₂".to_string(),
            '3' => "₃".to_string(),
            '4' => "₄".to_string(),
            '5' => "₅".to_string(),
            '6' => "₆".to_string(),
            '7' => "₇".to_string(),
            '8' => "₈".to_string(),
            '9' => "₉".to_string(),
            'n' => "ₙ".to_string(),
            'i' => "ᵢ".to_string(),
            'k' => "ₖ".to_string(),
            'x' => "ₓ".to_string(),
            _ => format!("_{ch}"),
        };
    }
    format!("_{s}")
}

fn is_compound_math(s: &str) -> bool {
    s.chars()
        .any(|c| c.is_whitespace() || matches!(c, '+' | '−' | '-' | '×' | '/' | '='))
}

fn is_wrapped_in_parens(s: &str) -> bool {
    if !(s.starts_with('(') && s.ends_with(')')) {
        return false;
    }
    let mut depth = 0i32;
    for (idx, ch) in s.char_indices() {
        if ch == '(' {
            depth += 1;
        } else if ch == ')' {
            depth -= 1;
            if depth == 0 && idx + ch.len_utf8() < s.len() {
                return false;
            }
        }
    }
    depth == 0
}

fn parse_mathml_children(inner: &str) -> Vec<(String, String)> {
    let mut children = Vec::new();
    let mut cursor = 0usize;
    while cursor < inner.len() {
        let Some(rel_lt) = inner[cursor..].find('<') else {
            break;
        };
        let lt = cursor + rel_lt;
        let Some(gt) = find_tag_close(inner, lt + 1) else {
            break;
        };
        let tag_inner = &inner[lt + 1..gt];
        let self_closing = tag_inner.trim_end().ends_with('/');
        if let Some(name) = parse_open_tag_name(tag_inner) {
            let lower = name.to_ascii_lowercase();
            if self_closing {
                children.push((lower, String::new()));
                cursor = gt + 1;
            } else if let Some((close_lt, after_close)) =
                find_matching_close(inner, &lower, gt + 1)
            {
                children.push((lower, inner[gt + 1..close_lt].to_string()));
                cursor = after_close;
            } else {
                cursor = gt + 1;
            }
        } else {
            cursor = gt + 1;
        }
    }
    children
}

fn render_math_children_seq(children: &[(String, String)]) -> String {
    let mut out = String::new();
    for (tag, body) in children {
        if matches!(tag.as_str(), "annotation" | "annotation-xml") {
            continue;
        }
        let piece = render_math_node(tag, body);
        if piece.is_empty() {
            continue;
        }
        let prev_char = out.chars().last();
        let next_char = piece.chars().next();
        if piece.starts_with('(') && prev_char.map(|c| c.is_ascii_digit()).unwrap_or(false) {
            out.push(' ');
        } else if let Some(pc) = prev_char {
            if matches!(pc, '×' | '÷' | '+' | '−' | '=' | '≤' | '≥' | '≠' | '≈' | '→' | '<' | '>' | '±' | '·' | ',')
                && !piece.starts_with(' ')
                && !matches!(next_char, Some(')' | ']' | ',' | '%' | '°'))
            {
                out.push(' ');
            }
        }
        if piece.starts_with('(')
            && prev_char
                .map(|c| c.is_ascii_digit() || matches!(c, '×' | '÷' | '+' | '−' | '=' | ','))
                .unwrap_or(false)
            && !out.ends_with(' ')
        {
            out.push(' ');
        }
        out.push_str(&piece);
    }
    out
}

fn render_math_node(tag: &str, body: &str) -> String {
    match tag {
        "annotation" | "annotation-xml" => String::new(),
        "mi" | "mn" | "mtext" => {
            let txt = decode_html_entities(&strip_all_tags(body));
            txt.trim().to_string()
        }
        "mo" => {
            let raw = decode_html_entities(&strip_all_tags(body));
            let op = raw.trim();
            match op {
                "=" | "+" | "−" | "-" | "×" | "÷" | "≤" | "≥" | "≠" | "≈" | "→" | "<" | ">"
                | "±" | "·" => format!(" {op} "),
                "," => ", ".to_string(),
                _ => op.to_string(),
            }
        }
        "mfrac" => {
            let kids = parse_mathml_children(body);
            if kids.len() >= 2 {
                let num = mathml_format_clean(&render_math_node(&kids[0].0, &kids[0].1));
                let den = mathml_format_clean(&render_math_node(&kids[1].0, &kids[1].1));
                if !is_compound_math(&num) && !is_compound_math(&den) {
                    format!("({num} / {den})")
                } else {
                    let wn = if is_compound_math(&num) && !is_wrapped_in_parens(&num) {
                        format!("({num})")
                    } else {
                        num
                    };
                    let wd = if is_compound_math(&den) && !is_wrapped_in_parens(&den) {
                        format!("({den})")
                    } else {
                        den
                    };
                    format!("{wn} / {wd}")
                }
            } else {
                mathml_to_text_raw(body)
            }
        }
        "msup" => {
            let kids = parse_mathml_children(body);
            if kids.len() >= 2 {
                let base = mathml_format_clean(&render_math_node(&kids[0].0, &kids[0].1));
                let exp = mathml_format_clean(&render_math_node(&kids[1].0, &kids[1].1));
                format!("{base}{}", map_superscript(&exp))
            } else {
                mathml_to_text_raw(body)
            }
        }
        "msub" => {
            let kids = parse_mathml_children(body);
            if kids.len() >= 2 {
                let base = mathml_format_clean(&render_math_node(&kids[0].0, &kids[0].1));
                let sub = mathml_format_clean(&render_math_node(&kids[1].0, &kids[1].1));
                format!("{base}{}", map_subscript(&sub))
            } else {
                mathml_to_text_raw(body)
            }
        }
        "msubsup" => {
            let kids = parse_mathml_children(body);
            if kids.len() >= 3 {
                let base = mathml_format_clean(&render_math_node(&kids[0].0, &kids[0].1));
                let sub = mathml_format_clean(&render_math_node(&kids[1].0, &kids[1].1));
                let sup = mathml_format_clean(&render_math_node(&kids[2].0, &kids[2].1));
                format!("{base}{}{}", map_subscript(&sub), map_superscript(&sup))
            } else {
                mathml_to_text_raw(body)
            }
        }
        "msqrt" => {
            let inner = mathml_format_clean(&mathml_to_text_raw(body));
            format!("√({inner})")
        }
        "mroot" => {
            let kids = parse_mathml_children(body);
            if kids.len() >= 2 {
                let base = mathml_format_clean(&render_math_node(&kids[0].0, &kids[0].1));
                let idx = mathml_format_clean(&render_math_node(&kids[1].0, &kids[1].1));
                format!("{idx}√({base})")
            } else {
                mathml_to_text_raw(body)
            }
        }
        _ => mathml_to_text_raw(body),
    }
}

fn mathml_format_clean(raw: &str) -> String {
    let mut s = collapse_inline_spaces(raw);
    for tight_after in ["( ", "[ "] {
        let rep = tight_after.trim_end();
        s = s.replace(tight_after, rep);
    }
    for tight_before in [" )", " ]", " ,", " %", " °"] {
        let rep = tight_before.trim_start();
        s = s.replace(tight_before, rep);
    }
    // Fix unary minus right at start or after opening paren / operator.
    s = s
        .replace("( − ", "(−")
        .replace("( - ", "(-")
        .replace("= − ", "= −")
        .replace("= - ", "= -")
        .replace(", − ", ", −")
        .replace(", - ", ", -");
    if let Some(rest) = s.strip_prefix("− ") {
        s = format!("−{rest}");
    } else if let Some(rest) = s.strip_prefix("- ") {
        s = format!("-{rest}");
    }
    s.trim().to_string()
}

fn mathml_to_text_raw(inner: &str) -> String {
    let kids = parse_mathml_children(inner);
    if kids.is_empty() {
        decode_html_entities(&strip_all_tags(inner))
    } else {
        render_math_children_seq(&kids)
    }
}

fn mathml_to_text(inner: &str) -> String {
    escape_html_minimal(&mathml_format_clean(&mathml_to_text_raw(inner)))
}

fn convert_mathml_blocks(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut cursor = 0usize;
    while cursor < html.len() {
        let Some(rel_lt) = html[cursor..].find('<') else {
            out.push_str(&html[cursor..]);
            break;
        };
        let lt = cursor + rel_lt;
        out.push_str(&html[cursor..lt]);
        let Some(gt) = find_tag_close(html, lt + 1) else {
            out.push_str(&html[lt..]);
            break;
        };
        let tag_inner = &html[lt + 1..gt];
        if let Some(name) = parse_open_tag_name(tag_inner) {
            if name.eq_ignore_ascii_case("math") {
                if tag_inner.trim_end().ends_with('/') {
                    cursor = gt + 1;
                    continue;
                }
                if let Some((close_lt, after_close)) =
                    find_matching_close(html, "math", gt + 1)
                {
                    let inner = &html[gt + 1..close_lt];
                    out.push_str(&mathml_to_text(inner));
                    cursor = after_close;
                    continue;
                }
            }
        }
        out.push_str(&html[lt..=gt]);
        cursor = gt + 1;
    }
    out
}

fn strip_all_tags(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut cursor = 0usize;
    while cursor < raw.len() {
        let Some(rel_lt) = raw[cursor..].find('<') else {
            out.push_str(&raw[cursor..]);
            break;
        };
        let lt = cursor + rel_lt;
        out.push_str(&raw[cursor..lt]);
        if let Some(gt) = find_tag_close(raw, lt + 1) {
            cursor = gt + 1;
        } else {
            break;
        }
    }
    out
}

fn convert_inline_html(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut cursor = 0usize;
    while cursor < raw.len() {
        let Some(rel_lt) = raw[cursor..].find('<') else {
            out.push_str(&raw[cursor..]);
            break;
        };
        let lt = cursor + rel_lt;
        out.push_str(&raw[cursor..lt]);
        let Some(gt) = find_tag_close(raw, lt + 1) else {
            out.push_str(&raw[lt..]);
            break;
        };
        let tag_inner = &raw[lt + 1..gt];
        if let Some(name) = parse_open_tag_name(tag_inner) {
            match name.to_ascii_lowercase().as_str() {
                "br" => out.push('\n'),
                "b" | "strong" => out.push_str("**"),
                "i" | "em" => out.push('*'),
                "code" | "tt" => out.push('`'),
                _ => {}
            }
        } else if let Some(name) = parse_close_tag_name(tag_inner) {
            match name.to_ascii_lowercase().as_str() {
                "b" | "strong" => out.push_str("**"),
                "i" | "em" => out.push('*'),
                "code" | "tt" => out.push('`'),
                "p" | "div" | "li" | "tr" => out.push('\n'),
                _ => {}
            }
        }
        cursor = gt + 1;
    }
    decode_html_entities(&out)
}

fn is_step_lead_line(line: &str) -> bool {
    if line.starts_with('=') {
        return true;
    }
    let lower = line.to_ascii_lowercase();
    for kw in ["jawab", "penyelesaian", "solusi", "contoh", "jadi "] {
        if lower.starts_with(kw) {
            return true;
        }
    }
    let bytes = line.as_bytes();
    let mut d = 0;
    while d < bytes.len() && bytes[d].is_ascii_digit() {
        d += 1;
    }
    if d > 0 && d + 1 < bytes.len() && bytes[d] == b'.' && (bytes[d + 1] == b' ' || bytes[d + 1].is_ascii_alphabetic()) {
        return true;
    }
    bytes.len() >= 3 && matches!(bytes[0], b'a'..=b'e' | b'A'..=b'E') && bytes[1] == b'.' && bytes[2] == b' '
}

fn clean_paragraph_lines(raw_text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in raw_text.replace("\r\n", "\n").lines() {
        let collapsed = normalize_numbered_spacing(&collapse_inline_spaces(line));
        if !collapsed.is_empty() {
            out.push(collapsed);
        }
    }
    out
}

fn format_table_block(table_inner: &str) -> Option<String> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut cursor = 0usize;
    while cursor < table_inner.len() {
        let Some(rel_lt) = table_inner[cursor..].find('<') else {
            break;
        };
        let lt = cursor + rel_lt;
        let Some(gt) = find_tag_close(table_inner, lt + 1) else {
            break;
        };
        let tag_inner = &table_inner[lt + 1..gt];
        if let Some(name) = parse_open_tag_name(tag_inner) {
            if name.eq_ignore_ascii_case("tr") {
                if let Some((tr_close, tr_after)) = find_matching_close(table_inner, "tr", gt + 1) {
                    let tr_body = &table_inner[gt + 1..tr_close];
                    let mut cells = Vec::new();
                    let mut cc = 0usize;
                    while cc < tr_body.len() {
                        let Some(c_rel_lt) = tr_body[cc..].find('<') else {
                            break;
                        };
                        let clt = cc + c_rel_lt;
                        let Some(cgt) = find_tag_close(tr_body, clt + 1) else {
                            break;
                        };
                        let c_inner = &tr_body[clt + 1..cgt];
                        if let Some(cname) = parse_open_tag_name(c_inner) {
                            let cl = cname.to_ascii_lowercase();
                            if cl == "th" || cl == "td" {
                                if let Some((cell_close, cell_after)) =
                                    find_matching_close(tr_body, &cl, cgt + 1)
                                {
                                    let cell_text = collapse_inline_spaces(&convert_inline_html(
                                        &tr_body[cgt + 1..cell_close],
                                    ))
                                    .replace('|', "\\|");
                                    cells.push(cell_text);
                                    cc = cell_after;
                                    continue;
                                }
                            }
                        }
                        cc = cgt + 1;
                    }
                    if cells.iter().any(|c| !c.is_empty()) {
                        rows.push(cells);
                    }
                    cursor = tr_after;
                    continue;
                }
            }
        }
        cursor = gt + 1;
    }

    if rows.is_empty() {
        return None;
    }
    let max_cols = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    if rows.len() >= 2 && (2..=12).contains(&max_cols) {
        let mut lines = Vec::with_capacity(rows.len() + 1);
        let fmt_row = |r: &[String]| -> String {
            let padded: Vec<String> = (0..max_cols)
                .map(|i| r.get(i).cloned().unwrap_or_default())
                .collect();
            format!("| {} |", padded.join(" | "))
        };
        lines.push(fmt_row(&rows[0]));
        let sep = vec!["---"; max_cols].join(" | ");
        lines.push(format!("| {sep} |"));
        for r in &rows[1..] {
            lines.push(fmt_row(r));
        }
        Some(lines.join("\n"))
    } else {
        let flat: Vec<String> = rows
            .into_iter()
            .flat_map(|r| r.into_iter())
            .filter(|c| !c.is_empty())
            .collect();
        if flat.is_empty() {
            None
        } else {
            Some(flat.join("\n\n"))
        }
    }
}

fn format_list_block(list_inner: &str, ordered: bool, start_num: usize) -> Vec<String> {
    let mut items = Vec::new();
    let mut num = start_num.max(1);
    let mut cursor = 0usize;
    while cursor < list_inner.len() {
        let Some(rel_lt) = list_inner[cursor..].find('<') else {
            break;
        };
        let lt = cursor + rel_lt;
        let Some(gt) = find_tag_close(list_inner, lt + 1) else {
            break;
        };
        let tag_inner = &list_inner[lt + 1..gt];
        if let Some(name) = parse_open_tag_name(tag_inner) {
            if name.eq_ignore_ascii_case("li") {
                if let Some((li_close, li_after)) = find_matching_close(list_inner, "li", gt + 1) {
                    let body = &list_inner[gt + 1..li_close];
                    let text = clean_paragraph_lines(&convert_inline_html(body)).join(" ");
                    if !text.is_empty() {
                        if ordered {
                            items.push(format!("{num}. {text}"));
                            num += 1;
                        } else {
                            items.push(format!("- {text}"));
                        }
                    }
                    cursor = li_after;
                    continue;
                }
            }
        }
        cursor = gt + 1;
    }
    items
}

fn looks_like_code_pre(tag_inner: &str, text: &str) -> bool {
    if let Some(cls) = extract_attr(tag_inner, "class") {
        let lc = cls.to_ascii_lowercase();
        if lc.contains("mw-code") || lc.contains("mw-highlight") {
            return true;
        }
    }
    let markers = [
        "{", "}", ";", "fn ", "def ", "function ", "class ", "import ", "#include", "//", "SELECT ",
    ];
    markers.iter().any(|m| text.contains(m))
}

fn dedent_lines(raw: &str) -> Vec<String> {
    let owned: Vec<String> = raw
        .replace("\r\n", "\n")
        .split('\n')
        .map(str::to_string)
        .collect();
    let min_indent = owned
        .iter()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.chars().take_while(|c| *c == ' ').count())
        .min()
        .unwrap_or(0);
    owned
        .into_iter()
        .map(|l| {
            let trimmed_end = l.trim_end();
            if trimmed_end.is_empty() {
                String::new()
            } else {
                trimmed_end
                    .chars()
                    .skip(min_indent)
                    .collect::<String>()
            }
        })
        .collect()
}

fn collect_markdown_blocks(html: &str, out: &mut Vec<String>) {
    let mut cursor = 0usize;
    while cursor < html.len() {
        let Some(rel_lt) = html[cursor..].find('<') else {
            let tail = clean_paragraph_lines(&convert_inline_html(&html[cursor..]));
            if !tail.is_empty() {
                out.push(tail.join("\n"));
            }
            break;
        };
        let lt = cursor + rel_lt;
        let between = &html[cursor..lt];
        if !between.trim().is_empty() {
            let lines = clean_paragraph_lines(&convert_inline_html(between));
            if !lines.is_empty() {
                out.push(lines.join("\n"));
            }
        }
        let Some(gt) = find_tag_close(html, lt + 1) else {
            break;
        };
        let tag_inner = &html[lt + 1..gt];
        let self_closing = tag_inner.trim_end().ends_with('/');
        let Some(name) = parse_open_tag_name(tag_inner) else {
            cursor = gt + 1;
            continue;
        };
        let lower = name.to_ascii_lowercase();

        if self_closing || matches!(lower.as_str(), "br" | "hr" | "img" | "meta" | "link" | "input") {
            cursor = gt + 1;
            continue;
        }

        let Some((close_lt, after_close)) = find_matching_close(html, &lower, gt + 1) else {
            cursor = gt + 1;
            continue;
        };
        let body = &html[gt + 1..close_lt];

        match lower.as_str() {
            "h1" | "h2" | "h3" | "h4" => {
                let heading_text = collapse_inline_spaces(&convert_inline_html(body));
                let h_lower = heading_text.to_ascii_lowercase();
                if !heading_text.is_empty() && h_lower != "daftar isi" && h_lower != "contents" {
                    let prefix = match lower.as_str() {
                        "h1" | "h2" => "##",
                        "h3" => "###",
                        _ => "####",
                    };
                    out.push(format!("{prefix} {heading_text}"));
                }
            }
            "table" => {
                if let Some(tbl) = format_table_block(body) {
                    out.push(tbl);
                }
            }
            "ul" => {
                let items = format_list_block(body, false, 1);
                if !items.is_empty() {
                    out.push(items.join("\n"));
                }
            }
            "ol" => {
                let start = extract_attr(tag_inner, "start")
                    .and_then(|s| s.parse::<usize>().ok())
                    .unwrap_or(1);
                let items = format_list_block(body, true, start);
                if !items.is_empty() {
                    out.push(items.join("\n"));
                }
            }
            "blockquote" => {
                let text = clean_paragraph_lines(&convert_inline_html(body)).join(" ");
                if !text.is_empty() {
                    out.push(format!("> {text}"));
                }
            }
            "pre" => {
                let decoded = decode_html_entities(&strip_all_tags(body));
                let lines: Vec<String> = dedent_lines(&decoded);
                let trimmed_lines: Vec<String> = lines
                    .into_iter()
                    .filter(|l| !l.trim().is_empty())
                    .collect();
                if !trimmed_lines.is_empty() {
                    if looks_like_code_pre(tag_inner, &decoded) {
                        out.push(format!("```\n{}\n```", trimmed_lines.join("\n")));
                    } else {
                        out.push(
                            trimmed_lines
                                .into_iter()
                                .map(|l| l.trim().to_string())
                                .collect::<Vec<_>>()
                                .join("\n"),
                        );
                    }
                }
            }
            "p" | "dt" | "dd" => {
                let lines = clean_paragraph_lines(&convert_inline_html(body));
                if !lines.is_empty() {
                    // Preserve intentional breaks inside a <p> (e.g. step-by-step math or <br>).
                    let mut group = Vec::new();
                    for line in lines {
                        if !group.is_empty() && is_step_lead_line(&line) {
                            out.push(group.join("\n"));
                            group.clear();
                        }
                        group.push(line);
                    }
                    if !group.is_empty() {
                        out.push(group.join("\n"));
                    }
                }
            }
            _ => {
                // Unwrap generic containers like <div class="mw-heading mw-heading2">.
                collect_markdown_blocks(body, out);
            }
        }

        cursor = after_close;
    }
}

pub fn mediawiki_html_to_markdown(title: &str, page_url: &str, raw_html: &str) -> String {
    let cleaned = strip_non_content_html(raw_html);
    let with_math = convert_mathml_blocks(&cleaned);

    let mut blocks = Vec::new();
    collect_markdown_blocks(&with_math, &mut blocks);

    let mut out = Vec::with_capacity(blocks.len() + 3);
    out.push(format!("# {}", title.trim()));
    out.push(format!(
        "*Source: Wikimedia ({page_url}) · License: CC BY-SA 4.0*"
    ));
    for b in blocks {
        let t = b.trim();
        if !t.is_empty() {
            out.push(t.to_string());
        }
    }
    out.join("\n\n").trim().to_string() + "\n"
}

pub fn mediawiki_extract_to_markdown(title: &str, page_url: &str, extract: &str) -> String {
    let mut blocks = Vec::new();
    blocks.push(format!("# {}", title.trim()));
    blocks.push(format!(
        "*Source: Wikimedia ({page_url}) · License: CC BY-SA 4.0*"
    ));

    let mut eq_group: Vec<String> = Vec::new();
    let flush_eq = |eq_group: &mut Vec<String>, blocks: &mut Vec<String>| {
        if !eq_group.is_empty() {
            blocks.push(eq_group.join("\n"));
            eq_group.clear();
        }
    };

    for raw_line in extract.replace("\r\n", "\n").lines() {
        let collapsed = normalize_numbered_spacing(&collapse_inline_spaces(raw_line));
        if collapsed.is_empty() {
            flush_eq(&mut eq_group, &mut blocks);
            continue;
        }
        if let Some(h) = collapsed
            .strip_prefix("====")
            .and_then(|s| s.strip_suffix("===="))
        {
            flush_eq(&mut eq_group, &mut blocks);
            blocks.push(format!("#### {}", h.trim()));
        } else if let Some(h) = collapsed
            .strip_prefix("===")
            .and_then(|s| s.strip_suffix("==="))
        {
            flush_eq(&mut eq_group, &mut blocks);
            blocks.push(format!("### {}", h.trim()));
        } else if let Some(h) = collapsed
            .strip_prefix("==")
            .and_then(|s| s.strip_suffix("=="))
        {
            flush_eq(&mut eq_group, &mut blocks);
            blocks.push(format!("## {}", h.trim()));
        } else if collapsed.starts_with('=') {
            eq_group.push(collapsed);
        } else {
            flush_eq(&mut eq_group, &mut blocks);
            blocks.push(collapsed);
        }
    }
    flush_eq(&mut eq_group, &mut blocks);
    blocks.join("\n\n").trim().to_string() + "\n"
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

pub fn parse_wikimedia_source_header(md: &str) -> Option<(String, String, String)> {
    for line in md.lines().take(6) {
        let Some(rest) = line.trim().strip_prefix("*Source: Wikimedia (https://") else {
            continue;
        };
        let Some(url_end) = rest.find(')') else {
            continue;
        };
        let url_body = &rest[..url_end];
        let Some((host, path)) = url_body.split_once(".org/wiki/") else {
            continue;
        };
        let Some((lang, site)) = host.split_once('.') else {
            continue;
        };
        let Ok((valid_site, valid_lang)) = validate_site_and_lang(site, lang) else {
            continue;
        };
        let title = percent_decode(path).replace('_', " ").trim().to_string();
        if !title.is_empty() {
            return Some((valid_site.to_string(), valid_lang.to_string(), title));
        }
    }
    None
}

pub fn parse_search_json(
    site: &str,
    lang: &str,
    raw_json: &str,
) -> Result<Vec<WikimediaSearchHit>, String> {
    validate_site_and_lang(site, lang)?;
    let root: serde_json::Value = serde_json::from_str(raw_json)
        .map_err(|e| format!("Failed to parse Wikimedia search JSON: {e}"))?;
    let Some(items) = root
        .get("query")
        .and_then(|q| q.get("search"))
        .and_then(|s| s.as_array())
    else {
        return Ok(Vec::new());
    };

    let mut out = Vec::new();
    for item in items {
        let title = item
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if title.is_empty() {
            continue;
        }
        let raw_snip = item
            .get("snippet")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        out.push(WikimediaSearchHit {
            site: site.to_string(),
            lang: lang.to_string(),
            page_url: page_url_for(site, lang, &title),
            title,
            snippet: strip_html_and_decode(raw_snip),
        });
    }
    Ok(out)
}

fn build_client(timeout_secs: u64) -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(timeout_secs))
        .build()
        .map_err(|e| format!("Failed to initialize Wikimedia HTTP client: {e}"))
}

pub async fn search_topics(
    site: &str,
    lang: &str,
    query: &str,
) -> Result<Vec<WikimediaSearchHit>, String> {
    let (s, l) = validate_site_and_lang(site, lang)?;
    let q = query.trim();
    if q.is_empty() {
        return Ok(Vec::new());
    }
    let client = build_client(15)?;
    let resp = client
        .get(api_endpoint(s, l))
        .query(&[
            ("action", "query"),
            ("list", "search"),
            ("srsearch", q),
            ("srlimit", "12"),
            ("format", "json"),
        ])
        .send()
        .await
        .map_err(|e| format!("Network error searching {s}: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Wikimedia API returned HTTP {}.", resp.status()));
    }
    let text = resp
        .text()
        .await
        .map_err(|e| format!("Failed to read Wikimedia search response: {e}"))?;
    parse_search_json(s, l, &text)
}

fn is_noisy_subpage(title: &str) -> bool {
    let lower = title.to_ascii_lowercase();
    if lower.ends_with('/') {
        return true;
    }
    for skip in [
        "/cover",
        "/contributor",
        "/print version",
        "/printable version",
        "/contents",
        "/authors",
        "/license",
        "/answers",
        "/appendix",
    ] {
        if lower.contains(skip) {
            return true;
        }
    }
    false
}

pub async fn list_wikibook_chapters(
    lang: &str,
    book_prefix: &str,
    max_chapters: usize,
) -> Result<Vec<String>, String> {
    let (_, l) = validate_site_and_lang("wikibooks", lang)?;
    let root_title = book_prefix.trim().trim_end_matches('/');
    if root_title.is_empty() {
        return Err("Book title is required.".into());
    }
    let cap = max_chapters.clamp(1, 45);
    let prefix = format!("{root_title}/");
    let limit_str = (cap + 10).min(60).to_string();

    let client = build_client(18)?;
    let resp = client
        .get(api_endpoint("wikibooks", l))
        .query(&[
            ("action", "query"),
            ("list", "allpages"),
            ("apprefix", prefix.as_str()),
            ("aplimit", limit_str.as_str()),
            ("format", "json"),
        ])
        .send()
        .await
        .map_err(|e| format!("Network error listing Wikibooks chapters: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Wikibooks API returned HTTP {}.", resp.status()));
    }
    let val: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| format!("Failed to parse Wikibooks chapter list: {e}"))?;

    let mut chapters = vec![root_title.to_string()];
    if let Some(pages) = val
        .get("query")
        .and_then(|q| q.get("allpages"))
        .and_then(|p| p.as_array())
    {
        for p in pages {
            let Some(t) = p.get("title").and_then(|v| v.as_str()) else {
                continue;
            };
            if t == root_title || is_noisy_subpage(t) {
                continue;
            }
            chapters.push(t.to_string());
            if chapters.len() >= cap {
                break;
            }
        }
    }
    Ok(chapters)
}

pub async fn fetch_page_markdown(
    site: &str,
    lang: &str,
    title: &str,
) -> Result<Option<String>, String> {
    let (s, l) = validate_site_and_lang(site, lang)?;
    let t = title.trim();
    if t.is_empty() {
        return Ok(None);
    }
    let client = build_client(20)?;

    // Prefer structured MediaWiki HTML parse so MathML fractions, tables, and paragraphs stay intact.
    if let Ok(resp) = client
        .get(api_endpoint(s, l))
        .query(&[
            ("action", "parse"),
            ("page", t),
            ("prop", "text"),
            ("redirects", "1"),
            ("disableeditsection", "1"),
            ("format", "json"),
        ])
        .send()
        .await
    {
        if resp.status().is_success() {
            if let Ok(val) = resp.json::<serde_json::Value>().await {
                if let Some(html) = val
                    .get("parse")
                    .and_then(|p| p.get("text"))
                    .and_then(|tx| tx.get("*"))
                    .and_then(|v| v.as_str())
                {
                    let resolved_title = val
                        .get("parse")
                        .and_then(|p| p.get("title"))
                        .and_then(|v| v.as_str())
                        .unwrap_or(t);
                    let url = page_url_for(s, l, resolved_title);
                    let md = mediawiki_html_to_markdown(resolved_title, &url, html);
                    let body_len = md
                        .lines()
                        .skip(2)
                        .flat_map(|line| line.chars())
                        .filter(|c| !c.is_whitespace())
                        .count();
                    if body_len >= 80 {
                        return Ok(Some(md));
                    }
                }
            }
        }
    }

    // Fallback to plain-text extracts if action=parse is unavailable or empty.
    let resp = client
        .get(api_endpoint(s, l))
        .query(&[
            ("action", "query"),
            ("prop", "extracts"),
            ("explaintext", "1"),
            ("redirects", "1"),
            ("titles", t),
            ("format", "json"),
        ])
        .send()
        .await
        .map_err(|e| format!("Network error fetching Wikimedia page '{t}': {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Wikimedia returned HTTP {} for '{t}'.", resp.status()));
    }
    let val: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| format!("Failed to parse Wikimedia extract JSON: {e}"))?;
    let Some(pages) = val
        .get("query")
        .and_then(|q| q.get("pages"))
        .and_then(|p| p.as_object())
    else {
        return Ok(None);
    };
    let Some(page) = pages.values().next() else {
        return Ok(None);
    };
    let extract = page
        .get("extract")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    if extract.chars().count() < 100 {
        return Ok(None);
    }
    let resolved_title = page.get("title").and_then(|v| v.as_str()).unwrap_or(t);
    let url = page_url_for(s, l, resolved_title);
    Ok(Some(mediawiki_extract_to_markdown(
        resolved_title,
        &url,
        extract,
    )))
}

pub async fn preview_topic(
    site: &str,
    lang: &str,
    title: &str,
) -> Result<WikimediaPreview, String> {
    let (s, l) = validate_site_and_lang(site, lang)?;
    let chapters = if s == "wikibooks" {
        list_wikibook_chapters(l, title, 18).await.unwrap_or_default()
    } else {
        Vec::new()
    };

    let mut markdown = fetch_page_markdown(s, l, title).await?;
    if markdown.is_none() && chapters.len() > 1 {
        markdown = fetch_page_markdown(s, l, &chapters[1]).await?;
    }

    let markdown_excerpt = markdown
        .map(|md| truncate_markdown_excerpt(&md, 2400))
        .unwrap_or_default();

    Ok(WikimediaPreview {
        title: title.trim().to_string(),
        page_url: page_url_for(s, l, title),
        markdown_excerpt,
        chapters,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mediawiki_extract_converts_headings_to_markdown() {
        let raw = "== Overview ==\n\nSome text.\n\n=== Details ===\nMore.\n\n==== Sub ====\nEnd.";
        let md = mediawiki_extract_to_markdown(
            "Cryptography",
            "https://en.wikibooks.org/wiki/Cryptography",
            raw,
        );
        assert!(md.starts_with("# Cryptography"));
        assert!(md.contains("## Overview"));
        assert!(md.contains("### Details"));
        assert!(md.contains("#### Sub"));
        assert!(md.contains("CC BY-SA 4.0"));
    }

    #[test]
    fn parse_search_json_strips_html_tags_and_builds_urls() {
        let sample = r#"{"query":{"search":[
            {"title":"Linear Algebra","snippet":"<span class=\"searchmatch\">Linear</span> algebra &amp; vectors."}
        ]}}"#;
        let hits = parse_search_json("wikibooks", "en", sample).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].title, "Linear Algebra");
        assert_eq!(hits[0].snippet, "Linear algebra & vectors.");
        assert_eq!(
            hits[0].page_url,
            "https://en.wikibooks.org/wiki/Linear_Algebra"
        );
    }

    #[test]
    fn validates_strict_wikimedia_site_and_lang_allowlist() {
        assert!(validate_site_and_lang("wikipedia", "id").is_ok());
        assert!(validate_site_and_lang("wikibooks", "en").is_ok());
        assert!(validate_site_and_lang("evil.com", "en").is_err());
        assert!(validate_site_and_lang("wikipedia", "xx").is_err());
    }

    #[test]
    fn truncate_markdown_excerpt_preserves_clean_boundaries() {
        let short = "# Hello\n\nShort text.";
        assert_eq!(truncate_markdown_excerpt(short, 100), short);

        let long = format!("# Title\n\n{}\n\n{}", "Line one text.".repeat(20), "Line two text.".repeat(20));
        let cut = truncate_markdown_excerpt(&long, 320);
        assert!(cut.contains("Preview truncated"));
        assert!(cut.len() < long.len());
    }

    #[test]
    fn mediawiki_html_converts_mathml_fractions_subscripts_and_exponents() {
        let html = r#"
<p><math><semantics><mrow>
<mfrac><mrow><mi>u</mi><mi>n</mi><mi>t</mi><mi>u</mi><mi>n</mi><mi>g</mi></mrow><mrow><mi>h</mi><mi>a</mi><mi>r</mi><mi>g</mi><mi>a</mi></mrow></mfrac>
<mo>&#xD7;</mo><mn>100</mn><mi mathvariant="normal">%</mi>
</mrow><annotation encoding="application/x-tex">\frac{untung}{harga}</annotation></semantics></math></p>
<p><math><msub><mi>U</mi><mn>2</mn></msub><mo>=</mo><mi>a</mi><msup><mi>r</mi><mrow><mi>n</mi><mo>−</mo><mn>1</mn></mrow></msup></math></p>
<p><math><msqrt><mrow><msup><mi>a</mi><mn>2</mn></msup><mo>+</mo><msup><mi>b</mi><mn>2</mn></msup></mrow></msqrt></math></p>
<p>Inequality: <math><mi>a</mi><mo>&lt;</mo><mi>b</mi></math></p>
"#;
        let md = mediawiki_html_to_markdown("Math", "https://id.wikibooks.org/wiki/Math", html);
        assert!(md.contains("(untung / harga) × 100%"), "got: {md}");
        assert!(!md.contains("\\frac"), "annotation leaked: {md}");
        assert!(md.contains("U₂ = ar^(n − 1)"), "got: {md}");
        assert!(md.contains("√(a² + b²)"), "got: {md}");
        assert!(md.contains("a < b"), "inequality stripped: {md}");
    }

    #[test]
    fn mediawiki_html_converts_tables_lists_and_strips_toc_and_navbox() {
        let html = r#"
<div id="toc" class="toc"><h2>Daftar isi</h2><ul><li>Should vanish</li></ul></div>
<div class="mw-heading mw-heading2"><h2>Topik</h2></div>
<table class="wikitable"><tr><th>Bruto</th><th>Netto</th></tr><tr><td>100</td><td>98</td></tr></table>
<table class="navbox"><tr><td>Nested <table><tr><td>Junk</td></tr></table></td></tr></table>
<ul><li>Satu</li><li>Dua</li></ul>
<ol start="5"><li>Lima</li><li>Enam</li></ol>
<pre>    = 73 kg – 71,5 kg
    = 1,5 kg</pre>
<pre class="mw-code">fn main() { println!("hi"); }</pre>
"#;
        let md = mediawiki_html_to_markdown("Test", "https://id.wikibooks.org/wiki/Test", html);
        assert!(!md.contains("Should vanish"), "toc leaked: {md}");
        assert!(!md.contains("Junk"), "navbox leaked: {md}");
        assert!(md.contains("## Topik"), "got: {md}");
        assert!(md.contains("| Bruto | Netto |\n| --- | --- |\n| 100 | 98 |"), "got: {md}");
        assert!(md.contains("- Satu\n- Dua"), "got: {md}");
        assert!(md.contains("5. Lima\n6. Enam"), "got: {md}");
        assert!(md.contains("= 73 kg – 71,5 kg\n= 1,5 kg"), "math pre mangled: {md}");
        assert!(md.contains("```\nfn main() { println!(\"hi\"); }\n```"), "code pre missing: {md}");
    }

    #[test]
    fn mediawiki_extract_separates_paragraphs_and_normalizes_numbered_items() {
        let raw = "1.Hamidah membeli barang.\nJawab:\nx = 15\n= 15%\n2.Nuril membeli buku.";
        let md = mediawiki_extract_to_markdown("Soal", "https://id.wikibooks.org/wiki/Soal", raw);
        assert!(md.contains("1. Hamidah membeli barang.\n\nJawab:\n\nx = 15\n\n= 15%\n\n2. Nuril membeli buku."), "got: {md}");
    }

    #[test]
    fn parse_wikimedia_source_header_extracts_site_lang_and_decoded_title() {
        let md = "# Aritmatika\n\n*Source: Wikimedia (https://id.wikibooks.org/wiki/Subjek:Matematika/Materi:Aritmatika%20Sosial) · License: CC BY-SA 4.0*\n";
        let parsed = parse_wikimedia_source_header(md).unwrap();
        assert_eq!(parsed.0, "wikibooks");
        assert_eq!(parsed.1, "id");
        assert_eq!(parsed.2, "Subjek:Matematika/Materi:Aritmatika Sosial");
        assert!(parse_wikimedia_source_header("# Local doc\nNo header").is_none());
    }
}
