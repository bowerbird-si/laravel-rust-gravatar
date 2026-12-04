#!/usr/bin/env sh
# Regenerates conformance/fixtures from creativeorange/gravatar itself.
# Run through `scripts/kit parity regenerate`, which uses the PHP image pinned in parity.toml.
set -eu
cd "$(dirname "$0")/php"
composer install --no-interaction --no-progress --quiet
php -d arg_separator.output='&' generate.php
