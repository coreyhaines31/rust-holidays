//! Runs the `holidays` binary and checks its output, streams and exit codes.

use std::process::Command;

struct Run {
    code: i32,
    stdout: String,
    stderr: String,
}

fn run(args: &[&str]) -> Run {
    let out = Command::new(env!("CARGO_BIN_EXE_holidays"))
        .args(args)
        .output()
        .expect("run holidays");
    Run {
        code: out.status.code().expect("exit code"),
        stdout: String::from_utf8(out.stdout).expect("UTF-8 stdout"),
        stderr: String::from_utf8(out.stderr).expect("UTF-8 stderr"),
    }
}

fn stdout(args: &[&str]) -> String {
    let r = run(args);
    assert_eq!(r.code, 0, "{args:?} failed: {}", r.stderr);
    r.stdout
}

#[test]
fn check_prints_the_holiday_name() {
    let o = run(&["check", "GB", "2026-12-25"]);
    assert_eq!(o.code, 0);
    assert_eq!(
        o.stdout,
        "2026-12-25 is a public holiday in GB: Christmas Day\n"
    );
    assert_eq!(o.stderr, "");
    assert_eq!(
        stdout(&["check", "gb", "2026-12-24"]),
        "2026-12-24 is not a public holiday in GB\n"
    );
    assert_eq!(
        stdout(&["check", "DE", "2008-05-01"]),
        "2008-05-01 is a public holiday in DE: Labour Day, Ascension Day\n"
    );
}

#[test]
fn is_business_day_explains_why_a_day_is_off() {
    assert_eq!(
        stdout(&["is-business-day", "US", "2026-11-26"]),
        "2026-11-26 is not a business day in US: Thanksgiving Day\n"
    );
    assert_eq!(
        stdout(&["is-business-day", "US", "2026-11-28"]),
        "2026-11-28 is not a business day in US: Saturday is a weekend day\n"
    );
    assert_eq!(
        stdout(&["is-business-day", "US", "2026-11-27"]),
        "2026-11-27 is a business day in US\n"
    );
}

#[test]
fn add_business_days_accepts_negative_offsets() {
    assert_eq!(
        stdout(&["add-business-days", "US", "2026-12-24", "3"]),
        "2026-12-30\n"
    );
    assert_eq!(
        stdout(&["add-business-days", "US", "2026-12-30", "-3"]),
        "2026-12-24\n"
    );
    assert_eq!(
        stdout(&["business-days-between", "US", "2026-12-21", "2027-01-04"]),
        "8\n"
    );
    assert_eq!(
        stdout(&["business-days-between", "US", "2027-01-04", "2026-12-21"]),
        "-8\n"
    );
}

#[test]
fn list_prints_one_line_per_holiday() {
    let us = stdout(&["list", "US", "2026"]);
    let lines: Vec<&str> = us.lines().collect();
    assert_eq!(lines.len(), 12);
    assert_eq!(lines[10], "2026-11-26  Thursday   Thanksgiving Day");
    assert_eq!(
        lines[5],
        "2026-07-03  Friday     Independence Day (observed)"
    );
    let jp = stdout(&["list", "JP", "2026"]);
    assert_eq!(
        jp.lines().next(),
        Some("2026-01-01  Thursday   New Year's Day (元日)")
    );
    let ca = stdout(&["list", "CA", "2026"]);
    assert_eq!(
        ca.lines().last(),
        Some(
            "2026-12-28  Monday     Boxing Day (observed) (Lendemain de Noël (jour férié reporté))"
        )
    );
}

#[test]
fn json_output() {
    let o = run(&["--json", "check", "GB", "2026-12-25"]);
    assert_eq!(o.code, 0);
    assert_eq!(
        o.stdout,
        r#"{"country":"GB","date":"2026-12-25","weekday":"Friday","holiday":true,"holidays":[{"date":"2026-12-25","weekday":"Friday","name":"Christmas Day","local_name":"Christmas Day","observed":false}]}"#.to_owned() + "\n"
    );
    assert_eq!(
        stdout(&["add-business-days", "US", "2026-12-24", "3", "--json"]),
        "{\"country\":\"US\",\"start\":\"2026-12-24\",\"days\":3,\"date\":\"2026-12-30\"}\n"
    );
    let list = stdout(&["list", "US", "2027", "--json"]);
    assert!(list.starts_with(r#"{"country":"US","year":2027,"holidays":[{"#));
    assert!(list.contains(r#"{"date":"2027-07-05","weekday":"Monday","name":"Independence Day (observed)","local_name":"Independence Day (observed)","observed":true}"#));
    assert_eq!(
        stdout(&["--json", "is-business-day", "US", "2026-11-28"]),
        "{\"country\":\"US\",\"date\":\"2026-11-28\",\"weekday\":\"Saturday\",\"business_day\":false,\"weekend\":true,\"holidays\":[]}\n"
    );
    assert_eq!(
        stdout(&["--json", "business-days-between", "US", "2026-12-21", "2027-01-04"]),
        "{\"country\":\"US\",\"start\":\"2026-12-21\",\"end\":\"2027-01-04\",\"business_days\":8}\n"
    );
    let countries = stdout(&["--json", "countries"]);
    assert!(countries.starts_with(r#"{"countries":[{"code":"US","name":"United States","scope":"Federal holidays (5 U.S.C. 6103)","weekend":["Saturday","Sunday"]},"#));
}

#[test]
fn json_strings_are_escaped() {
    let o = run(&["--json", "check", "a\"b\\c\t\u{1}é", "2026-01-01"]);
    assert_eq!(o.code, 2);
    assert_eq!(
        o.stdout,
        "{\"error\":\"unsupported_country\",\"message\":\"unsupported country `a\\\"b\\\\c\\t\\u0001é`: use one of US, GB, CA, DE, AU, FR, JP\"}\n"
    );
}

#[test]
fn bad_input_exits_2() {
    let unsupported = run(&["check", "XX", "2026-01-01"]);
    assert_eq!(unsupported.code, 2);
    assert_eq!(unsupported.stdout, "");
    assert_eq!(
        unsupported.stderr,
        "holidays: unsupported country `XX`: use one of US, GB, CA, DE, AU, FR, JP\n"
    );
    let cases: &[(&[&str], &str)] = &[
        (
            &["check", "US", "2026-02-30"],
            "invalid date `2026-02-30`: day does not exist in that month",
        ),
        (
            &["check", "US", "26-01-01"],
            "invalid date `26-01-01`: expected YYYY-MM-DD",
        ),
        (
            &["check", "US", "2026-13-01"],
            "invalid date `2026-13-01`: month must be between 01 and 12",
        ),
        (
            &["check", "US", "2100-01-01"],
            "year 2100 is outside the supported range 2000 to 2099",
        ),
        (
            &["list", "US", "1999"],
            "year 1999 is outside the supported range 2000 to 2099",
        ),
        (&["list", "US"], "expected: holidays list COUNTRY YEAR"),
        (
            &["list", "US", "x"],
            "invalid year `x`: expected a whole number",
        ),
        (
            &["add-business-days", "US", "2026-01-01", "x"],
            "invalid number of days `x`: expected a whole number",
        ),
        (
            &["add-business-days", "US", "2099-12-30", "10"],
            "the result leaves the supported years 2000 to 2099",
        ),
        (
            &["business-days-between", "US", "1999-12-01", "2026-01-01"],
            "year 1999 is outside the supported range 2000 to 2099",
        ),
        (&["countries", "extra"], "expected: holidays countries"),
        (&["frob"], "unknown command `frob`; run `holidays --help`"),
        (&[], "missing command; run `holidays --help`"),
        (
            &["--nope", "countries"],
            "unknown option `--nope`; run `holidays --help`",
        ),
        (&["-"], "unknown command `-`; run `holidays --help`"),
    ];
    for (args, message) in cases {
        let o = run(args);
        assert_eq!(o.code, 2, "{args:?}");
        assert_eq!(o.stdout, "", "{args:?}");
        assert_eq!(o.stderr, format!("holidays: {message}\n"), "{args:?}");
    }
    let j = run(&["--json", "check", "US", "2026-02-30"]);
    assert_eq!(j.code, 2);
    assert_eq!(j.stderr, "");
    assert_eq!(
        j.stdout,
        "{\"error\":\"invalid_date\",\"message\":\"invalid date `2026-02-30`: day does not exist in that month\"}\n"
    );
}

#[test]
fn help_and_version() {
    let h = run(&["--help"]);
    assert_eq!(h.code, 0);
    assert!(h
        .stdout
        .starts_with("holidays: public holidays and business days by country\n"));
    assert!(h
        .stdout
        .contains("holidays add-business-days COUNTRY DATE N"));
    assert!(h.stdout.ends_with("1 when output cannot be written."));
    assert_eq!(run(&["list", "-h"]).code, 0);
    assert_eq!(run(&["frob", "--nope", "help"]).stdout, h.stdout);
    assert_eq!(stdout(&["--version"]), "holidays 0.1.0\n");
    assert_eq!(stdout(&["countries"]).lines().count(), 7);
    assert_eq!(
        stdout(&["countries"]).lines().next(),
        Some("US  United States    Federal holidays (5 U.S.C. 6103); weekend Saturday and Sunday")
    );
}

#[cfg(unix)]
#[test]
fn unwritable_output_exits_1() {
    use std::fs::OpenOptions;
    let Ok(full) = OpenOptions::new().write(true).open("/dev/full") else {
        return;
    };
    let status = Command::new(env!("CARGO_BIN_EXE_holidays"))
        .args(["list", "US", "2026"])
        .stdout(full)
        .status()
        .expect("run holidays");
    assert_eq!(status.code(), Some(1));
}
