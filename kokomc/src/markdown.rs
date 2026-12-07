//! Minimal markdown to styled lines for the GUI mod-details pane. Slint text
//! has no inline spans, so the output is one styled line per source line:
//! headings, bullets, code and plain. Inline markers (**bold**, `code`,
//! [text](url), images) are flattened to their text. Not a full renderer on
//! purpose: readme bodies only need to be readable, not pretty.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineKind {
    Heading,
    Bullet,
    Code,
    Plain,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MdLine {
    pub kind: LineKind,
    pub text: String,
}

fn inline(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut image = false;
    while let Some(c) = chars.next() {
        match c {
            // [text](url) keeps its visible text. ![alt](url) is dropped
            // whole: alt text is a file name, not prose. A lone ! stays.
            '!' if chars.peek() == Some(&'[') => image = true,
            '[' => {
                let mut label = String::new();
                let mut depth = 1;
                for c2 in chars.by_ref() {
                    match c2 {
                        '[' => {
                            depth += 1;
                            label.push(c2);
                        }
                        ']' => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                            label.push(c2);
                        }
                        _ => label.push(c2),
                    }
                }
                // Swallow a following (url).
                if chars.peek() == Some(&'(') {
                    let mut d = 0;
                    for c2 in chars.by_ref() {
                        match c2 {
                            '(' => d += 1,
                            ')' => {
                                d -= 1;
                                if d == 0 {
                                    break;
                                }
                            }
                            _ => {}
                        }
                    }
                }
                if !image {
                    // A label can hold more markup, e.g. an image inside a link.
                    out.push_str(&inline(&label));
                }
                image = false;
            }
            '*' | '_' | '~' | '`' => {
                // Run of markers: skip the whole run.
                while chars.peek() == Some(&c) {
                    chars.next();
                }
            }
            '<' => {
                // Raw HTML tag: drop it.
                for c2 in chars.by_ref() {
                    if c2 == '>' {
                        break;
                    }
                }
            }
            _ => out.push(c),
        }
    }
    decode_entities(out.trim())
}

fn decode_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    s.replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
        .trim()
        .to_string()
}

pub fn to_lines(md: &str) -> Vec<MdLine> {
    let mut out = Vec::new();
    let mut in_fence = false;
    for raw in md.lines() {
        let line = raw.trim_end();
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            out.push(MdLine {
                kind: LineKind::Code,
                text: line.to_string(),
            });
            continue;
        }
        let t = line.trim_start();
        let (kind, rest) = if let Some(h) = t.strip_prefix('#') {
            let h = h.trim_start_matches('#').trim_start();
            (LineKind::Heading, h)
        } else if let Some(b) = t
            .strip_prefix("- ")
            .or_else(|| t.strip_prefix("* "))
            .or_else(|| t.strip_prefix("+ "))
        {
            (LineKind::Bullet, b)
        } else {
            (LineKind::Plain, t)
        };
        let text = inline(rest);
        // Blank lines only separate; they are not rendered.
        if text.is_empty() {
            continue;
        }
        out.push(MdLine { kind, text });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_inside_link_vanishes() {
        let ls = to_lines("[![Essential](https://x/y.png)](https://z) Host with us");
        assert_eq!(ls[0].text, "Host with us");
        let ls = to_lines("[link [inner]](u) end");
        assert_eq!(ls[0].text, "link inner end");
    }

    #[test]
    fn images_dropped_entities_decoded_bang_kept() {
        let ls = to_lines("![Mod Banner](https://x/y.png)\nThank you!&nbsp;mas.to &amp; more");
        assert_eq!(ls.len(), 1);
        assert_eq!(ls[0].text, "Thank you! mas.to & more");
    }

    #[test]
    fn headings_bullets_code() {
        let ls = to_lines("# Title\n\n- **one** thing\n- [two](https://x)\n\n```\ncode `line`\n```\n\nplain **bold** and `code`");
        assert_eq!(
            ls[0],
            MdLine {
                kind: LineKind::Heading,
                text: "Title".into()
            }
        );
        assert_eq!(
            ls[1],
            MdLine {
                kind: LineKind::Bullet,
                text: "one thing".into()
            }
        );
        assert_eq!(
            ls[2],
            MdLine {
                kind: LineKind::Bullet,
                text: "two".into()
            }
        );
        assert_eq!(
            ls[3],
            MdLine {
                kind: LineKind::Code,
                text: "code `line`".into()
            }
        );
        assert_eq!(
            ls[4],
            MdLine {
                kind: LineKind::Plain,
                text: "plain bold and code".into()
            }
        );
    }

    #[test]
    fn images_and_html_drop_cleanly() {
        let ls = to_lines("![alt](img.png) text <br> more");
        assert_eq!(ls[0].text, "text  more");
    }
}
