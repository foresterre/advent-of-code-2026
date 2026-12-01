mkdir -p $DAY
curl "https://adventofcode.com/2026/day/$DAY/input" --header "Cookie: session=$(cat .token)" > $DAY/input.txt