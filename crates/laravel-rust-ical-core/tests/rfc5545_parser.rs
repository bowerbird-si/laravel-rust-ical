//! Rejection tests for the independent RFC 5545 conformance parser.

mod common;

#[test]
fn rejects_bare_line_breaks_long_lines_and_invalid_utf8() {
    for input in [
        &b"SUMMARY:one\nSUMMARY:two\r\n"[..],
        &b"SUMMARY:one\rSUMMARY:two\r\n"[..],
        &b"SUMMARY:unterminated"[..],
        &b" SUMMARY:orphaned continuation\r\n"[..],
        &b"SUMMARY:\xff\r\n"[..],
        &b"SUMMARY:\xf0\x9f\r\n \x98\x80\r\n"[..],
    ] {
        assert!(common::unfold(input).is_err(), "{input:?}");
    }
    let input = format!("SUMMARY:{}\r\n", "a".repeat(68));
    assert!(common::unfold(input.as_bytes()).is_err());
    let input = format!("SUMMARY:x\r\n\t{}\r\n", "a".repeat(75));
    assert!(common::unfold(input.as_bytes()).is_err());
}

#[test]
fn accepts_quoted_parameters_and_tab_unfolding() -> Result<(), String> {
    let input = b"X-TEST;X-PARAM=\"a,b;c:d\",other;X-EMPTY=:first\r\n\tsecond\r\n";
    let lines = common::unfold(input)?;
    assert_eq!(lines.len(), 1);
    let line = common::parse_line(&lines[0])?;
    assert_eq!(line.name, "X-TEST");
    assert_eq!(line.parameters[0].values, ["a,b;c:d", "other"]);
    assert_eq!(line.parameters[1].values, [""]);
    assert_eq!(line.value, "firstsecond");
    Ok(())
}

#[test]
fn rejects_malformed_parameters_and_values() {
    for line in [
        ":value",
        "X_BAD:value",
        "X-TEST;=abc:value",
        "X-TEST;X_BAD=abc:value",
        "X-TEST;no-equals:value",
        "X-TEST;CN=ab\"c:value",
        "X-TEST;CN=\"ab\"c:value",
        "X-TEST;CN=\"unclosed:value",
        "X-TEST;CN=x\u{7f}:value",
        "X-TEST:value\0",
        "ORGANIZER;DIR=https://example.test/entry:mailto:owner@example.test",
        "ORGANIZER;SENT-BY=mailto:delegate@example.test:mailto:owner@example.test",
        "ATTENDEE;RSVP=maybe:mailto:guest@example.test",
    ] {
        assert!(common::parse_line(line).is_err(), "{line:?}");
    }
}

#[test]
fn rejects_missing_required_properties_and_unbalanced_components() {
    for input in [
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nEND:VCALENDAR\r\n",
        "BEGIN:VCALENDAR\r\nPRODID:example\r\nVERSION:1.0\r\nEND:VCALENDAR\r\n",
        "BEGIN:VEVENT\r\nUID:one\r\nEND:VEVENT\r\n",
        "BEGIN:VEVENT\r\nDTSTAMP:20260909T120000Z\r\nEND:VEVENT\r\n",
        "BEGIN:VTIMEZONE\r\nTZID:Example\r\nEND:VTIMEZONE\r\n",
        "BEGIN:DAYLIGHT\r\nDTSTART:20260329T030000\r\nTZOFFSETTO:+0200\r\nEND:DAYLIGHT\r\n",
        "BEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:PT1M\r\nEND:VALARM\r\n",
        "BEGIN:VALARM\r\nACTION:EMAIL\r\nDESCRIPTION:Reminder\r\nTRIGGER:PT1M\r\nEND:VALARM\r\n",
        "BEGIN:VALARM\r\nACTION:AUDIO\r\nTRIGGER:PT1M\r\nREPEAT:2\r\nEND:VALARM\r\n",
        "BEGIN:VALARM\r\nACTION:AUDIO\r\nTRIGGER:PT1M\r\nDURATION:PT1M\r\nEND:VALARM\r\n",
        "BEGIN:X-EXAMPLE\r\nEND:WRONG\r\n",
        "BEGIN:X-EXAMPLE\r\n",
        "END:X-EXAMPLE\r\n",
        "BEGIN:X-EXAMPLE\r\nEND:X-EXAMPLE\r\nOUTSIDE:one\r\n",
        "BEGIN:X-EXAMPLE\r\nEND:X-EXAMPLE\r\nBEGIN:X-SECOND\r\nEND:X-SECOND\r\n",
    ] {
        assert!(common::validate(input.as_bytes()).is_err(), "{input:?}");
    }
    for input in [
        "BEGIN:VCALENDAR\r\nPRODID:-//example//EN\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:1\r\nDTSTAMP:20260101T000000Z\r\nRRULE:FREQ=DAILY;COUNT=2\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n",
        "BEGIN:VCALENDAR\r\nPRODID:-//example//EN\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:1\r\nDTSTAMP:20260101T000000Z\r\nBEGIN:VALARM\r\nACTION:DISPLAY\r\nDESCRIPTION:Ping\r\nTRIGGER:-PT5M\r\nATTENDEE:mailto:a@example.test\r\nEND:VALARM\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n",
        "BEGIN:VCALENDAR\r\nPRODID:-//example//EN\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:1\r\nDTSTAMP:20260101T000000Z\r\nBEGIN:VALARM\r\nACTION:EMAIL\r\nSUMMARY:Ping\r\nDESCRIPTION:Ping\r\nTRIGGER:-PT5M\r\nATTENDEE;CN=Alice:mailto:a@example.test\r\nEND:VALARM\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n",
    ] {
        assert!(common::validate(input.as_bytes()).is_err(), "{input:?}");
    }
}

#[test]
fn checks_rfc_value_types() -> Result<(), String> {
    for line in [
        "DTSTART;VALUE=DATE:20280229",
        "DTSTART;TZID=Europe/Berlin:20260301T142030",
        "DTSTAMP:20260301T142030Z",
        "DTSTART:20261231T235960Z",
        "TZOFFSETTO:+053012",
        "TRIGGER:-PT15M",
        "DURATION:PT1H0M2S",
        "GEO:-33.868820;151.209295",
        "X-FLAG;VALUE=BOOLEAN:FALSE",
        "X-NUMBER;VALUE=INTEGER:-2147483648",
        "ATTACH;VALUE=BINARY;ENCODING=BASE64:AQIDBA==",
    ] {
        common::parse_line(line)?;
    }
    for line in [
        "DTSTART;VALUE=DATE:20260229",
        "DTSTART;VALUE=DATE:20260228T140000",
        "DTSTART;TZID=Europe/Berlin:20260301T142030Z",
        "DTSTART;TZID=Europe/Berlin:20260301t142030z",
        "DTSTART;TZID=Example;VALUE=DATE:20260301",
        "DTSTART:20260301T240000",
        "DTSTAMP:20260301T143000",
        "TZOFFSETTO:0300",
        "TZOFFSETTO:+2460",
        "TZOFFSETTO:-0000",
        "TRIGGER:-P",
        "DURATION:PT",
        "DURATION:PT2M1H",
        "DURATION:PT1H2S",
        "GEO:90.01;10",
        "GEO:1e2;20",
        "X-FLAG;VALUE=BOOLEAN:YES",
        "X-NUMBER;VALUE=INTEGER:2147483648",
        "ATTACH;VALUE=BINARY:AQIDBA==",
        "ATTACH;VALUE=BINARY;ENCODING=BASE64:AQ!D",
    ] {
        assert!(common::parse_line(line).is_err(), "{line}");
    }
    Ok(())
}
