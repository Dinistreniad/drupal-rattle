<?php

declare(strict_types=1);

namespace Drupal\rattle_filter\Plugin\Filter;

use Drupal\Core\Plugin\ContainerFactoryPluginInterface;
use Drupal\Core\StringTranslation\TranslatableMarkup;
use Drupal\filter\Attribute\Filter;
use Drupal\filter\FilterProcessResult;
use Drupal\filter\Plugin\FilterBase;
use Drupal\filter\Plugin\FilterInterface;
use Drupal\rattle_filter\RattleRunner;
use Symfony\Component\DependencyInjection\ContainerInterface;

/**
 * Limits HTML to a short, fixed list of tags, using the Rattle program.
 */
#[Filter(
  id: 'rattle_html',
  title: new TranslatableMarkup('Limit HTML with Rattle (experimental)'),
  type: FilterInterface::TYPE_HTML_RESTRICTOR,
  description: new TranslatableMarkup('Keeps a short, fixed list of tags and safe links, and removes everything else. Not for live sites.'),
  weight: -10,
)]
class RattleHtml extends FilterBase implements ContainerFactoryPluginInterface {

  /**
   * The tags that the program keeps. This has to match filter/src/tags.rs.
   */
  public const TAGS = [
    'a', 'blockquote', 'br', 'cite', 'code', 'dd', 'dl', 'dt', 'em', 'li', 'ol', 'p', 'strong', 'ul',
  ];

  public function __construct(
    array $configuration,
    string $plugin_id,
    mixed $plugin_definition,
    protected readonly RattleRunner $runner,
  ) {
    parent::__construct($configuration, $plugin_id, $plugin_definition);
  }

  /**
   * {@inheritdoc}
   */
  public static function create(ContainerInterface $container, array $configuration, $plugin_id, $plugin_definition): static {
    return new static($configuration, $plugin_id, $plugin_definition, $container->get(RattleRunner::class));
  }

  /**
   * {@inheritdoc}
   */
  public function process($text, $langcode): FilterProcessResult {
    return new FilterProcessResult($this->runner->filter((string) $text));
  }

  /**
   * {@inheritdoc}
   */
  // phpcs:ignore Drupal.NamingConventions.ValidFunctionName.ScopeNotCamelCaps
  public function getHTMLRestrictions(): array {
    $allowed = array_fill_keys(self::TAGS, FALSE);
    $allowed['a'] = ['href' => TRUE];
    // No other attribute is ever kept.
    $allowed['*'] = ['style' => FALSE, 'on*' => FALSE];
    return ['allowed' => $allowed];
  }

  /**
   * {@inheritdoc}
   */
  public function tips($long = FALSE): TranslatableMarkup {
    return $this->t('Allowed HTML tags: @tags', ['@tags' => '<' . implode('> <', self::TAGS) . '>']);
  }

}
