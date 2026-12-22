<?php

declare(strict_types=1);

namespace Drupal\Tests\rattle_filter\Kernel;

use Drupal\Component\Utility\Html;
use Drupal\Component\Utility\Xss;
use Drupal\Core\Site\Settings;
use Drupal\KernelTests\KernelTestBase;
use Drupal\filter\Entity\FilterFormat;
use Drupal\rattle_filter\Plugin\Filter\RattleHtml;
use Drupal\rattle_filter\RattleRunner;
use PHPUnit\Framework\Attributes\Group;
use PHPUnit\Framework\Attributes\RunTestsInSeparateProcesses;

/**
 * Tests the filter in a text format, with the real program.
 *
 * RATTLE_FILTER_BINARY has to hold the program's absolute path.
 */
#[Group('rattle_filter')]
#[RunTestsInSeparateProcesses]
class RattleHtmlTest extends KernelTestBase {

  /**
   * {@inheritdoc}
   */
  protected static $modules = ['system', 'filter', 'rattle_filter'];

  /**
   * {@inheritdoc}
   */
  protected function setUp(): void {
    parent::setUp();
    $binary = getenv('RATTLE_FILTER_BINARY');
    if (!$binary) {
      $this->markTestSkipped('RATTLE_FILTER_BINARY is not set.');
    }
    $this->useBinary($binary);
    $this->installConfig(['filter']);
    FilterFormat::create([
      'format' => 'rattle',
      'name' => 'Rattle',
      'filters' => ['rattle_html' => ['status' => TRUE]],
    ])->save();
  }

  /**
   * Points the module at a program.
   */
  protected function useBinary(string $path): void {
    new Settings(['rattle_filter_binary' => $path] + Settings::getAll());
    $this->container->set(RattleRunner::class, new RattleRunner(Settings::getInstance(), $this->container->get('logger.channel.rattle_filter')));
  }

  /**
   * Renders text in the test's format.
   */
  protected function renderText(string $text): string {
    $build = ['#type' => 'processed_text', '#text' => $text, '#format' => 'rattle'];
    return (string) $this->container->get('renderer')->renderInIsolation($build);
  }

  /**
   * Tests filtering through a text format.
   */
  public function testTextFormat(): void {
    $this->assertTrue($this->container->get(RattleRunner::class)->isWorking());
    $input = '<p onclick="x">Hi <a href="javascript:x">a</a> <a href="/node/1">b</a><script>c</script></p>';
    $this->assertSame('<p>Hi <a>a</a> <a href="/node/1">b</a>c</p>', $this->renderText($input));
  }

  /**
   * Tests that the module and the program agree on the tags.
   */
  public function testTagsMatchTheProgram(): void {
    $runner = $this->container->get(RattleRunner::class);
    $kept = [];
    foreach (array_unique([...RattleHtml::TAGS, ...Xss::getAdminTagList(), 'script', 'style', 'svg', 'iframe']) as $tag) {
      if ($runner->filter("<$tag>") === "<$tag>") {
        $kept[] = $tag;
      }
    }
    $this->assertEqualsCanonicalizing(RattleHtml::TAGS, $kept);
  }

  /**
   * Tests that text larger than a pipe's buffer passes through whole.
   */
  public function testLargeText(): void {
    $input = str_repeat('<p>Some text.</p>', 100000);
    $this->assertSame($input, $this->container->get(RattleRunner::class)->filter($input));
  }

  /**
   * Tests that a program that fails never lets HTML through.
   */
  public function testFailsClosed(): void {
    $input = '<em>a</em><script>alert(1)</script>';
    foreach (['/does/not/exist', 'relative', '/bin/false', ''] as $path) {
      $this->useBinary($path);
      $runner = $this->container->get(RattleRunner::class);
      $this->assertFalse($runner->isWorking());
      $this->assertSame(Html::escape($input), $runner->filter($input));
      $this->assertSame(Html::escape($input), $this->renderText($input));
    }
  }

}
