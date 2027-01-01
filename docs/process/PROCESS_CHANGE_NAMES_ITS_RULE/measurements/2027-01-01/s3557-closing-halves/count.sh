# Counts the closing halves handed in since a time: hand-ins of a task whose build half was handed in before. Prints: CLOSING <n>
log="$(git rev-parse --git-common-dir)/builder-pool.log"
awk -v start="${1:?a UTC time, as 2027-01-01T00:00:00Z}" '
  function field(k,  s) { if (!match($0, "\"" k "\":\"[^\"]*\"")) return ""; s = substr($0, RSTART, RLENGTH); sub("^\"" k "\":\"", "", s); sub("\"$", "", s); return s }
  field("event") == "brief" && field("kind") == "build-half" { asked[field("detail")] = 1 }
  field("event") == "done" && /"handed_in":true/ {
    t = field("detail")
    if (t in half) { if (field("utc") >= start) n++ } else if (t in asked) half[t] = 1
  }
  END { print "CLOSING " n + 0 }
' "$log"
