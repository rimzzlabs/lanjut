//! The document of a copy as HTML, as the web app's editor copies it, for the
//! programs that keep bold, italic, links, and lists.

use std::fmt::Write as _;

use lanjut_core::links::safe_href;
use serde_json::Value;

fn escaped(text: &str) -> String {
    let mut written = String::with_capacity(text.len());
    for letter in text.chars() {
        match letter {
            '&' => written.push_str("&amp;"),
            '<' => written.push_str("&lt;"),
            '>' => written.push_str("&gt;"),
            '"' => written.push_str("&quot;"),
            '\0' => {}
            letter => written.push(letter),
        }
    }
    written
}

fn children(node: &Value) -> impl Iterator<Item = &Value> {
    node["content"].as_array().into_iter().flatten()
}

/// The tags around a text, the link outside: the name, and the whole tag. Only
/// an address that a field takes makes a link.
fn tags(text: &Value) -> Vec<(&'static str, String)> {
    let marks = || text["marks"].as_array().into_iter().flatten();
    let has = |name: &str| marks().any(|mark| mark["type"] == name);
    let link = marks().find(|mark| mark["type"] == "link");
    let href = link.and_then(|link| safe_href(link["attrs"]["href"].as_str()?));
    let link = href.map(|href| {
        let href = escaped(&href);
        let tag = format!("<a target=\"_blank\" rel=\"noopener noreferrer\" href=\"{href}\">");
        ("a", tag)
    });
    let bold = has("bold").then(|| ("strong", "<strong>".to_owned()));
    let italic = has("italic").then(|| ("em", "<em>".to_owned()));
    [link, bold, italic].into_iter().flatten().collect()
}

fn close(open: &mut Vec<(&'static str, String)>, keep: usize, html: &mut String) {
    for (name, _) in open.drain(keep..).rev() {
        let _ = write!(html, "</{name}>");
    }
}

/// The texts of a paragraph. Two texts share the tags that they both have.
fn write_line(node: &Value, html: &mut String) {
    let mut open: Vec<(&'static str, String)> = Vec::new();
    for text in children(node) {
        let tags = tags(text);
        let same = open.iter().zip(&tags).take_while(|(a, b)| a == b).count();
        close(&mut open, same, html);
        for tag in tags.into_iter().skip(same) {
            html.push_str(&tag.1);
            open.push(tag);
        }
        html.push_str(&escaped(text["text"].as_str().unwrap_or_default()));
    }
    close(&mut open, 0, html);
}

fn write_block(node: &Value, html: &mut String) {
    let (start, end) = match node["type"].as_str() {
        Some("bulletList") => ("<ul>".to_owned(), "</ul>"),
        Some("orderedList") => match node["attrs"]["start"].as_u64() {
            None | Some(1) => ("<ol>".to_owned(), "</ol>"),
            Some(start) => (format!("<ol start=\"{start}\">"), "</ol>"),
        },
        Some("listItem") => ("<li>".to_owned(), "</li>"),
        _ => {
            html.push_str("<p>");
            write_line(node, html);
            html.push_str("</p>");
            return;
        }
    };
    html.push_str(&start);
    for child in children(node) {
        write_block(child, html);
    }
    html.push_str(end);
}

/// The HTML of a document, with nothing around it.
pub fn of_doc(doc: &Value) -> String {
    let mut html = String::new();
    for block in children(doc) {
        write_block(block, &mut html);
    }
    html
}

#[cfg(test)]
mod tests {
    use super::*;
    use lanjut_core::rich_edit::RichText;
    use serde_json::json;

    fn text(words: &str, marks: &Value) -> Value {
        json!({ "type": "text", "text": words, "marks": marks })
    }

    fn line(texts: &[Value]) -> Value {
        json!({ "type": "doc", "content": [{ "type": "paragraph", "content": texts }] })
    }

    #[test]
    fn marks_stand_around_their_words() {
        let bold = json!({ "type": "bold" });
        let link = json!({ "type": "link", "attrs": { "href": "https://a.example" } });
        let doc = line(&[
            text("One ", &json!([])),
            text("two ", &json!([bold])),
            text("three", &json!([bold, { "type": "italic" }])),
            text(" four", &json!([link])),
            text(" five", &json!([bold, link])),
        ]);
        assert_eq!(
            of_doc(&doc),
            "<p>One <strong>two <em>three</em></strong><a target=\"_blank\" \
             rel=\"noopener noreferrer\" href=\"https://a.example\"> four\
             <strong> five</strong></a></p>"
        );
    }

    #[test]
    fn a_list_holds_its_items_and_the_lists_in_them() {
        let item = |words: &str, inner: Value| {
            let line = json!({ "type": "paragraph", "content": [text(words, &json!([]))] });
            let content = if inner.is_null() {
                json!([line])
            } else {
                json!([line, inner])
            };
            json!({ "type": "listItem", "content": content })
        };
        let inner = json!({
            "type": "orderedList", "attrs": { "start": 3 }, "content": [item("in", Value::Null)],
        });
        let doc = json!({
            "type": "doc", "content": [{ "type": "bulletList", "content": [item("out", inner)] }],
        });
        assert_eq!(
            of_doc(&doc),
            "<ul><li><p>out</p><ol start=\"3\"><li><p>in</p></li></ol></li></ul>"
        );
    }

    #[test]
    fn no_text_can_write_html_of_its_own() {
        let link = |href: &str| json!([{ "type": "link", "attrs": { "href": href } }]);
        let words = of_doc(&line(&[text("<b> & \"x\"", &json!([]))]));
        assert_eq!(words, "<p>&lt;b&gt; &amp; &quot;x&quot;</p>");
        for href in [
            "javascript:alert(1)",
            "data:text/html,x",
            " JavaScript:x",
            "",
            "file:///c",
        ] {
            assert_eq!(
                of_doc(&line(&[text("x", &link(href))])),
                "<p>x</p>",
                "{href}"
            );
        }
        let html = of_doc(&line(&[text("x", &link("https://a.example/\"><script>"))]));
        assert!(
            html.contains("href=\"https://a.example/&quot;&gt;&lt;script&gt;\""),
            "{html}"
        );
    }

    #[test]
    fn a_broken_document_does_not_stop_the_app() {
        for doc in [
            Value::Null,
            json!({ "content": 4 }),
            json!({ "content": [null, { "type": "bulletList", "content": [7] }] }),
            line(&[json!({ "text": 3, "marks": "bold" })]),
        ] {
            of_doc(&doc);
        }
    }

    #[test]
    fn the_app_reads_back_what_it_wrote() {
        let html = "<p><b>O<i>ne</i></b> &amp; two</p><ul><li>three &lt;four&gt;<ol start=\"3\">\
                    <li>五 👩</li></ol></li><li><a href=\"https://a.example/?a=1&amp;b=2\">six</a>\
                    </li></ul>";
        let rich = RichText::from_html(html).expect("a text");
        let html = of_doc(&rich.to_doc(None));
        assert_eq!(RichText::from_html(&html), Some(rich), "{html}");
    }
}
