# Lite heuristics for SK086-R01, SK086-R03 and SK086-R06 (line based, data only, never executed).
# Comments and string literals are blanked before matching.
function clean(text,    out, i, c, d, q) {
  out = ""
  i = 1
  while (i <= length(text)) {
    c = substr(text, i, 1)
    d = substr(text, i, 2)
    if (incomment) {
      if (d == "*/") { incomment = 0; i += 2 } else i++
    } else if (d == "/*") {
      incomment = 1; i += 2
    } else if (d == "//") {
      break
    } else if (c == "\"" || c == "'") {
      q = c
      i++
      while (i <= length(text) && substr(text, i, 1) != q) {
        if (substr(text, i, 1) == "\\") i++
        i++
      }
      i++
      out = out "\"\""
    } else {
      out = out c
      i++
    }
  }
  return out
}
function flush(   v) {
  for (v in pending) print file ":" pending[v] ": SK086-R06 return value of call is not checked"
  delete pending
}
{
  n++
  line = clean($0)
  if (line ~ /(^|[^A-Za-z0-9_])function[ \t]/) {
    flush()
    callline = 0
    delete locals
  }
  if (line ~ /(^|[^A-Za-z0-9_])(uint[0-9]*|int[0-9]*|bool|address|bytes[0-9]*|string)(\[\])?([ \t]+(memory|storage|calldata|payable))?[ \t]+[A-Za-z_][A-Za-z0-9_]*[ \t]*(=|;)/) {
    decl = line
    sub(/[ \t]*(=|;).*/, "", decl)
    nf = split(decl, parts, /[ \t]+/)
    locals[parts[nf]] = 1
  }
  if (line ~ /\(bool[ \t]+[A-Za-z_][A-Za-z0-9_]*/) {
    decl = line
    sub(/.*\(bool[ \t]+/, "", decl)
    sub(/[^A-Za-z0-9_].*/, "", decl)
    locals[decl] = 1
  }
  if (line ~ /tx\.origin/ && line ~ /(==|!=|(^|[^A-Za-z0-9_])(require|if|assert)[ \t]*\()/) print file ":" n ": SK086-R03 tx.origin used to authorize"
  if (line ~ /(^|[^A-Za-z0-9_])(require|assert|if|return)([^A-Za-z0-9_])/) {
    for (v in pending) if (line ~ ("(^|[^A-Za-z0-9_])" v "([^A-Za-z0-9_]|$)")) delete pending[v]
  }
  if (callline > 0 && line ~ /^[ \t]*[A-Za-z_][][A-Za-z0-9_.]*[ \t]*[-+*\/]?=[^=]/) {
    base = line
    sub(/^[ \t]*/, "", base)
    sub(/[^A-Za-z0-9_].*/, "", base)
    if (!(base in locals)) {
      print file ":" callline ": SK086-R01 external call before a state update"
      callline = 0
    }
  }
  if (line ~ /\.call[ \t]*[{(]/) {
    if (line !~ /(^|[^A-Za-z0-9_])(require|assert|if|return)([^A-Za-z0-9_])/) {
      if (line ~ /=/ && line ~ /\(bool[ \t]+[A-Za-z_][A-Za-z0-9_]*/) {
        v = line
        sub(/.*\(bool[ \t]+/, "", v)
        sub(/[^A-Za-z0-9_].*/, "", v)
        pending[v] = n
      } else {
        print file ":" n ": SK086-R06 return value of call is not checked"
      }
    }
    if (callline == 0) callline = n
  }
}
END { flush() }
