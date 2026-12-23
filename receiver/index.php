<?php
// The only file that is asked for from outside.
declare(strict_types=1);

ini_set('display_errors', '0');
require __DIR__ . '/receiver.php';
$config = is_file(__DIR__ . '/config.php') ? require __DIR__ . '/config.php' : [];

$mail = static function (string $subject, string $text) use ($config): bool {
    return mail($config['to'], $subject, chunk_split(base64_encode($text)), [
        'From' => $config['from'],
        'MIME-Version' => '1.0',
        'Content-Type' => 'text/plain; charset=utf-8',
        'Content-Transfer-Encoding' => 'base64',
    ]);
};
$read = static fn (int $most): string => (string) file_get_contents('php://input', false, null, 0, $most);

[$status, $answer] = isset($config['to'], $config['from'])
    ? handle($_SERVER, $read, __DIR__ . '/state', $mail, time())
    : [503, ''];
http_response_code($status);
header('Content-Type: application/json');
header('Cache-Control: no-store');
header('X-Content-Type-Options: nosniff');
echo $answer;
