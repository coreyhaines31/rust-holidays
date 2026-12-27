//! The `holidays` command-line tool: a thin layer over the `holidays` library.

use std::io::Write;
use std::process::ExitCode;

use holidays::{Country, Date, Holiday, Weekday, FIRST_YEAR, LAST_YEAR};

const VERSION: &str = env!("CARGO_PKG_VERSION");

const USAGE: &str = "\
holidays: public holidays and business days by country

Usage:
  holidays list COUNTRY YEAR
  holidays check COUNTRY DATE
  holidays is-business-day COUNTRY DATE
  holidays add-business-days COUNTRY DATE N
  holidays business-days-between COUNTRY START END
  holidays countries

COUNTRY is an ISO 3166-1 alpha-2 code: US, GB, CA, DE, AU, FR or JP.
DATE is YYYY-MM-DD. YEAR is 2000 to 2099. N may be negative.
business-days-between counts from START up to but not including END.

Options:
  --json      print JSON instead of text
  -h, --help  show this help
  --version   print the version

Exit status: 0 on success, 2 on bad input, 1 when output cannot be written.";

/// What a run prints and the exit status it ends with.
struct Outcome {
    code: u8,
    stdout: String,
    stderr: String,
}

/// Bad input: an unknown command, a missing argument or a value that does not parse.
struct CliError {
    kind: &'static str,
    message: String,
}

fn bad(kind: &'static str, message: impl Into<String>) -> CliError {
    CliError {
        kind,
        message: message.into(),
    }
}

/// A JSON value, written compactly with keys in the order given.
enum Json {
    Str(String),
    Int(i64),
    Bool(bool),
    Arr(Vec<Json>),
    Obj(Vec<(&'static str, Json)>),
}

impl Json {
    fn str(s: impl Into<String>) -> Json {
        Json::Str(s.into())
    }

    fn encode(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out
    }

    fn write(&self, out: &mut String) {
        match self {
            Json::Str(s) => write_json_str(out, s),
            Json::Int(n) => out.push_str(&n.to_string()),
            Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Json::Arr(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    item.write(out);
                }
                out.push(']');
            }
            Json::Obj(fields) => {
                out.push('{');
                for (i, (key, value)) in fields.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write_json_str(out, key);
                    out.push(':');
                    value.write(out);
                }
                out.push('}');
            }
        }
    }
}

fn write_json_str(out: &mut String, s: &str) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

fn parse_country(code: &str) -> Result<Country, CliError> {
    holidays::country(code).map_err(|_| {
        bad(
            "unsupported_country",
            format!("unsupported country `{code}`: use one of US, GB, CA, DE, AU, FR, JP"),
        )
    })
}

fn parse_day(text: &str) -> Result<Date, CliError> {
    let d = holidays::parse_date(text).map_err(|e| {
        bad(
            "invalid_date",
            format!("invalid date `{text}`: {}", e.reason),
        )
    })?;
    supported(d.year())?;
    Ok(d)
}

fn supported(year: i64) -> Result<(), CliError> {
    holidays::check_year(year).map_err(|_| {
        bad(
            "unsupported_year",
            format!("year {year} is outside the supported range {FIRST_YEAR} to {LAST_YEAR}"),
        )
    })
}

fn parse_int(text: &str, what: &str) -> Result<i64, CliError> {
    text.parse().map_err(|_| {
        bad(
            "invalid_number",
            format!("invalid {what} `{text}`: expected a whole number"),
        )
    })
}

/// Turns a library year failure into bad input; only walks that leave the
/// supported years reach it.
fn out_of_range<E>(_: E) -> CliError {
    bad(
        "unsupported_year",
        format!("the result leaves the supported years {FIRST_YEAR} to {LAST_YEAR}"),
    )
}

fn json_holidays(list: &[Holiday]) -> Json {
    Json::Arr(
        list.iter()
            .map(|h| {
                Json::Obj(vec![
                    ("date", Json::str(h.date.to_iso())),
                    ("weekday", Json::str(h.date.weekday().name())),
                    ("name", Json::str(&h.name)),
                    ("local_name", Json::str(&h.local_name)),
                    ("observed", Json::Bool(h.observed)),
                ])
            })
            .collect(),
    )
}

fn names(list: &[Holiday]) -> String {
    list.iter()
        .map(|h| h.name.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

fn expect_args(args: &[String], n: usize, usage: &str) -> Result<(), CliError> {
    if args.len() == n {
        Ok(())
    } else {
        Err(bad("usage", format!("expected: holidays {usage}")))
    }
}

fn cmd_list(args: &[String], json: bool) -> Result<String, CliError> {
    expect_args(args, 2, "list COUNTRY YEAR")?;
    let c = parse_country(&args[0])?;
    let year = parse_int(&args[1], "year")?;
    supported(year)?;
    let list = holidays::in_year(c, year).map_err(out_of_range)?;
    if json {
        return Ok(Json::Obj(vec![
            ("country", Json::str(c.code())),
            ("year", Json::Int(year)),
            ("holidays", json_holidays(&list)),
        ])
        .encode());
    }
    let mut out = String::new();
    for h in &list {
        out.push_str(&format!(
            "{}  {:<9}  {}",
            h.date,
            h.date.weekday().name(),
            h.name
        ));
        if h.local_name != h.name {
            out.push_str(&format!(" ({})", h.local_name));
        }
        out.push('\n');
    }
    Ok(out)
}

fn cmd_check(args: &[String], json: bool) -> Result<String, CliError> {
    expect_args(args, 2, "check COUNTRY DATE")?;
    let c = parse_country(&args[0])?;
    let d = parse_day(&args[1])?;
    let found = holidays::on_date(c, d).map_err(out_of_range)?;
    if json {
        return Ok(Json::Obj(vec![
            ("country", Json::str(c.code())),
            ("date", Json::str(d.to_iso())),
            ("weekday", Json::str(d.weekday().name())),
            ("holiday", Json::Bool(!found.is_empty())),
            ("holidays", json_holidays(&found)),
        ])
        .encode());
    }
    Ok(if found.is_empty() {
        format!("{d} is not a public holiday in {c}\n")
    } else {
        format!("{d} is a public holiday in {c}: {}\n", names(&found))
    })
}

fn cmd_is_business_day(args: &[String], json: bool) -> Result<String, CliError> {
    expect_args(args, 2, "is-business-day COUNTRY DATE")?;
    let c = parse_country(&args[0])?;
    let d = parse_day(&args[1])?;
    let found = holidays::on_date(c, d).map_err(out_of_range)?;
    let weekend = holidays::is_weekend(c, d);
    let business = !weekend && found.is_empty();
    if json {
        return Ok(Json::Obj(vec![
            ("country", Json::str(c.code())),
            ("date", Json::str(d.to_iso())),
            ("weekday", Json::str(d.weekday().name())),
            ("business_day", Json::Bool(business)),
            ("weekend", Json::Bool(weekend)),
            ("holidays", json_holidays(&found)),
        ])
        .encode());
    }
    Ok(if business {
        format!("{d} is a business day in {c}\n")
    } else if !found.is_empty() {
        format!("{d} is not a business day in {c}: {}\n", names(&found))
    } else {
        format!(
            "{d} is not a business day in {c}: {} is a weekend day\n",
            d.weekday()
        )
    })
}

fn cmd_add(args: &[String], json: bool) -> Result<String, CliError> {
    expect_args(args, 3, "add-business-days COUNTRY DATE N")?;
    let c = parse_country(&args[0])?;
    let d = parse_day(&args[1])?;
    let n = parse_int(&args[2], "number of days")?;
    let result = holidays::add_business_days(c, d, n).map_err(out_of_range)?;
    if json {
        return Ok(Json::Obj(vec![
            ("country", Json::str(c.code())),
            ("start", Json::str(d.to_iso())),
            ("days", Json::Int(n)),
            ("date", Json::str(result.to_iso())),
        ])
        .encode());
    }
    Ok(format!("{result}\n"))
}

fn cmd_between(args: &[String], json: bool) -> Result<String, CliError> {
    expect_args(args, 3, "business-days-between COUNTRY START END")?;
    let c = parse_country(&args[0])?;
    let start = parse_day(&args[1])?;
    let end = parse_day(&args[2])?;
    let n = holidays::business_days_between(c, start, end).map_err(out_of_range)?;
    if json {
        return Ok(Json::Obj(vec![
            ("country", Json::str(c.code())),
            ("start", Json::str(start.to_iso())),
            ("end", Json::str(end.to_iso())),
            ("business_days", Json::Int(n)),
        ])
        .encode());
    }
    Ok(format!("{n}\n"))
}

fn weekend_names(c: Country) -> Vec<&'static str> {
    Weekday::ALL
        .into_iter()
        .filter(|&w| c.is_weekend(w))
        .map(Weekday::name)
        .collect()
}

fn cmd_countries(args: &[String], json: bool) -> Result<String, CliError> {
    expect_args(args, 0, "countries")?;
    if json {
        let list = holidays::countries()
            .into_iter()
            .map(|c| {
                Json::Obj(vec![
                    ("code", Json::str(c.code())),
                    ("name", Json::str(c.name())),
                    ("scope", Json::str(c.scope())),
                    (
                        "weekend",
                        Json::Arr(weekend_names(c).into_iter().map(Json::str).collect()),
                    ),
                ])
            })
            .collect();
        return Ok(Json::Obj(vec![("countries", Json::Arr(list))]).encode());
    }
    let mut out = String::new();
    for c in holidays::countries() {
        out.push_str(&format!(
            "{}  {:<15}  {}; weekend {}\n",
            c.code(),
            c.name(),
            c.scope(),
            weekend_names(c).join(" and ")
        ));
    }
    Ok(out)
}

/// Whether `arg` looks like an option rather than a value such as `-3`.
fn is_option(arg: &str) -> bool {
    let b = arg.as_bytes();
    b.len() >= 2 && b[0] == b'-' && !b[1].is_ascii_digit()
}

fn dispatch(command: &str, rest: &[String], json: bool) -> Result<String, CliError> {
    match command {
        "list" => cmd_list(rest, json),
        "check" => cmd_check(rest, json),
        "is-business-day" => cmd_is_business_day(rest, json),
        "add-business-days" => cmd_add(rest, json),
        "business-days-between" => cmd_between(rest, json),
        "countries" => cmd_countries(rest, json),
        _ => Err(bad(
            "unknown_command",
            format!("unknown command `{command}`; run `holidays --help`"),
        )),
    }
}

/// Runs the tool on `args` (without the program name) and returns what to print.
fn run(args: &[String]) -> Outcome {
    let mut json = false;
    let mut help = false;
    let mut version = false;
    let mut positional: Vec<String> = Vec::new();
    let mut unknown: Option<&str> = None;
    for a in args {
        match a.as_str() {
            "--json" => json = true,
            "-h" | "--help" | "help" => help = true,
            "--version" => version = true,
            a if is_option(a) => {
                unknown.get_or_insert(a);
            }
            _ => positional.push(a.clone()),
        }
    }
    let ok = |stdout: String| Outcome {
        code: 0,
        stdout,
        stderr: String::new(),
    };
    if help {
        return ok(USAGE.to_string());
    }
    if version {
        return ok(format!("holidays {VERSION}\n"));
    }
    let result = match (unknown, positional.split_first()) {
        (Some(option), _) => Err(bad(
            "unknown_option",
            format!("unknown option `{option}`; run `holidays --help`"),
        )),
        (None, None) => Err(bad("usage", "missing command; run `holidays --help`")),
        (None, Some((command, rest))) => dispatch(command, rest, json),
    };
    match result {
        Ok(text) if json => ok(format!("{text}\n")),
        Ok(text) => ok(text),
        Err(e) if json => Outcome {
            code: 2,
            stdout: Json::Obj(vec![
                ("error", Json::str(e.kind)),
                ("message", Json::str(e.message)),
            ])
            .encode()
                + "\n",
            stderr: String::new(),
        },
        Err(e) => Outcome {
            code: 2,
            stdout: String::new(),
            stderr: format!("holidays: {}\n", e.message),
        },
    }
}

fn main() -> ExitCode {
    // Arguments that are not valid UTF-8 are read with U+FFFD replacement
    // characters, so they are reported instead of aborting the program.
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let outcome = run(&args);
    let mut stdout = std::io::stdout().lock();
    if !outcome.stdout.is_empty()
        && (stdout.write_all(outcome.stdout.as_bytes()).is_err() || stdout.flush().is_err())
    {
        return ExitCode::from(1);
    }
    if !outcome.stderr.is_empty() {
        eprintln!("{}", outcome.stderr.trim_ascii());
    }
    ExitCode::from(outcome.code)
}
