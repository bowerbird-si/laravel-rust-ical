<?php

// Runs every case in ../cases through eluceo/ical and writes ../fixtures/<group>.json with a
// provenance header plus ../fixtures/manifest.json.

declare(strict_types=1);

date_default_timezone_set('UTC');

require __DIR__ . '/vendor/autoload.php';

use Eluceo\iCal\Domain\Collection\EventsArray;
use Eluceo\iCal\Domain\Collection\EventsGenerator;
use Eluceo\iCal\Domain\Entity\Attendee;
use Eluceo\iCal\Domain\Entity\Calendar;
use Eluceo\iCal\Domain\Entity\Event;
use Eluceo\iCal\Domain\Entity\TimeZone;
use Eluceo\iCal\Domain\Enum\CalendarUserType;
use Eluceo\iCal\Domain\Enum\EventStatus;
use Eluceo\iCal\Domain\Enum\MsBusyStatus;
use Eluceo\iCal\Domain\Enum\ParticipationStatus;
use Eluceo\iCal\Domain\Enum\RoleType;
use Eluceo\iCal\Domain\Enum\TimeZoneTransitionType;
use Eluceo\iCal\Domain\ValueObject\Alarm;
use Eluceo\iCal\Domain\ValueObject\Alarm\AbsoluteDateTimeTrigger;
use Eluceo\iCal\Domain\ValueObject\Alarm\AudioAction;
use Eluceo\iCal\Domain\ValueObject\Alarm\DisplayAction;
use Eluceo\iCal\Domain\ValueObject\Alarm\EmailAction;
use Eluceo\iCal\Domain\ValueObject\Alarm\RelativeTrigger;
use Eluceo\iCal\Domain\ValueObject\Attachment;
use Eluceo\iCal\Domain\ValueObject\BinaryContent;
use Eluceo\iCal\Domain\ValueObject\Category;
use Eluceo\iCal\Domain\ValueObject\Date;
use Eluceo\iCal\Domain\ValueObject\DateTime as IcalDateTime;
use Eluceo\iCal\Domain\ValueObject\EmailAddress;
use Eluceo\iCal\Domain\ValueObject\GeographicPosition;
use Eluceo\iCal\Domain\ValueObject\Location;
use Eluceo\iCal\Domain\ValueObject\Member;
use Eluceo\iCal\Domain\ValueObject\MultiDay;
use Eluceo\iCal\Domain\ValueObject\Organizer;
use Eluceo\iCal\Domain\ValueObject\SingleDay;
use Eluceo\iCal\Domain\ValueObject\TimeSpan;
use Eluceo\iCal\Domain\ValueObject\Timestamp;
use Eluceo\iCal\Domain\ValueObject\TimeZoneTransition;
use Eluceo\iCal\Domain\ValueObject\UniqueIdentifier;
use Eluceo\iCal\Domain\ValueObject\Uri;
use Eluceo\iCal\Presentation\Component;
use Eluceo\iCal\Presentation\Component\Property;
use Eluceo\iCal\Presentation\Component\Property\Parameter;
use Eluceo\iCal\Presentation\Component\Property\Value;
use Eluceo\iCal\Presentation\Component\Property\Value\AppleLocationGeoValue;
use Eluceo\iCal\Presentation\Component\Property\Value\BinaryValue;
use Eluceo\iCal\Presentation\Component\Property\Value\BooleanValue;
use Eluceo\iCal\Presentation\Component\Property\Value\DateTimeValue;
use Eluceo\iCal\Presentation\Component\Property\Value\DateValue;
use Eluceo\iCal\Presentation\Component\Property\Value\DurationValue;
use Eluceo\iCal\Presentation\Component\Property\Value\GeoValue;
use Eluceo\iCal\Presentation\Component\Property\Value\IntegerValue;
use Eluceo\iCal\Presentation\Component\Property\Value\ListValue;
use Eluceo\iCal\Presentation\Component\Property\Value\QuotedUriValue;
use Eluceo\iCal\Presentation\Component\Property\Value\TextValue;
use Eluceo\iCal\Presentation\Component\Property\Value\UriValue;
use Eluceo\iCal\Presentation\Component\Property\Value\UtcOffsetValue;
use Eluceo\iCal\Presentation\ContentLine;
use Eluceo\iCal\Presentation\Factory\AlarmFactory;
use Eluceo\iCal\Presentation\Factory\CalendarFactory;
use Eluceo\iCal\Presentation\Factory\DateTimeFactory;
use Eluceo\iCal\Presentation\Factory\EventFactory;
use Eluceo\iCal\Presentation\Factory\TimeZoneFactory;

$casesDir = dirname(__DIR__) . '/cases';
$outDir = dirname(__DIR__) . '/fixtures';
@mkdir($outDir, 0o755, true);

// Remove stale fixture JSON files before regenerating.
foreach (glob($outDir . '/*.json') ?: [] as $stale) {
    @unlink($stale);
}

$installed = json_decode((string) file_get_contents(__DIR__ . '/vendor/composer/installed.json'), true, flags: JSON_THROW_ON_ERROR);
$versions = [];
foreach ($installed['packages'] ?? $installed as $package) {
    $versions[$package['name']] = $package['version'];
}
ksort($versions);

$caseFiles = glob($casesDir . '/*.json') ?: [];
sort($caseFiles);

$manifestFiles = [];
$totalCases = 0;

foreach ($caseFiles as $file) {
    $group = basename($file, '.json');
    $cases = json_decode((string) file_get_contents($file), true, flags: JSON_THROW_ON_ERROR);
    $out = [];
    foreach ($cases['cases'] as $case) {
        $out[] = ['id' => $case['id'], 'out' => dispatch($case)];
    }
    $fixture = [
        'generated_by' => [
            'generator' => 'conformance/php/generate.php',
            'php' => PHP_MAJOR_VERSION . '.' . PHP_MINOR_VERSION,
            'packages' => $versions,
        ],
        'group' => $group,
        'cases' => $out,
    ];
    $outName = "$group.json";
    file_put_contents(
        "$outDir/$outName",
        json_encode($fixture, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE) . "\n"
    );
    $manifestFiles[$outName] = count($out);
    $totalCases += count($out);
}

$manifest = [
    'format_version' => 1,
    'generator' => 'conformance/php/generate.php',
    'php' => PHP_MAJOR_VERSION . '.' . PHP_MINOR_VERSION,
    'packages' => $versions,
    'files' => $manifestFiles,
    'total_cases' => $totalCases,
];

file_put_contents(
    "$outDir/manifest.json",
    json_encode($manifest, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE) . "\n"
);

/** @param array<string, mixed> $case */
function dispatch(array $case): mixed
{
    return match ($case['fn']) {
        'render_value' => (string) buildValue($case['value']),
        'render_parameter' => (string) buildParameter($case['parameter']),
        'render_property' => (string) buildProperty($case['property']),
        'render_datetime_property' => (string) (new DateTimeFactory())->createProperty(
            $case['property_name'],
            buildPointInTime($case['point_in_time'])
        ),
        'render_component' => (string) buildComponent($case['component']),
        'render_content_line' => (string) new ContentLine($case['line']),
        'validate_email' => validateEmail($case['email']),
        'validate_uri' => validateUri($case['uri']),
        'validate_geo' => validateGeo((float) $case['latitude'], (float) $case['longitude']),
        'date_add' => dateAdd($case['date'], $case['interval']),
        'render_alarm' => (string) (new AlarmFactory())->createComponent(buildAlarm($case['alarm'])),
        'render_timezone' => renderTimeZone($case['timezone']),
        'render_event' => (string) (new EventFactory())->createComponent(buildEvent($case['event'])),
        'render_calendar' => (string) (new CalendarFactory())->createCalendar(buildCalendar($case['calendar'])),
        default => throw new InvalidArgumentException("unknown fn {$case['fn']}"),
    };
}

/** @return array<string, mixed> */
function validateEmail(string $email): array
{
    try {
        $obj = new EmailAddress($email);

        return ['ok' => true, 'email' => $obj->getEmailAddress(), 'uri' => $obj->toUri()->getUri()];
    } catch (InvalidArgumentException $e) {
        return ['ok' => false, 'error' => $e->getMessage()];
    }
}

/** @return array<string, mixed> */
function validateUri(string $uri): array
{
    try {
        $obj = new Uri($uri);

        return ['ok' => true, 'uri' => $obj->getUri()];
    } catch (InvalidArgumentException $e) {
        return ['ok' => false, 'error' => $e->getMessage()];
    }
}

/** @return array<string, mixed> */
function validateGeo(float $lat, float $lon): array
{
    try {
        $obj = new GeographicPosition($lat, $lon);

        return ['ok' => true, 'latitude' => $obj->getLatitude(), 'longitude' => $obj->getLongitude()];
    } catch (InvalidArgumentException $e) {
        return ['ok' => false, 'error' => $e->getMessage()];
    }
}

/** @return array<string, mixed> */
function dateAdd(string $dateStr, array $intervalSpec): array
{
    try {
        $date = new Date(parseDateOnly($dateStr));
        $added = $date->add(buildInterval($intervalSpec));

        return ['ok' => true, 'date' => (string) new DateValue($added)];
    } catch (InvalidArgumentException $e) {
        return ['ok' => false, 'error' => $e->getMessage()];
    }
}

function parseDateOnly(string $dateStr): DateTimeImmutable
{
    $dt = DateTimeImmutable::createFromFormat('!Y-m-d', $dateStr, new DateTimeZone('UTC'));
    if (!$dt instanceof DateTimeImmutable) {
        throw new InvalidArgumentException("Invalid date: $dateStr");
    }

    return $dt;
}

/** @param array<string, mixed> $spec */
function parsePhpDateTime(array $spec): DateTimeImmutable
{
    $tzName = $spec['timezone'] ?? 'UTC';
    $tz = new DateTimeZone($tzName);
    $dt = DateTimeImmutable::createFromFormat('!Y-m-d H:i:s', $spec['datetime'], $tz);
    if (!$dt instanceof DateTimeImmutable) {
        throw new InvalidArgumentException("Invalid datetime: {$spec['datetime']}");
    }

    return $dt;
}

/** @param array<string, mixed> $spec */
function buildPointInTime(array $spec): Timestamp|IcalDateTime
{
    $phpDt = parsePhpDateTime($spec);
    if (($spec['kind'] ?? 'timestamp') === 'datetime') {
        return new IcalDateTime($phpDt, (bool) ($spec['apply_timezone'] ?? false));
    }

    return new Timestamp($phpDt);
}

/** @param array<string, mixed> $spec */
function buildInterval(array $spec): DateInterval
{
    if (isset($spec['iso'])) {
        $interval = new DateInterval($spec['iso']);
        if (!empty($spec['negative'])) {
            $interval->invert = 1;
        }

        return $interval;
    }

    if (isset($spec['date_string'])) {
        $interval = DateInterval::createFromDateString($spec['date_string']);
        if (!$interval instanceof DateInterval) {
            throw new InvalidArgumentException("Invalid date string: {$spec['date_string']}");
        }

        return $interval;
    }

    throw new InvalidArgumentException('Interval requires iso or date_string');
}

/** @param array<string, mixed> $spec */
function buildValue(array $spec): Value
{
    return match ($spec['type']) {
        'text' => new TextValue($spec['value']),
        'boolean' => new BooleanValue((bool) $spec['value']),
        'integer' => new IntegerValue((int) $spec['value']),
        'duration' => new DurationValue(buildInterval($spec['interval'])),
        'date' => new DateValue(new Date(parseDateOnly($spec['date']))),
        'datetime' => new DateTimeValue(buildPointInTime($spec['point_in_time'])),
        'geo' => new GeoValue(new GeographicPosition((float) $spec['latitude'], (float) $spec['longitude'])),
        'apple_geo' => new AppleLocationGeoValue(new GeographicPosition((float) $spec['latitude'], (float) $spec['longitude'])),
        'binary' => new BinaryValue(new BinaryContent(base64_decode($spec['bytes_base64'], true))),
        'uri' => new UriValue(new Uri($spec['uri'])),
        'quoted_uri' => new QuotedUriValue(new Uri($spec['uri'])),
        'utc_offset' => UtcOffsetValue::fromSeconds((int) $spec['seconds']),
        'list' => new ListValue(array_map(buildValue(...), $spec['values'])),
        default => throw new InvalidArgumentException("Unknown value type: {$spec['type']}"),
    };
}

/** @param array<string, mixed> $spec */
function buildParameter(array $spec): Parameter
{
    return new Parameter($spec['name'], buildValue($spec['value']));
}

/** @param array<string, mixed> $spec */
function buildProperty(array $spec): Property
{
    $params = array_map(buildParameter(...), $spec['parameters'] ?? []);

    return new Property($spec['name'], buildValue($spec['value']), $params);
}

/** @param array<string, mixed> $spec */
function buildComponent(array $spec): Component
{
    $props = array_map(buildProperty(...), $spec['properties'] ?? []);
    $children = array_map(buildComponent(...), $spec['components'] ?? []);
    $component = new Component($spec['name'], $props, $children);
    foreach ($spec['extra_properties'] ?? [] as $extra) {
        $component = $component->withProperty(buildProperty($extra));
    }

    return $component;
}

/** @param array<string, mixed> $spec */
function buildAlarm(array $spec): Alarm
{
    $action = match ($spec['action']['type']) {
        'audio' => new AudioAction(),
        'display' => new DisplayAction($spec['action']['description']),
        'email' => new EmailAction($spec['action']['summary'], $spec['action']['description']),
        default => throw new InvalidArgumentException("Unknown alarm action: {$spec['action']['type']}"),
    };

    $trigger = match ($spec['trigger']['type']) {
        'absolute' => new AbsoluteDateTimeTrigger(buildPointInTime($spec['trigger']['timestamp'])),
        'relative' => (static function (array $t): RelativeTrigger {
            $rel = new RelativeTrigger(buildInterval($t['interval']));
            if (($t['related'] ?? 'start') === 'end') {
                $rel = $rel->withRelationToEnd();
            } else {
                $rel = $rel->withRelationToStart();
            }

            return $rel;
        })($spec['trigger']),
        default => throw new InvalidArgumentException("Unknown alarm trigger: {$spec['trigger']['type']}"),
    };

    $alarm = new Alarm($action, $trigger);
    if (isset($spec['repeat'])) {
        $alarm->withRepeat((int) $spec['repeat']['count'], buildInterval($spec['repeat']['interval']));
        if (!empty($spec['repeat']['then_clear'])) {
            $alarm->withoutRepeat();
        }
    }

    return $alarm;
}

/** @param array<string, mixed> $spec */
function buildTimeZone(array $spec): TimeZone
{
    if (($spec['mode'] ?? 'manual') === 'iana') {
        $phpTz = new DateTimeZone($spec['tzid']);
        $begin = parsePhpDateTime($spec['begin']);
        $end = parsePhpDateTime($spec['end']);

        return TimeZone::createFromPhpDateTimeZone($phpTz, $begin, $end);
    }

    $tz = new TimeZone($spec['tzid']);
    foreach ($spec['transitions'] ?? [] as $t) {
        $type = match ($t['type']) {
            'DAYLIGHT' => TimeZoneTransitionType::DAYLIGHT(),
            'STANDARD' => TimeZoneTransitionType::STANDARD(),
            default => throw new InvalidArgumentException("Unknown transition type: {$t['type']}"),
        };
        $tz->addTransition(new TimeZoneTransition(
            $type,
            parsePhpDateTime($t['from']),
            (int) $t['offset_from'],
            (int) $t['offset_to'],
            $t['name']
        ));
    }

    return $tz;
}

/** @param array<string, mixed> $spec */
function renderTimeZone(array $spec): string
{
    $components = iterator_to_array((new TimeZoneFactory())->createComponents([buildTimeZone($spec)]), false);

    return implode('', array_map('strval', $components));
}

/** @param array<string, mixed> $spec */
function buildAttendee(array $spec): Attendee
{
    $attendee = new Attendee(new EmailAddress($spec['email']));

    if (isset($spec['cutype'])) {
        $attendee->setCalendarUserType(match ($spec['cutype']) {
            'INDIVIDUAL' => CalendarUserType::INDIVIDUAL(),
            'GROUP' => CalendarUserType::GROUP(),
            'RESOURCE' => CalendarUserType::RESOURCE(),
            'ROOM' => CalendarUserType::ROOM(),
            'UNKNOWN' => CalendarUserType::UNKNOWN(),
            default => throw new InvalidArgumentException("Unknown cutype: {$spec['cutype']}"),
        });
    }

    foreach ($spec['members'] ?? [] as $m) {
        $attendee->addMember(new Member(new EmailAddress($m)));
    }

    if (isset($spec['role'])) {
        $attendee->setRole(match ($spec['role']) {
            'CHAIR' => RoleType::CHAIR(),
            'REQ-PARTICIPANT' => RoleType::REQ_PARTICIPANT(),
            'OPT-PARTICIPANT' => RoleType::OPT_PARTICIPANT(),
            'NON-PARTICIPANT' => RoleType::NON_PARTICIPANT(),
            default => throw new InvalidArgumentException("Unknown role: {$spec['role']}"),
        });
    }

    if (isset($spec['partstat'])) {
        $attendee->setParticipationStatus(match ($spec['partstat']) {
            'NEEDS-ACTION' => ParticipationStatus::NEEDS_ACTION(),
            'ACCEPTED' => ParticipationStatus::ACCEPTED(),
            'DECLINED' => ParticipationStatus::DECLINED(),
            'TENTATIVE' => ParticipationStatus::TENTATIVE(),
            'DELEGATED' => ParticipationStatus::DELEGATED(),
            'COMPLETED' => ParticipationStatus::COMPLETED(),
            'IN-PROCESS' => ParticipationStatus::IN_PROCESS(),
            default => throw new InvalidArgumentException("Unknown partstat: {$spec['partstat']}"),
        });
    }

    if (array_key_exists('rsvp', $spec) && $spec['rsvp'] !== null) {
        $attendee->setResponseNeededFromAttendee((bool) $spec['rsvp']);
    }

    foreach ($spec['delegated_to'] ?? [] as $d) {
        $attendee->addDelegatedTo(new EmailAddress($d));
    }

    foreach ($spec['delegated_from'] ?? [] as $d) {
        $attendee->addDelegatedFrom(new EmailAddress($d));
    }

    foreach ($spec['sent_by'] ?? [] as $s) {
        $attendee->addSentBy(new EmailAddress($s));
    }

    if (isset($spec['display_name'])) {
        $attendee->setDisplayName($spec['display_name']);
    }

    if (isset($spec['dir'])) {
        $attendee->setDirectoryEntryReference(new Uri($spec['dir']));
    }

    if (isset($spec['language'])) {
        $attendee->setLanguage($spec['language']);
    }

    return $attendee;
}

/** @param array<string, mixed> $spec */
function buildEvent(array $spec): Event
{
    $event = new Event(new UniqueIdentifier($spec['uid']));
    $event->touch(new Timestamp(parsePhpDateTime($spec['touched_at'])));

    if (isset($spec['last_modified'])) {
        $event->setLastModified(new Timestamp(parsePhpDateTime($spec['last_modified'])));
    }

    if (isset($spec['summary'])) {
        $event->setSummary($spec['summary']);
        if (!empty($spec['unset_summary'])) {
            $event->unsetSummary();
        }
    }

    if (isset($spec['description'])) {
        $event->setDescription($spec['description']);
        if (!empty($spec['unset_description'])) {
            $event->unsetDescription();
        }
    }

    if (isset($spec['html_description'])) {
        $event->setHtmlDescription($spec['html_description']);
        if (!empty($spec['unset_html_description'])) {
            $event->unsetHtmlDescription();
        }
    }

    if (isset($spec['url'])) {
        $event->setUrl(new Uri($spec['url']));
        if (!empty($spec['unset_url'])) {
            $event->unsetUrl();
        }
    }

    if (isset($spec['occurrence'])) {
        $occ = $spec['occurrence'];
        $event->setOccurrence(match ($occ['type']) {
            'single_day' => new SingleDay(new Date(parseDateOnly($occ['date']))),
            'multi_day' => new MultiDay(new Date(parseDateOnly($occ['first_day'])), new Date(parseDateOnly($occ['last_day']))),
            'time_span' => new TimeSpan(
                buildPointInTime($occ['begin']),
                buildPointInTime($occ['end'])
            ),
            default => throw new InvalidArgumentException("Unknown occurrence: {$occ['type']}"),
        });
    }

    if (isset($spec['location'])) {
        $locSpec = $spec['location'];
        $loc = new Location($locSpec['location'], $locSpec['title'] ?? null);
        if (isset($locSpec['geo'])) {
            $loc = $loc->withGeographicPosition(new GeographicPosition(
                (float) $locSpec['geo']['latitude'],
                (float) $locSpec['geo']['longitude']
            ));
        }
        $event->setLocation($loc);
    }

    if (isset($spec['organizer'])) {
        $org = $spec['organizer'];
        $event->setOrganizer(new Organizer(
            new EmailAddress($org['email']),
            $org['display_name'] ?? null,
            isset($org['dir']) ? new Uri($org['dir']) : null,
            isset($org['sent_by']) ? new EmailAddress($org['sent_by']) : null,
        ));
    }

    foreach ($spec['attendees'] ?? [] as $att) {
        $event->addAttendee(buildAttendee($att));
    }

    foreach ($spec['categories'] ?? [] as $cat) {
        $event->addCategory(new Category($cat));
    }

    if (isset($spec['status'])) {
        $event->setStatus(match ($spec['status']) {
            'CANCELLED' => EventStatus::CANCELLED(),
            'CONFIRMED' => EventStatus::CONFIRMED(),
            'TENTATIVE' => EventStatus::TENTATIVE(),
            default => throw new InvalidArgumentException("Unknown event status: {$spec['status']}"),
        });
        if (!empty($spec['unset_status'])) {
            $event->unsetStatus();
        }
    }

    if (isset($spec['ms_busy_status'])) {
        $event->setMsBusyStatus(match ($spec['ms_busy_status']) {
            'FREE' => MsBusyStatus::FREE(),
            'BUSY' => MsBusyStatus::BUSY(),
            'TENTATIVE' => MsBusyStatus::TENTATIVE(),
            'OOF' => MsBusyStatus::OOF(),
            default => throw new InvalidArgumentException("Unknown ms_busy_status: {$spec['ms_busy_status']}"),
        });
        if (!empty($spec['unset_ms_busy_status'])) {
            $event->unsetMsBusyStatus();
        }
    }

    foreach ($spec['attachments'] ?? [] as $att) {
        if ($att['type'] === 'uri') {
            $event->addAttachment(new Attachment(new Uri($att['uri']), $att['mime_type'] ?? null));
        } elseif ($att['type'] === 'binary') {
            $event->addAttachment(new Attachment(
                new BinaryContent(base64_decode($att['bytes_base64'], true)),
                $att['mime_type'] ?? null
            ));
        } else {
            throw new InvalidArgumentException("Unknown attachment type: {$att['type']}");
        }
    }

    foreach ($spec['alarms'] ?? [] as $alarm) {
        $event->addAlarm(buildAlarm($alarm));
    }

    return $event;
}

/** @param array<string, mixed> $spec */
function buildCalendar(array $spec): Calendar
{
    $eventsSpec = $spec['events'] ?? [];
    if (!empty($spec['use_generator'])) {
        $gen = (static function () use ($eventsSpec): Generator {
            foreach ($eventsSpec as $ev) {
                yield buildEvent($ev);
            }
        })();
        $calendar = new Calendar(new EventsGenerator($gen));
    } else {
        $events = array_map(buildEvent(...), $eventsSpec);
        $calendar = new Calendar(new EventsArray($events));
    }

    if (isset($spec['prodid'])) {
        $calendar->setProductIdentifier($spec['prodid']);
    }

    if (isset($spec['cal_name'])) {
        $calendar->setCalName($spec['cal_name']);
    }

    if (isset($spec['cal_description'])) {
        $calendar->setCalDescription($spec['cal_description']);
    }

    if (isset($spec['published_ttl'])) {
        $calendar->setPublishedTTL(buildInterval($spec['published_ttl']));
    }

    foreach ($spec['timezones'] ?? [] as $tz) {
        $calendar->addTimeZone(buildTimeZone($tz));
    }

    return $calendar;
}
