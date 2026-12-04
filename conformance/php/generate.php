<?php

declare(strict_types=1);

/**
 * Generates deterministic PHP parity fixtures in ../fixtures from creativeorange/gravatar itself.
 *
 * Never edits hand-maintained files (such as differences.json).
 */

require __DIR__ . '/vendor/autoload.php';

use Composer\InstalledVersions;
use Conformance\Probe;
use Creativeorange\Gravatar\Gravatar;
use Creativeorange\Gravatar\GravatarServiceProvider;
use Illuminate\Config\Repository;
use Illuminate\Filesystem\FilesystemServiceProvider;
use Illuminate\Foundation\Application;
use Illuminate\Support\Facades\Facade;
use Illuminate\Translation\TranslationServiceProvider;
use Illuminate\Validation\ValidationServiceProvider;

ini_set('arg_separator.output', '&');

$casesDir = dirname(__DIR__) . '/cases';
$outDir = dirname(__DIR__) . '/fixtures';
@mkdir($outDir, 0o755, true);

/** @var array<string, mixed> $shippedConfig */
$shippedConfig = require __DIR__ . '/vendor/creativeorange/gravatar/config/gravatar.php';

$app = new Application(sys_get_temp_dir());
$app->instance('config', new Repository(['gravatar' => $shippedConfig]));
Facade::setFacadeApplication($app);
$app->register(FilesystemServiceProvider::class);
$app->register(TranslationServiceProvider::class);
$app->register(ValidationServiceProvider::class);
$app->register(GravatarServiceProvider::class);  // runs mergeConfigFrom, as a Laravel app does
$app->boot();

/**
 * Reset Laravel's `gravatar` config repository to the shipped defaults plus any case overrides.
 *
 * @param array<string, mixed>|null $gravatarConfig
 */
function configureGravatar(Application $app, array $shippedConfig, mixed $gravatarConfig, bool $replaceAll = false): void
{
    if ($replaceAll) {
        if ($gravatarConfig === null) {
            $app->instance('config', new Repository([]));
        } else {
            $app->instance('config', new Repository(['gravatar' => $gravatarConfig]));
        }
        return;
    }

    $merged = $shippedConfig;
    if (is_array($gravatarConfig)) {
        foreach ($gravatarConfig as $groupName => $groupValues) {
            if ($groupName === 'default' && is_array($groupValues)) {
                $merged['default'] = array_replace_recursive($merged['default'], $groupValues);
            } else {
                $merged[$groupName] = $groupValues;
            }
        }
    }
    $app->instance('config', new Repository(['gravatar' => $merged]));
}

/**
 * Capture a PHP callable's outcome: its value and type, or the exception it threw.
 *
 * PHP notices and warnings (for example the deprecations email-validator emits on PHP 8.5) are
 * dropped: they aren't behaviour and would pin the PHP patch version into the fixtures.
 *
 * @return array<string, mixed>
 */
function captureOutcome(callable $fn): array
{
    set_error_handler(static fn (): bool => true);
    try {
        $value = $fn();
        return ['ok' => true, 'php_type' => get_debug_type($value), 'value' => $value];
    } catch (Throwable $e) {
        return ['ok' => false, 'error_class' => get_class($e), 'error_message' => $e->getMessage()];
    } finally {
        restore_error_handler();
    }
}

/**
 * The email a step uses: `email`, or the bytes of `email_hex` when they are not valid UTF-8.
 *
 * @param array<string, mixed> $step
 */
function emailOf(array $step): string
{
    if (array_key_exists('email_hex', $step)) {
        $bytes = hex2bin($step['email_hex']);
        if ($bytes === false) {
            throw new InvalidArgumentException("bad email_hex in case");
        }
        return $bytes;
    }
    return $step['email'];
}

/**
 * The second argument of get(): a named group, an inline array, or nothing for the default.
 *
 * @return array<string, mixed>
 */
function getArgumentsOfGet(array $step): array
{
    if (array_key_exists('group', $step)) {
        return [$step['group']];
    }
    if (array_key_exists('inline', $step)) {
        return [$step['inline']];
    }
    return [];
}

/**
 * Run one get() call, through fallback() first when the step names a fallback.
 */
function runGet(Gravatar $gravatar, array $step): string
{
    if (array_key_exists('fallback', $step)) {
        $gravatar = $gravatar->fallback($step['fallback']);
    }
    return $gravatar->get(emailOf($step), ...getArgumentsOfGet($step));
}

/**
 * Run a single step on a Gravatar instance.
 *
 * @param array<string, mixed> $step
 * @return array<string, mixed>
 */
function runStep(Gravatar $gravatar, array $step): array
{
    return match ($step['op']) {
        'get', 'fallback_get' => captureOutcome(static fn () => runGet($gravatar, $step)),
        'fallback' => captureOutcome(static function () use ($gravatar, $step): string {
            $gravatar->fallback($step['fallback']);
            return 'self';
        }),
        'exists' => (static function () use ($gravatar, $step): array {
            Probe::forget_requests();
            Probe::will_answer_with($step['headers'] ?? false);
            $outcome = captureOutcome(static fn () => $gravatar->exists(emailOf($step)));
            if (Probe::$requested !== []) {
                $outcome['requested_url'] = Probe::$requested[0];
            }
            $outcome['request_count'] = count(Probe::$requested);
            return $outcome;
        })(),
        'hash_only' => captureOutcome(static fn () => hash('sha256', strtolower(trim(emailOf($step))))),
        default => throw new InvalidArgumentException("unknown op: {$step['op']}"),
    };
}

$packages = [
    'creativeorange/gravatar' => InstalledVersions::getPrettyVersion('creativeorange/gravatar'),
    'egulias/email-validator' => InstalledVersions::getPrettyVersion('egulias/email-validator'),
    'laravel/framework' => InstalledVersions::getPrettyVersion('laravel/framework'),
];
ksort($packages);

$extensions = [];
foreach (['filter', 'hash', 'mbstring', 'pcre'] as $ext) {
    if (extension_loaded($ext)) {
        $extensions[$ext] = phpversion($ext) ?: 'loaded';
    }
}
ksort($extensions);

$generatedBy = [
    'format_version' => 1,
    'generator' => 'conformance/php/generate.php',
    'php' => PHP_VERSION,
    'arg_separator' => ini_get('arg_separator.output'),
    'packages' => $packages,
    'extensions' => $extensions,
];

$caseFiles = glob($casesDir . '/*.json') ?: [];
sort($caseFiles);

$manifestFiles = [
    'manifest.json' => 'Provenance and file index for the generated PHP fixtures.',
    'differences.json' => 'Hand-maintained: deliberate divergences agreed across Rust and Go ports.',
];
$totalCases = 0;

foreach ($caseFiles as $file) {
    $group = basename($file, '.json');
    /** @var array<string, mixed> $spec */
    $spec = json_decode((string) file_get_contents($file), true, flags: JSON_THROW_ON_ERROR);
    $results = [];

    foreach ($spec['cases'] as $case) {
        $replaceAll = (bool) ($case['replace_config'] ?? false);
        $hasConfig = array_key_exists('config', $case);
        configureGravatar($app, $shippedConfig, $hasConfig ? $case['config'] : null, $replaceAll);

        $gravatar = new Gravatar();

        if ($group === 'sequences') {
            $stepResults = [];
            foreach ($case['steps'] as $step) {
                $stepResults[] = [
                    'step' => $step,
                    'php' => runStep($gravatar, $step),
                ];
            }
            $results[] = [
                'id' => $case['id'],
                'description' => $case['description'],
                'config' => $case['config'] ?? null,
                'steps' => $stepResults,
            ];
        } else {
            $php = runStep($gravatar, $case);
            $entry = [
                'id' => $case['id'],
                'description' => $case['description'],
                'input' => array_diff_key($case, array_flip(['id', 'description'])),
                'php' => $php,
            ];
            $results[] = $entry;
        }
        $totalCases++;
    }

    $fixture = [
        'generated_by' => $generatedBy,
        'group' => $group,
        'cases' => $results,
    ];

    $json = json_encode(
        $fixture,
        JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR
    ) . "\n";

    file_put_contents("$outDir/$group.json", $json);
    $manifestFiles["$group.json"] = $spec['description'] ?? "Generated fixtures for $group.";
}

ksort($manifestFiles);

$manifest = [
    'format_version' => 1,
    'generator' => 'conformance/php/generate.php',
    'php' => PHP_VERSION,
    'arg_separator' => ini_get('arg_separator.output'),
    'packages' => $packages,
    'extensions' => $extensions,
    'shipped_config' => $shippedConfig,
    'case_count' => $totalCases,
    'files' => $manifestFiles,
];

file_put_contents(
    "$outDir/manifest.json",
    json_encode($manifest, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR) . "\n"
);

fwrite(STDOUT, "Generated {$totalCases} cases across " . count($caseFiles) . " groups.\n");
