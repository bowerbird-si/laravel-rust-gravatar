<?php

declare(strict_types=1);

namespace Conformance;

use LogicException;

/**
 * The stand-in for get_headers() (see src/get_headers.php): what the next exists() call is answered with.
 */
final class Probe
{
    /** @var array<int, string>|false */
    private static array|false $headers = [];

    /** @var list<string> */
    public static array $requested = [];

    /** @param array<int, string>|false $headers */
    public static function will_answer_with(array|false $headers): void
    {
        self::$headers = $headers;
    }

    /** @param array<int, string>|false $headers */
    public static function answer(string $url): array|false
    {
        self::$requested[] = $url;

        return self::$headers;
    }

    public static function forget_requests(): void
    {
        self::$requested = [];
    }

    public static function requested(): string
    {
        if (count(self::$requested) !== 1) {
            throw new LogicException('exists() made ' . count(self::$requested) . ' requests, expected 1');
        }

        return self::$requested[0];
    }
}
