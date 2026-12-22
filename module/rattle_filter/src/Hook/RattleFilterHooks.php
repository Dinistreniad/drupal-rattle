<?php

declare(strict_types=1);

namespace Drupal\rattle_filter\Hook;

use Drupal\Core\Extension\Requirement\RequirementSeverity;
use Drupal\Core\Hook\Attribute\Hook;
use Drupal\Core\StringTranslation\StringTranslationTrait;
use Drupal\rattle_filter\RattleRunner;

/**
 * Hook implementations for the Rattle Filter module.
 */
class RattleFilterHooks {

  use StringTranslationTrait;

  public function __construct(protected readonly RattleRunner $runner) {}

  /**
   * Implements hook_runtime_requirements().
   */
  #[Hook('runtime_requirements')]
  public function runtimeRequirements(): array {
    $working = $this->runner->isWorking();
    return [
      'rattle_filter' => [
        'title' => $this->t('Rattle Filter'),
        'value' => $working ? $this->t('The filter program works') : $this->t('The filter program is not working'),
        'description' => $working
          ? $this->t('This is an experiment that has not been proved yet. Do not use it on a live site.')
          : $this->t("Until it works, text is shown with all of its HTML escaped. Set <code>\$settings['rattle_filter_binary']</code> in settings.php to the absolute path of the program."),
        'severity' => $working ? RequirementSeverity::Warning : RequirementSeverity::Error,
      ],
    ];
  }

}
