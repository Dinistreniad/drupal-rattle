<?php

declare(strict_types=1);

namespace Drupal\rattle_filter;

use Drupal\Component\Utility\Html;
use Drupal\Core\Site\Settings;
use Psr\Log\LoggerInterface;
use Symfony\Component\Process\Exception\ExceptionInterface;
use Symfony\Component\Process\Process;

/**
 * Passes HTML through the filter program.
 *
 * The program's path comes from settings.php and not from configuration, so
 * that nobody can choose what the server runs through the admin pages.
 */
class RattleRunner {

  /**
   * How long the program may take, in seconds.
   */
  protected const TIMEOUT = 5.0;

  public function __construct(
    protected readonly Settings $settings,
    protected readonly LoggerInterface $logger,
  ) {}

  /**
   * Filters HTML.
   *
   * If the program can't run, this escapes all of the HTML. It never returns
   * the text unfiltered.
   *
   * @param string $html
   *   Untrusted HTML.
   *
   * @return string
   *   HTML that is safe to print.
   */
  public function filter(string $html): string {
    if ($html === '') {
      return '';
    }
    try {
      return $this->run($html);
    }
    catch (ExceptionInterface | \RuntimeException $e) {
      $this->logger->error('The Rattle filter program failed, so the text was escaped instead: @message', [
        '@message' => $e->getMessage(),
      ]);
      return Html::escape($html);
    }
  }

  /**
   * Whether the program runs and gives the right answer for a small sample.
   */
  public function isWorking(): bool {
    try {
      return $this->run('<em onclick="x">a</em><script>') === '<em>a</em>';
    }
    catch (ExceptionInterface | \RuntimeException) {
      return FALSE;
    }
  }

  /**
   * Runs the program.
   *
   * @throws \RuntimeException
   *   If there is no program, or it reports a failure.
   * @throws \Symfony\Component\Process\Exception\ExceptionInterface
   *   If it can't start, or takes too long.
   */
  protected function run(string $html): string {
    $binary = $this->settings->get('rattle_filter_binary');
    if (!is_string($binary) || !str_starts_with($binary, '/') || !is_executable($binary)) {
      throw new \RuntimeException("\$settings['rattle_filter_binary'] is not the absolute path of a program.");
    }
    // An array of arguments starts the program without a shell.
    $process = new Process([$binary], input: $html, timeout: self::TIMEOUT);
    $process->run();
    if (!$process->isSuccessful()) {
      throw new \RuntimeException(sprintf('It exited with %s.', $process->getExitCode() ?? 'no code'));
    }
    return $process->getOutput();
  }

}
