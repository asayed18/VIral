# Security policy

## Reporting a vulnerability

Please do **not** open a public issue for a security flaw (e.g. unsafe parsing
of untrusted files, command injection, DLL loading issues). Instead use
GitHub's private vulnerability reporting on this repository
(**Security → Advisories → Report a vulnerability**), or contact the maintainer
via their GitHub profile.

Include: affected component/commit, reproduction steps, and impact. Maintainers
will acknowledge, fix, and coordinate disclosure.

## Scope notes

- This project contains **no game files** and must never be used to distribute
  them. Reports about piracy are out of scope.
- `larp.exe` is an unsigned binary that maps/patches an Xbox PE in memory;
  some antivirus heuristic flags are expected false positives. The full
  GPL-3.0-or-later source in this repository lets you build and audit it
  yourself with `cargo build --release -p larp`.
- `larp zip-logs` strips your Windows username before packaging logs, but
  review the archive before attaching it to a public issue.
