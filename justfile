default:
    @just --list

# download a puzzle input: just fetch 2024 4
fetch year day:
    #!/usr/bin/env bash
    set -euo pipefail
    [[ "{{ year }}" =~ ^20[0-9]{2}$ ]] || { echo "invalid year: {{ year }} (expected e.g. 2024; usage: just run <lang> <year> <day> [part])" >&2; exit 1; }
    : "${AOC_SESSION:?AOC_SESSION is not set (add it to .env)}"
    mkdir -p inputs/{{ year }}
    curl -fsS --cookie "session=$AOC_SESSION" \
        -A "github.com/JulOuellet/advent-of-code" \
        -o "inputs/{{ year }}/$(printf %02d {{ day }}).txt" \
        "https://adventofcode.com/{{ year }}/day/{{ day }}/input"

# run a solution on the real input: just run rust 2024 4
run lang year day part="":
    #!/usr/bin/env bash
    set -euo pipefail
    d=$(printf %02d {{ day }})
    input="inputs/{{ year }}/$d.txt"
    [ -f "$input" ] || just fetch {{ year }} {{ day }}
    case {{ lang }} in
      rust) cargo run -q --release --manifest-path rust/Cargo.toml -- {{ year }} {{ day }} {{ part }} < "$input" ;;
      *)    echo "unknown language: {{ lang }}" >&2; exit 1 ;;
    esac

# run the example tests: just test rust 2024 4 [part]
test lang year day part="":
    #!/usr/bin/env bash
    set -euo pipefail
    d=$(printf %02d {{ day }})
    filter="y{{ year }}::d$d::tests"
    [ -z "{{ part }}" ] || filter="$filter::test_part{{ part }}"
    case {{ lang }} in
      rust) cargo test -q --manifest-path rust/Cargo.toml "$filter" ;;
      *)    echo "unknown language: {{ lang }}" >&2; exit 1 ;;
    esac
