<?php
// Regenerates tests/fixtures/php_oracle_edges.json: `php tests/fixtures/generate_edges.php [output]`.
// SEED and COUNT choose the random cases. Every expected value is what PHP itself answers.
//
// Differences that are known and intentional are left out here, one `known_*` function each, so that any other
// difference fails the test.

date_default_timezone_set('UTC');
mt_srand((int) (getenv('SEED') ?: 20261202));
$count = (int) (getenv('COUNT') ?: 1200);
$output = $argv[1] ?? __DIR__ . '/php_oracle_edges.json';

/** The abbreviations the crate knows, with PHP's offset (KST and NDT are left out: the crate differs on purpose). */
const ABBREVIATIONS = ['Z', 'GMT', 'EST', 'EDT', 'CST', 'CDT', 'MST', 'MDT', 'PST', 'PDT', 'AKST', 'AKDT', 'HST', 'AST',
    'ADT', 'NST', 'WET', 'WEST', 'BST', 'CET', 'CEST', 'EET', 'EEST', 'SAST', 'MSK', 'HKT', 'JST', 'AWST', 'ACST',
    'ACDT', 'AEST', 'AEDT', 'NZST', 'NZDT', 'UTC'];

function pick(array $items) { return $items[mt_rand(0, count($items) - 1)]; }

/** `z` after a time field, with the others unset, makes timelib normalize the unset marker into the date. */
function known_day_of_year_quirk(string $pattern): bool {
    $z = strrpos($pattern, 'z');
    return $z !== false && preg_match('/[HGhgisuvU]/', substr($pattern, 0, $z)) === 1;
}

/** PHP's day names also take units of time (`Month`, `week`), as the weekday of their multiplier; the crate refuses them. */
function known_word_quirk(string $pattern, string $value): bool {
    if (preg_match('/[Dl]/', $pattern)
        && preg_match('/(sec|second|min|minute|hour|day|week|fortnight|forthnight|month|year|weekday|msec|usec|ms|millisecond|microsecond)s?(?![a-z])/i',
            preg_replace('/(mon|tues|wednes|thurs|fri|satur|sun)days?/i', '', $value))) {
        return true;
    }
    return false;
}

/**
 * An abbreviation of PHP's table that the crate does not list (`CAST`, `EPT`), read by one zone token and replaced by a
 * later one or by `U`: PHP's result looks ordinary, but the crate stops at the word. Other values of the same patterns
 * stay in.
 */
function known_replaced_abbreviation(string $pattern, string $value): bool {
    if (preg_match('/[eTOPp].*[UeTOPp]/', $pattern) !== 1) return false;
    $php = DateTimeZone::listAbbreviations();
    $crate = array_map('strtolower', ABBREVIATIONS);
    preg_match_all('/[A-Za-z]+/', $value, $words);
    foreach ($words[0] as $word) {
        // The word may follow a literal letter of the pattern.
        foreach ([$word, ltrim($word, 'qxT')] as $name) {
            $name = strtolower($name);
            if (isset($php[$name]) && !in_array($name, $crate, true)) return true;
        }
    }
    return false;
}

/** Zones outside the crate's list of abbreviations or jiff's offsets, and years outside jiff's. */
function known_range(DateTimeImmutable $date): bool {
    $zone = $date->getTimezone();
    $type = ((array) $zone)['timezone_type'] ?? 3;
    if ($type === 2 && !in_array($zone->getName(), ABBREVIATIONS, true)) return true;
    // PHP keeps the capitals of the value; the crate prints those of the database.
    if ($type === 3 && !in_array($zone->getName(), DateTimeZone::listIdentifiers(DateTimeZone::ALL_WITH_BC), true)) return true;
    if ($type === 1 && abs($date->getOffset()) > 25 * 3600 + 3599) return true;
    return abs((int) $date->format('Y')) > 9999;
}

/**
 * Offsets PHP reads out of malformed text (`10:00:` is ten seconds) or with minutes above 59; the crate refuses them.
 * Also a number past jiff's years given to `U`, `X` or `x`, even when `!` or a later token replaces it, and
 * `+05:-4`, where PHP reads past the offset and takes the `-4` as minutes.
 */
function known_offset_or_number_quirk(string $pattern, string $value): bool {
    if (preg_match('/[UXx]/', $pattern) && preg_match('/[0-9]{13}/', $value)) return true;
    // `U` reaches from -9999-01-01 to 9999-12-31 23:59:59, which takes twelve digits.
    if (str_contains($pattern, 'U') && preg_match_all('/(-?)([0-9]{12})/', $value, $stamps, PREG_SET_ORDER)) {
        foreach ($stamps as [, $sign, $digits]) {
            if ((int) $digits > ($sign === '-' ? 377705116800 : 253402300799)) return true;
        }
    }
    if (preg_match('/[Xx]/', $pattern) && preg_match('/[0-9]{5}/', $value)) return true;
    if (preg_match('/[+-][0-9]{1,2}:[+-]/', $value)) return true;
    if (!preg_match('/[eTOPp]/', $pattern)) return false;
    preg_match_all('/[+-]([0-9:]+)/', $value, $runs);
    foreach ($runs[1] as $run) {
        $shape = preg_match('/^([0-9]{1,4}|[0-9]{6}|[0-9]{1,2}:[0-9]{0,2}|[0-9]{2}:[0-9]{2}:[0-9]{2})$/', $run);
        if (!$shape && str_contains($run, ':')) return true;
        if (!$shape) continue;
        // More than 25 hours: past jiff's offsets, even when a later token replaces it.
        $hours = str_contains($run, ':') ? (int) $run : (int) substr($run, 0, strlen($run) <= 2 ? 2 : (strlen($run) === 3 ? 1 : 2));
        if ($hours > 25) return true;
        $minutes = match (true) {
            str_contains($run, ':') => (int) substr(explode(':', $run)[1], 0, 2),
            strlen($run) >= 3 => (int) substr($run, strlen($run) === 3 ? 1 : 2, 2),
            default => 0,
        };
        if ($minutes > 59 || (strlen($run) === 6 && !str_contains($run, ':') && (int) substr($run, 4) > 59)) return true;
    }
    return false;
}

/** One `createFromFormat()` case, or null when it falls in a known difference. */
function read_case(string $pattern, string $value, string $default): ?array {
    if (known_day_of_year_quirk($pattern) || known_offset_or_number_quirk($pattern, $value)
        || known_word_quirk($pattern, $value) || known_replaced_abbreviation($pattern, $value)) return null;
    // `U` and `X` skip text between the sign and the digits; the crate asks for the digits there.
    if (preg_match('/[UXx]/', $pattern) && preg_match('/[+-](?![0-9])/', $value)) return null;
    $zone = new DateTimeZone($default);
    do {
        $before = new DateTimeImmutable('now', $zone);
        $date = @DateTimeImmutable::createFromFormat($pattern, $value, $zone);
        $errors = DateTimeImmutable::getLastErrors();
        $after = new DateTimeImmutable('now', $zone);
    } while ($before->format('Y-m-d H:i:s') !== $after->format('Y-m-d H:i:s'));
    $failed = $date === false || ($errors && ($errors['warning_count'] > 0 || $errors['error_count'] > 0));
    if (!$failed && known_range($date)) return null;
    // The microseconds are those of PHP's clock, which is not recorded, only when the value sets no field at all.
    $parsed = date_parse_from_format($pattern, $value);
    $fromClock = $parsed['fraction'] === false && $parsed['year'] === false && $parsed['month'] === false
        && $parsed['day'] === false && $parsed['hour'] === false && $parsed['minute'] === false && $parsed['second'] === false;
    $shown = $fromClock ? 'Y-m-d H:i:s|e|P|U' : 'Y-m-d H:i:s.u|e|P|U';
    return ['pattern' => $pattern, 'value' => $value, 'now' => $before->format('Y-m-d H:i:s.u'), 'zone' => $default,
        'expected' => $failed ? null : $date->format($shown), 'micro' => !$fromClock];
}

/** The strict reader: `createFromFormat('!' . $pattern)` without warnings, reading back as the same text. */
function strict_case(string $pattern, string $value): ?array {
    if (known_day_of_year_quirk('!' . $pattern) || known_offset_or_number_quirk($pattern, $value)) return null;
    if (preg_match('/[UXx]/', $pattern) && preg_match('/[+-](?![0-9])/', $value)) return null;
    $date = @DateTimeImmutable::createFromFormat('!' . $pattern, $value, new DateTimeZone('UTC'));
    $errors = DateTimeImmutable::getLastErrors();
    $ok = $date !== false && !($errors && ($errors['warning_count'] > 0 || $errors['error_count'] > 0))
        && $date->format($pattern) === $value;
    if ($ok && known_range($date)) return null;
    // On purpose: a 12-hour time without am or pm is refused.
    if (preg_match('/(?<!\\\\)[hg]/', $pattern) && !preg_match('/(?<!\\\\)[aA]/', $pattern)) $ok = false;
    return ['pattern' => $pattern, 'value' => $value, 'expected' => $ok ? $date->format('Y-m-d H:i:s.u') : null];
}

/** Damage a value, in ASCII: PHP's `?` takes a byte where the crate takes a character. */
function mutate(string $value): string {
    $extra = [' ', '0', '1', '9', '-', '+', '/', ':', '.', 'a', 'p', 'm', 'x', '(', ')', ',', "\t", 'Z', 'T'];
    for ($n = mt_rand(1, 2); $n > 0; $n--) {
        $at = mt_rand(0, strlen($value));
        $value = match (mt_rand(0, 4)) {
            0 => substr($value, 0, $at),
            1 => substr($value, 0, $at) . pick($extra) . substr($value, $at),
            2 => substr($value, 0, $at) . substr($value, $at + 1),
            3 => substr($value, 0, $at) . pick($extra) . substr($value, $at + 1),
            4 => $value . pick($extra),
        };
    }
    return $value;
}

function moment(array $zones): DateTimeImmutable {
    $date = new DateTimeImmutable('@' . mt_rand(0, 4102444800));
    return $date->setTimezone(new DateTimeZone(pick($zones)))->modify('+' . mt_rand(0, 999999) . ' microseconds');
}

// 1. Pattern characters anywhere, whole and damaged values.
$readable = ['d', 'D', 'j', 'l', 'S', 'z', 'F', 'm', 'M', 'n', 'Y', 'y', 'a', 'A', 'g', 'h', 'G', 'H', 'i', 's', 'u', 'v', 'e', 'T', 'O', 'P', 'p', 'U', 'X', 'x'];
$specials = ['!', '|', '+', '*', '#', '?', ' ', '-', '/', ':', '.', ',', ';', '(', ')', '\\T', '\\x', 'q'];
$zones = ['UTC', 'Europe/Madrid', 'America/New_York', '+05:30', '-03:00', 'EST', 'CEST', 'Australia/Lord_Howe'];
$defaults = ['UTC', 'Europe/Madrid', 'America/Matamoros'];
$parse = [];
while (count($parse) < $count) {
    $pattern = '';
    for ($k = mt_rand(1, 5); $k > 0; $k--) {
        if (mt_rand(0, 3) === 0) $pattern .= pick($specials);
        $pattern .= pick($readable);
        if (mt_rand(0, 1) === 0) $pattern .= pick($specials);
    }
    // The value is the date written without the characters that only steer the reader.
    $value = moment($zones)->format(strtr(str_replace(['!', '|', '+'], '', $pattern), ['*' => 'q', '#' => '-', '?' => 'x']));
    if (mt_rand(0, 1) === 0) $value = mutate($value);
    $case = read_case($pattern, $value, pick($defaults));
    if ($case !== null) $parse[] = $case;
}

// 2. The strict reader.
$strictPatterns = ['d/m/Y', 'd/m/y', 'Y-m-d', 'Y-m-d H:i:s', 'd/m/Y h:i a', 'd/m/y h:i A', 'm/Y', 'j/n/Y G:i', 'M j, Y',
    'D, d M Y H:i:s O', 'Y-m-d\TH:i:sP', 'Y-m-d H:i:s.u', 'Y-m-d H:i:s.v', 'l jS F Y', 'H:i', 'h:i', 'g A', 'U', 'U.u',
    'Y z', 'Y-m-d e', 'Y-m-d T', 'Y-m-d p', 'X-m-d', 'x-m-d', 'd\/m\/Y \a\t H\h', 'Y-m-d|', 'Y-m-d+', 'Y#m', 'd*Y', '?d/m'];
$strict = [];
while (count($strict) < $count) {
    $pattern = pick($strictPatterns);
    $value = moment(['UTC', 'Europe/Madrid', '+05:30', 'EST'])->format($pattern);
    if (mt_rand(0, 1) === 0) $value = mutate($value);
    $case = strict_case($pattern, $value);
    if ($case !== null) $strict[] = $case;
}
foreach (['1', '-1', '-1.500000', '-0.500000', '-86400', '253402300799', '253402207201'] as $stamp) {
    foreach (['U', 'U.u'] as $pattern) $strict[] = strict_case($pattern, $stamp);
}
foreach (['9999-12-31', '0000-01-01', '1969-12-31', '2024-02-29', '2025-02-29'] as $day) $strict[] = strict_case('Y-m-d', $day);

// Formats that write the zone twice, as `O (T)`: the second one replaces the first.
$twice = ['Y-m-d H:i:s O (T)', 'D, d M Y H:i:s O (T)', 'Y-m-d H:i:s P [e]', 'Y-m-d\TH:i:sP[e]', 'd/m/Y H:i T P',
    'd/m/Y H:i e O', 'd/m/Y H:i O e', 'd/m/Y H:i T e', 'd/m/Y H:i e T', 'd/m/Y H:i p (e)', 'O e !H:i', 'e O !H:i', 'T U', 'e U'];
foreach ($twice as $pattern) {
    for ($n = 0; $n < 12; $n++) {
        $first = moment($zones);
        $value = $first->format(str_replace('!', '', $pattern));
        // Half of them damaged, and some with the two zones of different places.
        if ($n % 4 === 1) $value = mutate($value);
        if ($n % 4 === 3) {
            $other = $first->setTimezone(new DateTimeZone(pick($zones)));
            $value = preg_replace('/[^ (\[\])]+([\])]?)$/', $other->format('T') . '$1', $value);
        }
        $case = read_case($pattern, $value, pick($defaults));
        if ($case !== null) $parse[] = $case;
        $case = strict_case($pattern, $value);
        if ($case !== null) $strict[] = $case;
    }
}

// 3. Daylight saving changes: the minutes around each one, with the zone given apart and in the value.
$transitions = ['Europe/Madrid', 'Europe/London', 'America/Matamoros', 'America/New_York', 'America/Havana',
    'Australia/Sydney', 'Australia/Lord_Howe', 'America/Santiago'];
// What PHP's time zone data says, so that the test can tell apart a system with other data.
$data = [];
foreach ($transitions as $name) {
    $changes = (new DateTimeZone($name))->getTransitions(gmmktime(0, 0, 0, 1, 1, 2025), gmmktime(0, 0, 0, 1, 1, 2027));
    foreach (array_slice($changes, 1) as $change) {
        $data[] = ['zone' => $name, 'ts' => $change['ts'], 'offset' => $change['offset']];
        foreach ([-5400, -3600, -1800, -1, 0, 1, 1800, 3599, 3600, 5400] as $shift) {
            // The wall clock at the change, as the offset before it or after it reads it.
            foreach ([$change['offset'], $change['offset'] + 3600, $change['offset'] - 3600] as $offset) {
                if (mt_rand(0, 2) !== 0) continue;
                $local = gmdate('Y-m-d H:i:s', $change['ts'] + $offset + $shift);
                $parse[] = read_case('!Y-m-d H:i:s', $local, $name);
                $parse[] = read_case('!Y-m-d H:i:s e', "$local $name", 'UTC');
            }
        }
    }
}

// 4. The ends of the calendar and years before 1970.
foreach (['UTC', '+05:00', '-12:00', 'EST', 'America/Matamoros', 'America/Mexico_City', 'Europe/Madrid', 'Australia/Sydney'] as $name) {
    foreach (['9999-12-30 00:00:00', '9999-12-30 21:59:59', '9999-12-30 22:00:00', '9999-12-31 00:00:00', '9999-12-31 23:59:59'] as $local) {
        $parse[] = read_case('!Y-m-d H:i:s', $local, $name);
    }
}
foreach (['-0.5', '-1.5', '-1', '-86400.5', '-3600.000001', '-2208988800.999999', '0.5', '253402300799'] as $stamp) {
    $parse[] = read_case('!U.u', $stamp, 'UTC');
    $parse[] = read_case('U', $stamp, 'Europe/Madrid');
}

// 5. Formatting: years before Christ and after 9999, fractions before 1970, and the end of the calendar.
$format = [];
$tokens = 'Y|y|x|X|c|r|U|B|o|W|N|L|t|z|D|u';
$add = function (string $moment, string $zone, DateTimeImmutable $date) use (&$format, $tokens) {
    $format[] = ['moment' => $moment, 'zone' => $zone, 'pattern' => $tokens, 'expected' => $date->format($tokens)];
};
foreach (['UTC', '+05:30', '-03:00'] as $name) {
    foreach ([-9998, -1905, -401, -100, -99, -98, -5, -1, 0, 1, 5, 99, 100, 999, 1000, 1969, 9999] as $year) {
        $month = mt_rand(3, 12);
        $day = mt_rand(1, 28);
        $date = (new DateTimeImmutable('2000-01-01 10:20:30', new DateTimeZone($name)))->setDate($year, $month, $day);
        $add(sprintf('%s%04d-%02d-%02d 10:20:30', $year < 0 ? '-' : '', abs($year), $month, $day), $name, $date);
    }
    foreach (['1969-12-31 23:59:59.500000', '1969-12-31 00:00:00.000001', '1901-02-03 04:05:06.999999', '1970-01-01 00:00:00.500000'] as $moment) {
        $add($moment, $name, new DateTimeImmutable($moment, new DateTimeZone($name)));
    }
}
foreach (['UTC', 'America/Matamoros', 'Europe/Madrid', 'Australia/Sydney', 'Asia/Kolkata', 'EST'] as $name) {
    foreach (['9999-12-31 23:59:59.999999', '9999-12-31 00:00:00.000000', '9999-06-15 12:00:00.000000'] as $moment) {
        $add($moment, $name, new DateTimeImmutable($moment, new DateTimeZone($name)));
    }
}

// 6. `new DateTimeZone($text)`.
$names = ['+02:00', '+0200', '+02', '+2', '+02:', '+2:', '+2:5', '+230', '+2:30', '+02:3', '+053015', '+05:30:15',
    '-0330', 'GMT+2', 'GMT-03:30', 'GMT+0530', 'gmt+0530', 'gmt+2', 'UTC+2', 'utc', 'gmt', 'posixrules', 'Posixrules',
    'localtime', 'Factory', 'posix/UTC', 'right/UTC', 'SystemV/EST5EDT', 'Etc/Unknown', 'Etc/GMT+5', 'EST5EDT',
    'europe/madrid', 'Europe/Madrid ', 'Nowhere/City', '', 'A B', '02:00', '++2', '+123456789'];
// Left out: `+:2`, which PHP reads as `+00:00`, and minutes above 59 (`+0299`), which the crate refuses.
$names = array_merge($names, DateTimeZone::listIdentifiers(DateTimeZone::ALL_WITH_BC), array_map('strtoupper', ABBREVIATIONS));
$zoneCases = [];
foreach (array_unique($names) as $name) {
    try {
        $zone = new DateTimeZone($name);
        $type = ((array) $zone)['timezone_type'] ?? 3;
        $date = new DateTimeImmutable('2026-07-01', $zone);
        $offset = $type === 3 ? null : $date->getOffset();
        $zoneCases[] = ['text' => $name, 'expected' => $date->format('e'), 'offset' => $offset];
    } catch (Exception) {
        $zoneCases[] = ['text' => $name, 'expected' => null, 'offset' => null];
    }
}

$fixture = ['format' => $format, 'parse' => array_values(array_filter($parse)), 'strict' => array_values(array_filter($strict)),
    'zones' => $zoneCases, 'transitions' => $data, 'php' => PHP_VERSION, 'tzdata' => timezone_version_get()];
file_put_contents($output, json_encode($fixture, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES));
echo implode(', ', array_map(fn ($key) => count($fixture[$key]) . " $key", ['format', 'parse', 'strict', 'zones'])), " cases\n";
