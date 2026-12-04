<?php

declare(strict_types=1);

/**
 * Stands in for get_headers() while the fixtures are generated, so no case touches the network.
 *
 * Gravatar::exists() calls get_headers() unqualified, from inside namespace Creativeorange\Gravatar.
 * PHP resolves such a call to a function in the calling namespace first and to the global function
 * only when none exists, so this function receives the call. It records the URL and answers with the
 * headers the case prepared.
 */

namespace Creativeorange\Gravatar;

use Conformance\Probe;

function get_headers(string $url): array|false
{
    return Probe::answer($url);
}
