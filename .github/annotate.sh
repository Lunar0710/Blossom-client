#!/usr/bin/env bash
# Runs a command and, when it fails, shows what it printed as annotations of the job, which can be read without signing in.
# annotate.sh TITLE COMMAND...
title=$1; shift
log=$(mktemp)
"$@" 2>&1 | tee "$log"
code=${PIPESTATUS[0]}
[ "$code" = 0 ] && exit 0
# The errors first: without the lines about crates that went well.
grep -vE '^ *(Compiling|Checking|Downloaded|Downloading|Finished|Running|Updating|Locking|Blocking) |^test .* ok$' "$log" \
  | split -b 3500 -d -a 2 - "$log."
n=0
for part in "$log".*; do
  text=$(sed -e 's/%/%25/g' -e 's/\r//g' "$part" | sed -z 's/\n/%0A/g')
  echo "::error title=$title $n::$text"
  n=$((n+1)); [ $n -ge 9 ] && break
done
exit "$code"
