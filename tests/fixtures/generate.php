<?php
// Regenerates tests/fixtures/php_oracle.json with the PHP on this machine: `php tests/fixtures/generate.php [output]`.
// SEED and COUNT choose the random cases. Every expected value is what PHP itself answers; the Rust tests compare against it.

date_default_timezone_set('UTC');

$tokens = str_split('dDjlNSwzWFmMntLoXxYyaABgGhHisuveIOPpTZcrU');
$moments = [
    '2026-02-10 13:05:09.123456',
    '2024-02-29 00:00:00.5',
    '2021-01-03 12:00:00',
    '2020-12-31 23:59:59.999999',
    '2026-07-01 08:30:00',
    '2026-03-29 03:30:00',
    '2026-11-01 01:30:00',
    '1999-01-01 00:00:00',
    '0999-06-15 10:00:00',
    '2026-03-22 22:22:22',
    '2026-08-11 11:11:11',
    '2026-12-13 14:00:00',
];
$zones = ['UTC', 'Europe/Madrid', 'America/New_York', 'Asia/Kolkata', '+05:30', '-03:00', 'EST', 'CEST', 'Australia/Lord_Howe', 'Pacific/Apia', '+00:00', 'GMT', 'Z', 'WET', 'Europe/London', 'Etc/UTC', 'America/Sao_Paulo'];

$format = [];
foreach ($moments as $moment) {
    foreach ($zones as $zone) {
        $date = new DateTimeImmutable($moment, new DateTimeZone($zone));
        foreach ($tokens as $token) {
            $format[] = ['moment' => $moment, 'zone' => $zone, 'pattern' => $token, 'expected' => $date->format($token)];
        }
        foreach (['l jS \of F Y h:i:s A', 'D, d M Y H:i:s O', 'Y-m-d\TH:i:s.vP', '\\\\Y \Y Y', 'g:ia', 'jS F, Y', 'Y-m-d q', '! #?*|+'] as $pattern) {
            $format[] = ['moment' => $moment, 'zone' => $zone, 'pattern' => $pattern, 'expected' => $date->format($pattern)];
        }
    }
}

$parse = [];
$cases = [
    ['d/m/Y', '10/02/2026'], ['j-n-y', '5-3-26'], ['j-n-y', '5-3-70'], ['Y-m-d H:i:s', '2026-02-10 13:05:09'],
    ['Y-m-d\TH:i:sP', '2026-02-10T13:05:09+01:00'], ['Y-m-d\TH:i:sP', '2026-02-10T13:05:09Z'],
    ['Y-m-d\TH:i:sO', '2026-02-10T13:05:09-0530'], ['Y-m-d H:i:s e', '2026-02-10 13:05:09 Europe/Madrid'],
    ['Y-m-d H:i:s e', '2026-02-10 13:05:09 America/New_York'], ['Y-m-d H:i:s e', '2026-02-10 13:05:09 Etc/UTC'], ['Y-m-d H:i:s e', '2026-02-10 13:05:09 utc'], ['Y-m-d H:i:s T', '2026-02-10 13:05:09 gmt'], ['Y-m-d H:i:s T', '2026-02-10 13:05:09 Z'], ['Y-m-d H:i:s T', '2026-02-10 13:05:09 EST'],
    ['Y-m-d H:i:s T', '2026-07-01 10:00:00 CEST'], ['Y-m-d H:i:s e', '2026-02-10 13:05:09 UTC'],
    ['Y-m-d H:i:s e', '2026-02-10 13:05:09 +02:00'], ['Y-m-d H:i:s e', '2026-02-10 13:05:09 GMT+2'],
    ['Y-m-d H:i:s e', '2026-02-10 13:05:09 Nowhere/City'],
    ['D, d M Y H:i:s O', 'Tue, 10 Feb 2026 13:05:09 +0100'], ['D d M Y', 'Mon 10 Feb 2026'],
    ['l jS F Y', 'Tuesday 10th February 2026'], ['l jS F Y', 'tuesday 1ST february 2026'],
    ['M j, Y g:ia', 'Feb 3, 2026 4:05pm'], ['M j, Y g:i a', 'Feb 3, 2026 4:05 p.m.'], ['F Y', 'sept 2026'],
    ['g:i A', '12:00 AM'], ['g:i A', '12:30 PM'], ['h:i a', '12:30 pm'], ['h:i a', '13:00 pm'], ['g:i A', '1:05 AM'],
    ['U', '1770723909'], ['U', '-86400'], ['U e', '1770723909 Europe/Madrid'],
    ['Y z', '2026 40'], ['Y z', '2026 365'], ['Y z', '2026 366'], ['Y z', '2026 400'], ['Y z', '2024 365'], ['z Y', '40 2026'],
    ['!d/m/Y', '10/02/2026'], ['d/m/Y|', '10/02/2026'], ['d/m/Y H|', '10/02/2026 7'], ['d/m/Y+', '10/02/2026 trailing'],
    ['d/m/Y', '10/02/2026 x'], ['d/m/Y', '10/02/202'], ['d/m/Y', '31/02/2026'], ['d/m/Y', '29/02/2025'], ['d/m/Y', '29/02/2024'],
    ['H:i', '25:00'], ['H:i', '23:60'], ['H:i', '7:05'], ['H:i:s', '07:05'], ['H:i', '07:5'],
    ['Y-m-d H:i:s.u', '2026-02-10 13:05:09.5'], ['Y-m-d H:i:s.u', '2026-02-10 13:05:09.123456'],
    ['Y-m-d H:i:s.v', '2026-02-10 13:05:09.5'], ['Y-m-d H:i:s.v', '2026-02-10 13:05:09.123'],
    ['Y-m-d H:i:s.v', '2026-02-10 13:05:09.1234'],
    ['Y-m-d ?', '2026-02-10 x'], ['Y-m-d *', '2026-02-10 foo'], ['Y#m#d', '2026/02/10'], ['Y#m#d', '2026-02-10'],
    ['Y#m#d', '2026a02a10'], ['d m Y', '10   02 2026'], ['d m Y', '10 02 2026'], ['d/m/Y H:i', '10/02/2026'],
    ['Y', '2026'], ['Y', '26'], ['y', '26'], ['y', '6'], ['m/d', '02/10'], ['H:i', '10:30'], ['i', '45'], ['s', '09'],
    ['x-m-d', '2026-02-10'], ['X-m-d', '+2026-02-10'], ['X-m-d', '2026-02-10'],
    ['\Y\m\d d', 'Ymd 05'], ['d\/m', '05/06'], ['Y-m-d\TH:i:s', '2026-02-10T13:05:09'],
    ['Y-m-d H:i:s', '2026-03-29 02:30:00'], ['Y-m-d H:i:s e', '2026-03-29 02:30:00 Europe/Madrid'],
    ['Y-m-d H:i:s e', '2026-10-25 02:30:00 Europe/Madrid'],
    ['N', '3'], ['W', '10'], ['Y-m-d t', '2026-02-10 28'], ['Y-m-d B', '2026-02-10 500'], ['c', '2026-02-10T13:05:09+01:00'],
    ['d/m/Y', ''], ['', ''], ['', 'x'], ['d', 'a10'], ['m', 'feb'], ['M', '10'], ['D', '10'],
];
foreach (['UTC', 'Europe/Madrid', 'Asia/Kolkata'] as $default) {
    $zone = new DateTimeZone($default);
    foreach ($cases as [$pattern, $value]) {
        // PHP has no clock hook: record the "now" it used, retrying if the second ticked during the parse.
        do {
            $before = new DateTimeImmutable('now', $zone);
            $date = @DateTimeImmutable::createFromFormat($pattern, $value, $zone);
            $errors = DateTimeImmutable::getLastErrors();
            $after = new DateTimeImmutable('now', $zone);
        } while ($before->format('Y-m-d H:i:s') !== $after->format('Y-m-d H:i:s'));

        // A warning (a date that does not exist, an hour above 23) is an error here.
        $failed = $date === false || ($errors && ($errors['warning_count'] > 0 || $errors['error_count'] > 0));
        $explicitMicro = str_contains($pattern, 'u') || str_contains($pattern, 'v');
        $parse[] = [
            'pattern' => $pattern,
            'value' => $value,
            'now' => $before->format('Y-m-d H:i:s.u'),
            'zone' => $default,
            'expected' => $failed ? null : $date->format($explicitMicro ? 'Y-m-d H:i:s.u|e|P' : 'Y-m-d H:i:s|e|P'),
            'micro' => $explicitMicro,
        ];
    }
}

// Random patterns of tokens createFromFormat() reads: format a moment with PHP, then read it back with PHP.
mt_srand((int) (getenv('SEED') ?: 20260101));
$readable = ['d', 'D', 'j', 'l', 'S', 'z', 'F', 'm', 'M', 'n', 'Y', 'y', 'a', 'A', 'g', 'h', 'G', 'H', 'i', 's', 'u', 'v', 'e', 'T', 'O', 'P', 'p', 'U', 'X', 'x'];
$joiners = [' ', '-', '/', ':', ', ', '.', 'T', '\\T', '', '#', '?', '*'];
$fuzzZones = ['UTC', 'Europe/Madrid', 'America/New_York', '+05:30', '-03:00', 'EST', 'Australia/Lord_Howe']; // not Asia/Kolkata: PHP reads its IST as Israel's
for ($n = 0; $n < (int) (getenv('COUNT') ?: 1500); $n++) {
    $count = mt_rand(1, 6);
    $pattern = '';
    for ($k = 0; $k < $count; $k++) {
        $pattern .= $readable[mt_rand(0, count($readable) - 1)] . ($k < $count - 1 ? $joiners[mt_rand(0, count($joiners) - 1)] : '');
    }
    if (mt_rand(0, 9) === 0) {
        $pattern = ['!', '|'][mt_rand(0, 1)] === '!' ? '!' . $pattern : $pattern . '|';
    }
    $zoneName = $fuzzZones[mt_rand(0, count($fuzzZones) - 1)];
    $moment = new DateTimeImmutable('@' . mt_rand(0, 4102444800), new DateTimeZone('UTC'));
    $moment = $moment->setTimezone(new DateTimeZone($zoneName))->modify('+' . mt_rand(0, 999999) . ' microseconds');
    // Known difference, not copied: `z` after a time field, with others unset, makes timelib normalize the unset
    // marker into the date.
    $z = strrpos($pattern, 'z');
    if ($z !== false && $pattern[0] !== '!' && preg_match('/[HGhgisuvU]/', substr($pattern, 0, $z))) {
        continue;
    }
    // Known difference, not copied: PHP's day names also take units of time, so `DS` of a Monday the 10th ("Month")
    // reads back by accident.
    if (preg_match('/[Dl]/', $pattern) && str_contains($moment->format($pattern), 'Month')) {
        continue;
    }
    $cases2[] = [$pattern, $moment->format($pattern)];
}
foreach (['UTC', 'Europe/Madrid'] as $default) {
    $zone = new DateTimeZone($default);
    foreach ($cases2 as [$pattern, $value]) {
        do {
            $before = new DateTimeImmutable('now', $zone);
            $date = @DateTimeImmutable::createFromFormat($pattern, $value, $zone);
            $errors = DateTimeImmutable::getLastErrors();
            $after = new DateTimeImmutable('now', $zone);
        } while ($before->format('Y-m-d H:i:s') !== $after->format('Y-m-d H:i:s'));
        $failed = $date === false || ($errors && ($errors['warning_count'] > 0 || $errors['error_count'] > 0));
        $explicitMicro = str_contains($pattern, 'u') || str_contains($pattern, 'v');
        $parse[] = [
            'pattern' => $pattern, 'value' => $value, 'now' => $before->format('Y-m-d H:i:s.u'), 'zone' => $default,
            'expected' => $failed ? null : $date->format($explicitMicro ? 'Y-m-d H:i:s.u|e|P' : 'Y-m-d H:i:s|e|P'),
            'micro' => $explicitMicro,
        ];
    }
}

file_put_contents($argv[1] ?? __DIR__ . '/php_oracle.json', json_encode(['format' => $format, 'parse' => $parse], JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES));
echo count($format), " format cases, ", count($parse), " parse cases\n";
