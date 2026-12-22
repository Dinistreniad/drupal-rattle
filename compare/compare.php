<?php

/**
 * @file
 * Compares the Rattle filter with Drupal's own Xss::filter().
 *
 * Usage: php compare.php DRUPAL_ROOT PROGRAM [RANDOM_INPUTS]
 *
 * DRUPAL_ROOT is the folder with "vendor" in it. Needs PHP 8.4, whose
 * Dom\HTMLDocument parses HTML as browsers do.
 *
 * It fails if a browser's view of our output has anything but the allowed tags
 * and safe links, or if Drupal's filter would still remove something from it.
 * It also reports where the two filters keep different things, which is fine.
 */

declare(strict_types=1);

use Drupal\Component\Utility\Xss;

[, $root, $program] = $argv;
$count = (int) ($argv[3] ?? 5000);
require "$root/vendor/autoload.php";

const TAGS = ['a', 'blockquote', 'br', 'cite', 'code', 'dd', 'dl', 'dt', 'em', 'li', 'ol', 'p', 'strong', 'ul'];

function rattle(string $program, string $html): string {
  $process = proc_open([$program], [['pipe', 'r'], ['pipe', 'w']], $pipes);
  fwrite($pipes[0], $html);
  fclose($pipes[0]);
  $output = stream_get_contents($pipes[1]);
  fclose($pipes[1]);
  if (proc_close($process) !== 0) {
    throw new RuntimeException('The program failed.');
  }
  return $output;
}

/**
 * Lists the tags, attributes and text that a browser would see.
 */
function view(string $html): array {
  $document = Dom\HTMLDocument::createFromString("<!DOCTYPE html><body><div id=root>$html</div>", LIBXML_NOERROR);
  $view = [];
  $walk = function ($node) use (&$walk, &$view) {
    foreach ($node->childNodes as $child) {
      if ($child instanceof Dom\Element) {
        $attributes = [];
        foreach ($child->attributes as $attribute) {
          $attributes[$attribute->name] = $attribute->value;
        }
        $view[] = [strtolower($child->tagName), $attributes];
        $walk($child);
      }
      else {
        $view[] = [$child->nodeName, $child->nodeValue];
      }
    }
  };
  $walk($document->body);
  return $view;
}

/**
 * Drops the attributes that our filter never keeps.
 */
function without_attributes(array $view): array {
  return array_map(fn($item) => is_array($item[1]) && $item[0] !== 'div'
    ? [$item[0], $item[0] === 'a' ? array_intersect_key($item[1], ['href' => 1]) : []]
    : $item, $view);
}

function problem(string $output): ?string {
  $view = view($output);
  // The first is the wrapper.
  foreach (array_slice($view, 1) as [$name, $content]) {
    if ($name === '#text') {
      continue;
    }
    if (!in_array($name, TAGS, TRUE)) {
      return "it has <$name>";
    }
    if (array_diff(array_keys($content), $name === 'a' ? ['href'] : [])) {
      return "<$name> has other attributes";
    }
    if (isset($content['href'])) {
      // As a browser does, drop what it ignores before looking for a scheme.
      $link = preg_replace('/[\t\r\n]|^[\x00-\x20]+/', '', $content['href']);
      if (preg_match('/^([a-z][a-z0-9+.\-]*):/i', $link, $match) && !in_array(strtolower($match[1]), ['http', 'https', 'mailto', 'tel'], TRUE)) {
        return "it links to $match[1]:";
      }
    }
  }
  // Drupal's table of entities lacks HTML5's "&colon;", so it would escape its
  // "&" again. Spell it as a number, which means the same to a browser.
  if (view(Xss::filter(str_replace('&colon;', '&#58;', $output), TAGS)) != $view) {
    return "Drupal's filter still changes it";
  }
  return NULL;
}

// Drupal's own test inputs, read from the strings in its test.
$inputs = [];
foreach (token_get_all(file_get_contents("$root/web/core/tests/Drupal/Tests/Component/Utility/XssTest.php")) as $token) {
  if (is_array($token) && $token[0] === T_CONSTANT_ENCAPSED_STRING) {
    $quote = $token[1][0];
    $body = substr($token[1], 1, -1);
    $inputs[] = $quote === '"' ? stripcslashes($body) : strtr($body, ["\\'" => "'", '\\\\' => '\\']);
  }
}
$inputs = array_values(array_unique(array_filter($inputs, fn($i) => strpbrk($i, '<>&') !== FALSE)));
$from_drupal = count($inputs);

mt_srand(20261222);
$parts = [
  '<', '>', '</', '/', '!', '--', '-->', '<!--', '=', '"', "'", ' ', "\t", "\n", "\0", '&', ';', '#', ':', '?',
  'a', 'em', 'script', 'href', 'onclick', 'style', 'javascript', 'http://x', '&#58;', '&colon;', '&#x6A;', '&amp;',
  '<a href=', '<a href="', "<a href='javascript:", '<script>', '<svg', '<p>', '</p>', '<math>', '<style>', 'é', "\u{1F600}", '\\',
];
for ($i = 0; $i < $count; $i++) {
  $input = '';
  for ($n = mt_rand(1, 15); $n > 0; $n--) {
    $input .= $parts[mt_rand(0, count($parts) - 1)];
  }
  $inputs[] = $input;
}

$bad = 0;
$different = [0, 0];
$beyond_attributes = [0, 0];
foreach ($inputs as $i => $input) {
  $output = rattle($program, $input);
  if ($problem = problem($output)) {
    $bad++;
    echo 'PROBLEM: ', $problem, "\n  input:  ", json_encode($input, JSON_INVALID_UTF8_SUBSTITUTE), "\n  output: ", json_encode($output), "\n";
  }
  $theirs = Xss::filter($input, TAGS);
  if (view($theirs) != view($output)) {
    $different[$i < $from_drupal ? 0 : 1]++;
    if (without_attributes(view($theirs)) == view($output)) {
      // Only since we keep no attribute but href.
      continue;
    }
    $beyond_attributes[$i < $from_drupal ? 0 : 1]++;
    if ($i < $from_drupal || $beyond_attributes[1] <= 12) {
      echo "Differs on ", json_encode($input, JSON_INVALID_UTF8_SUBSTITUTE), "\n  Drupal: ", json_encode($theirs), "\n  Rattle: ", json_encode($output), "\n";
    }
  }
}
printf("Drupal's test inputs: %d. %d differ, %d of them by more than dropped attributes.\n", $from_drupal, $different[0], $beyond_attributes[0]);
printf("Random inputs: %d. %d differ, %d of them by more than dropped attributes.\n", $count, $different[1], $beyond_attributes[1]);
printf("Problems: %d.\n", $bad);
exit($bad ? 1 : 0);
