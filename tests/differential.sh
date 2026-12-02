#!/usr/bin/env bash
# Compares the crate with the PHP of this machine on fresh random cases, without touching the committed fixtures.
#
#   tests/differential.sh            # seeds 1 to 5
#   tests/differential.sh 20 4000    # seeds 1 to 20, 4000 random cases each
#   PHP=/path/to/php tests/differential.sh
set -euo pipefail

cd "$(dirname "$0")/.."
seeds=${1:-5}
count=${2:-4000}
php=${PHP:-php}
work=$(mktemp -d "${TMPDIR:-.}/php-dates-oracle.XXXXXX")
trap 'rm -rf "$work"' EXIT

failed=0
for seed in $(seq 1 "$seeds"); do
    echo "seed $seed"
    SEED=$seed COUNT=$count "$php" tests/fixtures/generate.php "$work/oracle.json"
    SEED=$seed COUNT=$count "$php" tests/fixtures/generate_edges.php "$work/edges.json"
    PHP_ORACLE="$work/oracle.json" PHP_ORACLE_EDGES="$work/edges.json" \
        cargo test --quiet --locked --test php_oracle || failed=$((failed + 1))
done

echo "$failed of $seeds seeds differ from PHP"
[ "$failed" -eq 0 ]
