<?php
// Takes the anonymous problem reports of Caruspex and sends each one as a
// plain text mail. Nothing of a report stays on the web space, there is no
// way to read one from outside, and the address of the sender is never
// written down. See README.md in this folder.
declare(strict_types=1);

const MOST_BYTES = 65536;
// Reports from one sender in an hour, mails about the same problem in a day,
// mails in a day altogether, senders remembered in an hour.
const PER_SENDER = 10;
const PER_PROBLEM = 3;
const PER_DAY = 200;
const MOST_SENDERS = 5000;

// What a report may hold and how long each part may be; anything else in it
// is dropped (crates/caruspex-record/src/report.rs writes them).
const TEXTS = [
    'kind' => 40, 'app' => 200, 'system' => 200, 'language' => 40, 'page' => 40,
    'error' => 4000, 'words' => 4000, 'link' => 40, 'adapter' => 200,
    'protocol' => 200, 'brand' => 200, 'model' => 200, 'contact' => 200,
];
const LISTS = ['details' => 400, 'trace' => 400];

/** Text without control characters, at most $most characters of valid UTF-8. */
function plain(string $text, int $most): string
{
    $text = preg_replace('/[^\P{C}\n\t]/u', '', $text) ?? '';
    return preg_match('/^.{0,' . $most . '}/us', $text, $start) ? $start[0] : '';
}

/**
 * The second look at VINs. The app has cut them already; this is for a
 * version that has a bug. The first 11 characters say which car it is, the
 * last six which one of them.
 */
function without_vins(string $text): string
{
    $text = preg_replace_callback(
        '/(?<![A-Z0-9])(?=[A-Z0-9]*[0-9])([A-HJ-NPR-Z0-9]{11})[A-HJ-NPR-Z0-9]{6}(?![A-Z0-9])/i',
        static fn (array $m): string => $m[1] . '******',
        $text
    ) ?? '';
    // The same as bytes: 57 56 57 5A ...
    $byte = '(?:3[0-9]|4[1-9A-F]|5[0-9A])';
    return preg_replace_callback(
        "/(?<![0-9A-F])((?:{$byte} ?){11})(?:{$byte} ?){6,}/i",
        static fn (array $m): string => rtrim($m[1]) . ' ****** ',
        $text
    ) ?? '';
}

/** The known fields of a report, cleaned. Null if it is none. */
function report(string $body): ?array
{
    $json = json_decode($body, true, 4);
    if (!is_array($json) || ($json['format'] ?? null) !== 'caruspex-report' || !is_int($json['version'] ?? null)) {
        return null;
    }
    $report = [];
    foreach (TEXTS as $key => $most) {
        $value = $json[$key] ?? '';
        if (is_string($value) && $value !== '') {
            $report[$key] = without_vins(plain($value, $most));
        }
    }
    if (is_int($json['year'] ?? null)) {
        $report['year'] = (string) $json['year'];
    }
    foreach (LISTS as $key => $most) {
        $lines = is_array($json[$key] ?? null) ? array_filter($json[$key], 'is_string') : [];
        $lines = array_map(static fn (string $line): string => without_vins(plain($line, 1000)), array_slice($lines, 0, $most));
        if ($lines) {
            $report[$key] = "\n  " . implode("\n  ", $lines);
        }
    }
    // Without any of these there is nothing to look at.
    return isset($report['kind'], $report['app']) ? $report : null;
}

/** The same for the same problem: numbers in the error do not count. */
function problem(array $report): string
{
    $error = preg_replace('/\d+/', '#', $report['error'] ?? '');
    return substr(hash('sha256', implode("\0", [$report['app'], $report['kind'], $report['page'] ?? '', $error])), 0, 8);
}

/** Like K7M4-2QX9, without letters that look like digits. Not a counter. */
function number(): string
{
    $letters = '23456789ABCDEFGHJKMNPQRSTUVWXYZ';
    $number = '';
    for ($i = 0; $i < 8; $i++) {
        $number .= ($i === 4 ? '-' : '') . $letters[random_int(0, strlen($letters) - 1)];
    }
    return $number;
}

/**
 * Changes the counters under a lock. The file starts with a line that ends
 * PHP, so it shows nothing even if the web server hands it out.
 */
function counters(string $folder, int $now, callable $change): mixed
{
    $file = @fopen("$folder/counters.php", 'c+');
    if (!$file || !flock($file, LOCK_EX)) {
        return null;
    }
    $guard = "<?php exit; ?>\n";
    $c = json_decode(substr((string) stream_get_contents($file), strlen($guard)), true);
    $c = is_array($c) ? $c : [];
    if (($c['hour'] ?? 0) !== intdiv($now, 3600)) {
        // A new salt each hour: the sums of the last one mean nothing any more.
        $c['hour'] = intdiv($now, 3600);
        $c['salt'] = bin2hex(random_bytes(32));
        $c['senders'] = [];
    }
    if (($c['day'] ?? 0) !== intdiv($now, 86400)) {
        $c['day'] = intdiv($now, 86400);
        $c['mails'] = 0;
        $c['problems'] = [];
    }
    $answer = $change($c);
    rewind($file);
    ftruncate($file, 0);
    $written = fwrite($file, $guard . json_encode($c)) !== false;
    fclose($file);
    return $written ? $answer : null;
}

/** Counts the sender. False: too many. Null: the counters do not work. */
function sender_may(string $folder, string $address, int $now): ?bool
{
    return counters($folder, $now, static function (array &$c) use ($address): bool {
        // Only this sum with a salt that lives an hour, never the address.
        $sender = substr(hash_hmac('sha256', $address, $c['salt']), 0, 16);
        $seen = $c['senders'][$sender] ?? 0;
        if ($seen >= PER_SENDER || ($seen === 0 && count($c['senders']) >= MOST_SENDERS)) {
            return false;
        }
        $c['senders'][$sender] = $seen + 1;
        return true;
    });
}

/**
 * One request. $server is $_SERVER, $read gives the body, $mail sends
 * (subject, text) and says whether that worked. Returns [status, answer].
 */
function handle(array $server, callable $read, string $folder, callable $mail, int $now): array
{
    if (file_exists("$folder/off")) {
        return [410, ''];
    }
    if (($server['REQUEST_METHOD'] ?? '') !== 'POST') {
        return [405, ''];
    }
    if (!preg_match('~^application/json\s*(;|$)~i', $server['CONTENT_TYPE'] ?? '')) {
        return [415, ''];
    }
    $length = $server['CONTENT_LENGTH'] ?? '';
    if (!ctype_digit((string) $length) || (int) $length === 0) {
        return [400, ''];
    }
    if ((int) $length > MOST_BYTES) {
        return [413, ''];
    }
    // Before anything is read.
    $may = sender_may($folder, $server['REMOTE_ADDR'] ?? '', $now);
    if ($may !== true) {
        return [$may === null ? 503 : 429, ''];
    }
    $body = $read(MOST_BYTES + 1);
    if (strlen($body) > MOST_BYTES) {
        return [413, ''];
    }
    $report = report($body);
    if ($report === null) {
        return [422, ''];
    }
    $problem = problem($report);
    $number = number();
    // Counted before the mail goes out, so a flood cannot slip through.
    $times = counters($folder, $now, static function (array &$c) use ($problem): int {
        $times = ($c['problems'][$problem] ?? 0) + 1;
        if ($times <= PER_PROBLEM) {
            if ($c['mails'] >= PER_DAY) {
                return 0;
            }
            $c['mails']++;
        }
        $c['problems'][$problem] = $times;
        return $times;
    });
    if (!$times) {
        return [503, ''];
    }
    if ($times <= PER_PROBLEM) {
        $lines = ["number: $number", "problem: $problem"];
        foreach ($report as $key => $value) {
            $lines[] = "$key: $value";
        }
        if ($times === PER_PROBLEM) {
            $lines[] = '';
            $lines[] = 'More reports of this problem today are counted, not sent.';
        }
        // Nothing foreign gets into the subject but these two, and only
        // harmless characters of them.
        $safe = static fn (string $s): string => substr(preg_replace('/[^A-Za-z0-9._-]/', '', $s) ?? '', 0, 24);
        if (!$mail("[$problem] Caruspex {$safe($report['app'])} {$safe($report['kind'])}", implode("\n", $lines) . "\n")) {
            return [503, ''];
        }
    }
    return [200, json_encode(['number' => $number])];
}
