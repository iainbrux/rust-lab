#!/usr/bin/env python3
"""PreToolUse guard for the rust-lab sandbox.

Enforces the three hard constraints that permission rules cannot express:

1. No Bash command may write into `units/`. The Edit and Write denies in
   settings.json cover those two tools, but a shell redirection can put a path
   anywhere in a command string, so a prefix-wildcard rule cannot catch it.
   Reads stay allowed on purpose: reviewing Iain's own code is most of what the
   agent is here for.
2. No `cargo` run inside `keyboard-cli`. That tree is read-only, and a cargo run
   there writes `target/` and takes the build lock another session may hold.
3. No implementer subagent. Denying a subagent by name is not expressible as a
   permission rule in Claude Code 2.1.236, so it is done here.

Written in Python rather than shell because `jq` is not installed on this
machine, and the first version of this guard failed open when it was missing.
A guard that fails open is worse than no guard, so anything unexpected here
denies. Printing nothing and exiting 0 means "no opinion", which falls through
to the normal permission flow.
"""

import json
import re
import sys

DENIED_SUBAGENTS = {
    "rust-implementer",
    "algorithms-implementer",
    "python-implementer",
}

# `[^|;&]*` keeps each pattern inside a single command of a pipeline or list, so
# `cat units/x | grep y` is not read as a write.
UNITS = r"[^|;&]*units/"
BASH_RULES = [
    (
        re.compile(r">\s*['\"]?" + UNITS),
        "Redirection into units/. Iain writes every line of Rust in units/ himself "
        "(hard constraint 4).",
    ),
    (
        re.compile(r"\b(tee|cp|mv|install|rsync|ln|truncate|touch|mkdir|rm|rmdir)\b" + UNITS),
        "This command would create, move or remove something in units/. That tree is "
        "Iain's (hard constraint 4).",
    ),
    (
        re.compile(r"\bsed\b[^|;&]*-i" + UNITS),
        "In-place sed on units/. That tree is Iain's (hard constraint 4).",
    ),
    (
        re.compile(r"\bcargo\s+(new|init|add|fix|fmt|clippy)\b" + UNITS),
        "cargo would modify units/. Iain scaffolds and fixes his own crates "
        "(hard constraint 4).",
    ),
    (
        re.compile(r"\bdd\b[^|;&]*of=" + UNITS),
        "dd into units/. That tree is Iain's (hard constraint 4).",
    ),
    (
        re.compile(r"\bcd\b[^|;&]*keyboard-cli[^|;&]*&&[^|;&]*\bcargo\b"),
        "Never run cargo in keyboard-cli (hard constraint 1): it writes target/ and takes "
        "the build lock another session may be holding. Copy the snippet into rust-lab and "
        "build it there.",
    ),
    (
        re.compile(r"\bcargo\b[^|;&]*--manifest-path[^|;&]*keyboard-cli"),
        "Never run cargo in keyboard-cli (hard constraint 1). Copy the snippet into "
        "rust-lab and build it there.",
    ),
]


def deny(reason):
    json.dump(
        {
            "hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "permissionDecision": "deny",
                "permissionDecisionReason": reason,
            }
        },
        sys.stdout,
    )
    sys.exit(0)


def main():
    payload = json.load(sys.stdin)
    tool = payload.get("tool_name") or ""
    args = payload.get("tool_input") or {}

    if tool == "Bash":
        command = args.get("command") or ""
        for pattern, reason in BASH_RULES:
            if pattern.search(command):
                deny(reason)
    elif tool in ("Agent", "Task"):
        subagent = args.get("subagent_type") or ""
        if subagent in DENIED_SUBAGENTS:
            deny(
                f"The {subagent} subagent is denied in this repo. It writes code, and Iain "
                "types every line of Rust here (hard constraint 4). Explaining, reviewing "
                "and answering questions are all still allowed."
            )


if __name__ == "__main__":
    try:
        main()
    except Exception as exc:  # noqa: BLE001 - fail closed, never open
        deny(f"rust-lab guard could not evaluate this call ({exc!r}), so it is denied.")
