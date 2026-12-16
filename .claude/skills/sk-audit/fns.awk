# The free functions and inherent methods of Rust files, "name file:line" per line: those of a
# trait or of an `impl … for …` (an interface's, alike by design) and those of tests are left
# out. Braces are counted roughly (strings and comments not parsed): good enough for candidates.
FNR == 1 { depth = 0; skip = 0; pending = ""; test_attr = 0 }
{
  line = $0
  sub(/\/\/.*/, "", line)
  if (line ~ /#\[cfg\(test\)\]/ || line ~ /#\[test\]/) test_attr = 1
  if (!skip && pending == "") {
    if (line ~ /^[ \t]*(pub(\([a-z:]+\))? )?(unsafe )?trait [A-Za-z]/ ||
        line ~ /^[ \t]*(unsafe )?impl[ <].* for [^{]*/ ||
        (test_attr && line ~ /^[ \t]*(pub(\([a-z:]+\))? )?(mod|fn) /)) {
      pending = "skip"; start = depth
    } else if (line ~ /^[ \t]*(pub(\([a-z:]+\))? )?(const )?(async )?(unsafe )?fn [a-z_][a-z0-9_]{3,}/) {
      name = line; sub(/.*fn /, "", name); sub(/[^a-z0-9_].*/, "", name)
      print name, FILENAME ":" FNR
    }
    if (line ~ /[^ \t]/ && line !~ /^[ \t]*#\[/) test_attr = 0
  }
  n = split(line, ch, "")
  for (i = 1; i <= n; i++) {
    if (ch[i] == "{") { depth++; if (pending == "skip") { skip = 1; pending = "" } }
    else if (ch[i] == "}") { depth--; if (skip && depth == start) skip = 0 }
  }
  if (pending == "skip" && line ~ /;[ \t]*$/) pending = ""
}
