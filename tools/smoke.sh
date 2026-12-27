#!/bin/sh
# CLI smoke test: runs the built `holidays` binary on the README examples and
# checks output and exit codes. Usage: tools/smoke.sh [path/to/holidays]
set -eu

bin=${1:-target/release/holidays}
failures=0

fail() {
    echo "FAIL: $*" >&2
    failures=$((failures + 1))
}

# expect_out WANT ARGS...: stdout must equal WANT and the exit code must be 0.
expect_out() {
    want=$1
    shift
    if ! got=$("$bin" "$@"); then
        fail "holidays $* exited non-zero"
    elif [ "$got" != "$want" ]; then
        fail "holidays $*: got '$got', want '$want'"
    fi
}

# expect_exit CODE ARGS...: the exit code must equal CODE.
expect_exit() {
    want=$1
    shift
    set +e
    "$bin" "$@" >/dev/null 2>&1
    got=$?
    set -e
    [ "$got" -eq "$want" ] || fail "holidays $*: exit $got, want $want"
}

"$bin" --help >/dev/null || fail "holidays --help exited non-zero"
"$bin" list US 2026 | grep -q '2026-11-26  Thursday   Thanksgiving Day' || fail "list US 2026"
[ "$("$bin" list US 2026 | wc -l | tr -d ' ')" = 12 ] || fail "list US 2026 should print 12 lines"
expect_out "2026-12-25 is a public holiday in GB: Christmas Day" check GB 2026-12-25
expect_out "2026-11-26 is not a business day in US: Thanksgiving Day" is-business-day US 2026-11-26
expect_out "2026-12-30" add-business-days US 2026-12-24 3
expect_out "2026-12-24" add-business-days US 2026-12-30 -3
expect_out "8" business-days-between US 2026-12-21 2027-01-04
expect_out '{"country":"GB","date":"2026-12-25","weekday":"Friday","holiday":true,"holidays":[{"date":"2026-12-25","weekday":"Friday","name":"Christmas Day","local_name":"Christmas Day","observed":false}]}' --json check GB 2026-12-25
expect_out "holidays 0.1.0" --version
[ "$("$bin" countries | wc -l | tr -d ' ')" = 7 ] || fail "countries should print 7 lines"

expect_exit 0 check US 2026-11-27
expect_exit 2 check XX 2026-01-01
expect_exit 2 check US 2026-02-30
expect_exit 2 list US 1999
expect_exit 2 add-business-days US 2026-01-01 x
expect_exit 2 add-business-days US 2099-12-30 10
expect_exit 2 frob
expect_exit 2
expect_exit 2 --nope countries

err=$("$bin" check XX 2026-01-01 2>&1 >/dev/null || true)
[ "$err" = 'holidays: unsupported country `XX`: use one of US, GB, CA, DE, AU, FR, JP' ] || fail "stderr for an unsupported country: $err"
json_err=$("$bin" --json check US 2026-02-30 || true)
[ "$json_err" = '{"error":"invalid_date","message":"invalid date `2026-02-30`: day does not exist in that month"}' ] || fail "JSON error: $json_err"

if [ "$failures" -ne 0 ]; then
    echo "$failures smoke check(s) failed" >&2
    exit 1
fi
echo "smoke test passed"
