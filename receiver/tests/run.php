<?php
// php receiver/tests/run.php : the receiver without a web server, then once
// through PHP's own one. No framework.
declare(strict_types=1);

require __DIR__ . '/../receiver.php';

$failed = 0;
function check(string $what, bool $fine): void
{
    global $failed;
    echo $fine ? "ok    $what\n" : "FAIL  $what\n";
    $failed += $fine ? 0 : 1;
}

function folder(): string
{
    $folder = sys_get_temp_dir() . '/caruspex-receiver-' . bin2hex(random_bytes(6));
    mkdir($folder);
    return $folder;
}

$mails = [];
$mail = function (string $subject, string $text) use (&$mails): bool {
    $mails[] = [$subject, $text];
    return true;
};
$sample = ['format' => 'caruspex-report', 'version' => 1, 'kind' => 'connect', 'app' => '0.31.0', 'page' => 'connect', 'error' => 'No answer from COM3'];
$ask = function (string $folder, $report, array $server = [], int $now = 1_800_000_000, ?callable $send = null) use ($mail): array {
    $body = is_string($report) ? $report : json_encode($report);
    $server += ['REQUEST_METHOD' => 'POST', 'CONTENT_TYPE' => 'application/json', 'CONTENT_LENGTH' => (string) strlen($body), 'REMOTE_ADDR' => '192.0.2.7'];
    return handle($server, static fn (int $most): string => substr($body, 0, $most), $folder, $send ?? $mail, $now);
};

// A report arrives.
$f = folder();
[$status, $answer] = $ask($f, $sample + ['trace' => ['> 0100 -> 41 00 BE'], 'year' => 2004, 'secret' => 'drop me']);
check('a report is taken', $status === 200);
check('with a number the app understands', preg_match('/^[A-Z0-9]{4}-[A-Z0-9]{4}$/', json_decode($answer, true)['number']) === 1);
check('one mail', count($mails) === 1);
check('the mail holds the report', str_contains($mails[0][1], 'No answer from COM3') && str_contains($mails[0][1], '41 00 BE') && str_contains($mails[0][1], 'year: 2004'));
check('unknown fields are dropped', !str_contains($mails[0][1], 'drop me'));
check('no address in the mail', !str_contains(implode('', $mails[0]), '192.0.2.7'));
check('no address in the counters', !str_contains(file_get_contents("$f/counters.php"), '192.0.2.7'));
check('the counters show nothing', str_starts_with(file_get_contents("$f/counters.php"), '<?php exit;'));

// What is not a report.
$f = folder();
check('GET', $ask($f, $sample, ['REQUEST_METHOD' => 'GET'])[0] === 405);
check('a form', $ask($f, $sample, ['CONTENT_TYPE' => 'text/plain'])[0] === 415);
check('no length', $ask($f, $sample, ['CONTENT_LENGTH' => ''])[0] === 400);
check('too long', $ask($f, $sample, ['CONTENT_LENGTH' => '65537'])[0] === 413);
check('longer than it says', $ask($f, str_repeat('x', 70000), ['CONTENT_LENGTH' => '10'])[0] === 413);
foreach (['no json' => '{', 'a list' => '[]', 'a number' => '7', 'another format' => ['format' => 'x', 'version' => 1], 'too deep' => str_repeat('[', 50) . str_repeat(']', 50)] as $what => $body) {
    check($what, $ask($f, $body, ['REMOTE_ADDR' => $what])[0] === 422);
}
$ask($f, ['app' => ['a' => 1]] + $sample, ['REMOTE_ADDR' => 'types']);
check('wrong types do no harm', $ask($f, ['error' => 5, 'trace' => 'x', 'year' => 'y'] + $sample, ['REMOTE_ADDR' => 'types'])[0] === 200);
check('broken UTF-8', $ask($f, '{"format":"caruspex-report","version":1,"kind":"a","app":"' . "\xff" . '"}', ['REMOTE_ADDR' => 'utf'])[0] === 422);

// Nothing foreign in the header of the mail.
$mails = [];
$ask(folder(), ['kind' => "a\r\nBcc: x@example.org", 'app' => "1\n2"] + $sample);
check('one line of subject', !preg_match('/[\r\n:@]/', $mails[0][0]));

// VINs, should the app miss one.
$vin = 'WVWZZZ8ZX3W012345';
$hex = implode(' ', str_split(strtoupper(bin2hex($vin)), 2));
foreach (["VIN $vin.", strtolower($vin), $hex, str_replace(' ', '', $hex), "62 F1 90 $hex", "31 $hex 00"] as $text) {
    $out = without_vins($text);
    check("cut: $text", !str_contains(strtoupper($out), '012345') && !str_contains(str_replace(' ', '', $out), '303132333435'));
}
check('words stay', without_vins('Zentralverriegelung geht nicht') === 'Zentralverriegelung geht nicht');
check('answers stay', without_vins('41 00 BE 3E B8 11 7F 22 31') === '41 00 BE 3E B8 11 7F 22 31');

// Floods.
$f = folder();
$codes = [];
for ($i = 0; $i < 12; $i++) {
    $codes[] = $ask($f, ['error' => str_repeat('x', $i)] + $sample)[0];
}
check('ten an hour from one sender', array_count_values($codes) === [200 => 10, 429 => 2]);
check('another sender is not held up', $ask($f, $sample, ['REMOTE_ADDR' => '192.0.2.8'])[0] === 200);
check('an hour later again', $ask($f, $sample, [], 1_800_003_600)[0] === 200);

$f = folder();
$mails = [];
for ($i = 0; $i < 8; $i++) {
    $status = $ask($f, ['error' => "No answer from COM$i"] + $sample, ['REMOTE_ADDR' => "s$i"])[0];
}
check('three mails about the same problem', count($mails) === 3 && $status === 200);

$f = folder();
$mails = [];
for ($i = 0; $i < 205; $i++) {
    $status = $ask($f, ['page' => "p$i"] + $sample, ['REMOTE_ADDR' => "s$i"])[0];
}
check('200 mails a day', count($mails) === 200 && $status === 503);
check('the next day again', $ask($f, $sample, [], 1_800_086_400)[0] === 200);

// Trouble on this side.
check('the mail does not go out', $ask(folder(), $sample, [], 1_800_000_000, static fn (): bool => false)[0] === 503);
check('no counters, no mail', $ask('/does/not/exist', $sample)[0] === 503);
$f = folder();
file_put_contents("$f/counters.php", 'broken');
check('broken counters start anew', $ask($f, $sample)[0] === 200);
touch("$f/off");
check('switched off', $ask($f, $sample)[0] === 410);

// Once for real, with PHP's web server and a program in place of sendmail.
$site = folder();
foreach (['index.php', 'receiver.php'] as $name) {
    copy(__DIR__ . "/../$name", "$site/$name");
}
mkdir("$site/state");
file_put_contents("$site/config.php", "<?php return ['to' => 'to@example.org', 'from' => 'from@example.org'];");
$port = 20000 + random_int(0, 20000);
$server = proc_open(
    [PHP_BINARY, '-d', "sendmail_path=tee $site/mail.txt", '-S', "127.0.0.1:$port", '-t', $site],
    [1 => ['file', '/dev/null', 'w'], 2 => ['file', '/dev/null', 'w']],
    $pipes
);
for ($i = 0; $i < 50 && !@fsockopen('127.0.0.1', $port); $i++) {
    usleep(100_000);
}
$post = static function (string $path, string $body) use ($port): array {
    $answer = (string) @file_get_contents("http://127.0.0.1:$port/$path", false, stream_context_create(['http' => [
        'method' => 'POST', 'header' => 'Content-Type: application/json', 'content' => $body, 'ignore_errors' => true,
    ]]));
    return [(int) explode(' ', $http_response_header[0] ?? '0 0')[1], $answer];
};
[$status, $answer] = $post('', json_encode($sample + ['words' => 'Größe']));
check('over HTTP', $status === 200 && isset(json_decode($answer, true)['number']));
$sent = (string) @file_get_contents("$site/mail.txt");
[$head, $text] = explode("\n\n", str_replace("\r", '', $sent), 2) + ['', ''];
check('to the right address, as plain text', str_contains($head, 'To: to@example.org') && str_contains($head, 'text/plain; charset=utf-8'));
check('the whole text', str_contains((string) base64_decode($text), 'words: Größe'));
check('counters over HTTP show nothing', $post('state/counters.php', '')[1] === '');
check('config over HTTP shows nothing', $post('config.php', '')[1] === '');
proc_terminate($server);

echo $failed ? "$failed failed\n" : "all fine\n";
exit($failed ? 1 : 0);
