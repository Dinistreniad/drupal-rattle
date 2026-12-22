# Drupal Rattle

An experiment: a Drupal text filter whose HTML cleaning is done by a small program written for [Rattle](https://github.com/anthropics/rattle), Anthropic's Rust-like language with machine-checked proofs.

> [!WARNING]
> **Nothing here has been proved, or even compiled with Rattle, yet.** The program is written to follow Rattle's Rust dialect and has only been built and tested with the ordinary Rust compiler. Rattle itself is an unmaintained research preview. Don't use this on a live site.

This is an unofficial project. It isn't affiliated with or endorsed by the Drupal Association or Anthropic.

## The goal

Drupal cleans untrusted HTML, such as comments, to keep scripts out of its pages. Tests can show that a filter handles the attacks that someone thought of. We would like to prove this about every possible input:

> Every `<` in the output starts one of 14 allowed tags, and the only attribute is an `href` on `a` that is relative or uses `http`, `https`, `mailto` or `tel`.

## Status

| Step | State |
|---|---|
| Filter program in Rattle's Rust dialect | Written, tested with `rustc` |
| Drupal module | Written, tested on Drupal 11.5 and 12.0 |
| Compile with Rattle | Not done |
| Prove that it's memory safe | Not done |
| Prove the rule above | Not done |

## What it keeps

The tags are `a`, `blockquote`, `br`, `cite`, `code`, `dd`, `dl`, `dt`, `em`, `li`, `ol`, `p`, `strong` and `ul`. Other tags are removed and the text inside them stays, as in Drupal's `Xss::filter()`.

It is stricter than Drupal's filter, to keep the proof small:

- The list of tags is fixed.
- Every attribute but `href` is dropped, including `class`, `title` and `rel`.
- A link is dropped if anything but plain ASCII letters, digits and `+ - . _ ~ %` comes before its first `:`, `/`, `?` or `#`. So `café/menu` loses its link, and `/café/menu` keeps it.
- A comment that isn't closed takes the rest of the text with it, as it does in a browser.
- Unclosed tags stay unclosed. Drupal's "Correct faulty and chopped off HTML" filter fixes those.

## Layout

| Folder | Contents |
|---|---|
| `filter/` | The program. It reads HTML from its input and writes the result to its output. |
| `module/rattle_filter/` | The Drupal module, for Drupal 11.3 and later |
| `compare/` | A script that compares the program with Drupal's own filter |

## Try it

Build the program with Rust. This makes a Linux program for your machine's processor:

```bash
docker run --rm -v "$PWD/filter:/work" -w /work rust:1-alpine cargo build --release
```

```bash
echo '<em onclick="evil()">Hi</em><script>' | docker run --rm -i -v "$PWD/filter:/work" alpine /work/target/release/rattle_filter
```

To use it in a test site, copy `module/rattle_filter` into the site's modules folder, put the program where the web server can run it, and add its path to `settings.php`:

```php
$settings['rattle_filter_binary'] = '/absolute/path/to/rattle_filter';
```

Then enable the module, and turn on "Limit HTML with Rattle (experimental)" for a text format. The status report says whether the program works.

If the program is missing, fails or takes over five seconds, the module escapes all of the HTML and logs an error. It never shows the text unfiltered. Each call starts a new process, so it is slower than Drupal's own filter, though Drupal caches filtered text.

## Tests

```bash
docker run --rm -v "$PWD/filter:/work" -w /work rust:1-alpine cargo test --release
```

This includes a million random inputs, whose output is checked by separate code.

The module's kernel tests need the program's path in `RATTLE_FILTER_BINARY`. The comparison needs PHP 8.4 or later, and a Drupal site with core's tests:

```bash
php compare/compare.php /path/to/drupal /path/to/rattle_filter 20000
```

It parses each output with PHP's HTML5 parser, and fails if that finds a tag, an attribute or a kind of link that isn't allowed, or if Drupal's filter would still change what the output means. With Drupal's own 119 test inputs and 20,000 random ones it found no such output.

The two filters gave different results for 31 of Drupal's 119. In 28 of those, the only difference is the attributes that we drop. In the other three, we also dropped a link that isn't a real address, such as `alert(..)`.

## Licence

[GPL-2.0-or-later](LICENSE.txt), like Drupal. Rattle and its standard library are under Apache-2.0, which is compatible with version 3 of the GPL and not with version 2. So a program built with Rattle can only be shared under version 3 or later.
