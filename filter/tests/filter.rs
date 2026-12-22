// SPDX-License-Identifier: GPL-2.0-or-later

use rattle_filter::{filter, tags};

fn run(input: &str) -> String {
    String::from_utf8(filter(input.as_bytes())).unwrap()
}

#[test]
fn examples() {
    let cases = [
        ("plain text", "plain text"),
        ("", ""),
        ("<p>Hi <em>there</em></p>", "<p>Hi <em>there</em></p>"),
        ("<EM class=x onclick=evil()>a</EM>", "<em>a</em>"),
        ("a<br />b", "a<br>b"),
        ("1 < 2 > 0", "1 &lt; 2 &gt; 0"),
        ("<script>alert(1)</script>", "alert(1)"),
        ("<scr\0ipt>x", "x"),
        ("<img src=x onerror=alert(1)>", ""),
        ("<em<script>x", "x"),
        ("<a:b>x", "x"),
        ("a<!-- <script> -->b", "ab"),
        ("a<!-->b", "ab"),
        ("a<!-- b<p>c", "a"),
        ("<?php echo 1 ?>", "&lt;?php echo 1 ?&gt;"),
        ("<", "&lt;"),
        ("</", ""),
        ("<em", "<em>"),
        ("AT&T &amp; &copy; &#39; &#x27; &#; &#x; &1a;", "AT&amp;T &amp; &copy; &#39; &#x27; &amp;#; &amp;#x; &amp;1a;"),
        ("caf\u{e9}", "caf\u{e9}"),
    ];
    for (input, expected) in cases {
        assert_eq!(run(input), expected, "for {input:?}");
    }
}

#[test]
fn links() {
    let kept = [
        ("<a href=\"https://example.com/?a=1&b=2\">", "<a href=\"https://example.com/?a=1&amp;b=2\">"),
        ("<a title='x' HREF = '/node/1'>", "<a href=\"/node/1\">"),
        ("<a href=node/1>", "<a href=\"node/1\">"),
        ("<a href='#top' href='javascript:x'>", "<a href=\"#top\">"),
        ("<a href='MailTo:a@example.com'>", "<a href=\"MailTo:a@example.com\">"),
        ("<a href='/\"onclick=x'>", "<a href=\"/&quot;onclick=x\">"),
    ];
    for (input, expected) in kept {
        assert_eq!(run(input), expected, "for {input:?}");
    }
    let dropped = [
        "javascript:alert(1)",
        "JaVaScRiPt:alert(1)",
        " javascript:alert(1)",
        "java\tscript:alert(1)",
        "java\nscript:alert(1)",
        "\u{1}javascript:alert(1)",
        "&#106;avascript:alert(1)",
        "&#x6A;avascript:alert(1)",
        "javascript&colon;alert(1)",
        "javascript&#58;alert(1)",
        "data:text/html,x",
        "vbscript:x",
        ":x",
        "",
    ];
    for value in dropped {
        assert_eq!(run(&format!("<a href=\"{value}\">")), "<a>", "for {value:?}");
    }
    assert_eq!(run("<a href='x>y"), "<a>y");
}

#[test]
fn invalid_utf8_is_refused() {
    assert_eq!(filter(b"ok \xC0\xAF"), b"");
}

/// The property to prove, checked without any of the filter's own code.
fn check(output: &str) -> Result<(), String> {
    let mut rest = output;
    while let Some(at) = rest.find(['<', '>', '"', '\'']) {
        if !rest[at..].starts_with('<') {
            return Err(format!("stray character in {output:?}"));
        }
        let end = at + rest[at..].find('>').ok_or("a tag isn't closed")?;
        let inner = &rest[at + 1..end];
        let name = inner.strip_prefix('/').unwrap_or(inner);
        let allowed = |name: &str| tags::ALLOWED.iter().any(|tag| *tag == name.as_bytes());
        if !allowed(name) {
            let value = inner.strip_prefix("a href=\"").and_then(|v| v.strip_suffix('"'));
            let value = value.ok_or(format!("tag {inner:?} in {output:?}"))?;
            if value.contains(['<', '"', '\'']) {
                return Err(format!("value {value:?}"));
            }
            let scheme = &value[..value.find([':', '/', '?', '#']).unwrap_or(value.len())];
            let known = ["http", "https", "mailto", "tel"].contains(&scheme.to_lowercase().as_str());
            if scheme.contains('&') || (value[scheme.len()..].starts_with(':') && !known) {
                return Err(format!("link {value:?}"));
            }
        }
        rest = &rest[end + 1..];
    }
    Ok(())
}

#[test]
fn random_input_keeps_the_property() {
    let parts = [
        "<", ">", "</", "/", "!", "--", "-->", "<!--", "=", "\"", "'", " ", "\t", "\n", "\0", "&", ";", "#", "x",
        ":", "?", "a", "A", "em", "script", "href", "HREF", "onclick", "style", "javascript", "http", "://", "&#58;",
        "&colon;", "&amp;", "<a href=", "<a href=\"", "<script>", "svg", "p", "br", "\u{e9}", "\u{1F600}", "\u{1}", "\\",
    ];
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    for _ in 0..1_000_000 {
        let mut input = String::new();
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        for _ in 0..state % 16 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            input.push_str(parts[(state >> 20) as usize % parts.len()]);
        }
        let output = run(&input);
        if let Err(problem) = check(&output) {
            panic!("{problem}, for {input:?}");
        }
        assert_eq!(run(&output), output, "a second pass changed {input:?}");
    }
}

#[test]
fn time_is_linear() {
    for part in ["<", "<!--", "<!--a>", "&", "&a", "<a href='", "<a href=x ", "<a ="] {
        let output = filter(part.repeat(2_000_000).as_bytes());
        check(std::str::from_utf8(&output).unwrap()).unwrap();
    }
}
