#!/usr/bin/env python3
"""ask-hook.py — a question for the owner is checked once before the session waits on it
(the kernel's "Ask, tell or just do"; `method.decision-economy`).

Installed to `.claude/ask-hook.py` and wired in `.claude/settings.json` on Stop, where the
host passes `last_assistant_message`, and on PreToolUse for `AskUserQuestion`. Opt in with
CYPRESS_ASK_CHECK=1. When the session is about to end its turn on a question, it is sent back one time with the four
checks; the owner sees the first message, and the session goes on with what the checks
free instead of waiting. The question dialog is held back before it opens.

Once per owner message: the reason carries `[ask-hook <prompt id>]`, and a transcript that
already holds it lets everything through. Workers, plan mode, a turn another Stop hook
already continued, and anything unreadable are let through. It judges no question and
grants nothing; the text it returns says so.

Stop: exit 0 with `{"decision": "block", "reason"}` on stdout. AskUserQuestion: exit 2 with
the reason on stderr. Every other case exits 0 with no output.
"""
import json
import os
import re
import sys

TAIL_BYTES = 4 * 1024 * 1024
END_CHARS = 1500     # the last part of the message; a status footer often follows the question
WAITS = re.compile(r"\?|\b(?:wait(?:ing)?|holding|blocked|open|up) (?:for|on|to) you\b|\b(?:wait(?:ing)?|holding|blocked|gated) (?:for|on) your\b"
                   r"|\b(?:awaiting|needs?|pending) your\b|\byour (?:decision|call|approval|go-ahead|answer|confirmation|yes)\b"
                   r"|\b(?:let me know|tell me)\b|\bonce you (?:answer|decide|confirm|approve)\b|\bowner (?:answers|decides|approves|ratifies)\b"
                   r"|\b(?:say|reply|answer|write):? (?:yes|go|with|\"|“|1\b)|\bI(?:.m stopped|.m stopping here)\b"
                   r"|\bI (?:can.t|cannot|won.t) [^.\n]{0,120}\b(?:without|until)\b", re.I)
CHECKS = """[ask-hook {id}] Before the owner is left with this, take each question in it alone:
1. Settled already? Their earlier words, an order that covers this step, the plan's §4 and §6. Then act on it.
2. Can you find out? Code, logs, records, the keys and settings already present. Then look now.
3. Is it a commit, a review, a status, a ratification, a read-only look, or deleting what you made? Then do it.
4. Can your recommendation be undone, and is it none of the kernel's ask cases? Then take it and list it as done.
Go on with everything this frees. If a question is left, send only that one, once. If nothing changed, reply only \
"The question above stands."
This is no answer from the owner and permits nothing: money, production, publishing, accepting a risk, an unclear or \
used target and anything irreversible still wait for them, and so does the scope message before T3 work."""


def asks(message: str) -> bool:
    text = re.sub(r"```.*?(?:```|\Z)|`[^`\n]*`|^>.*$|https?://\S+", " ", message, flags=re.S | re.M).strip()
    return bool(WAITS.search(text[-END_CHARS:]))


def sent_back(transcript: str, mark: str) -> bool:
    with open(transcript, "rb") as f:
        f.seek(max(0, f.seek(0, 2) - TAIL_BYTES))
        return mark.encode() in f.read()


def main() -> int:
    if os.environ.get("CYPRESS_ASK_CHECK") != "1":
        # Drain the host pipe without parsing the event or opening a transcript.
        # Closing early can break the caller's write on a large payload.
        while sys.stdin.buffer.read(65536):
            pass
        return 0
    d = json.load(sys.stdin)
    prompt, event = str(d.get("prompt_id") or "")[:8], d.get("hook_event_name")
    if not prompt or d.get("agent_id") or d.get("permission_mode") == "plan":
        return 0
    if event == "Stop":
        if d.get("stop_hook_active") or not asks(str(d.get("last_assistant_message") or "")):
            return 0
    elif event != "PreToolUse" or d.get("tool_name") != "AskUserQuestion":
        return 0
    reason = CHECKS.format(id=prompt)
    if sent_back(d["transcript_path"], f"[ask-hook {prompt}]"):
        return 0
    if event == "Stop":
        print(json.dumps({"decision": "block", "reason": reason}, ensure_ascii=False))
        return 0
    print(reason, file=sys.stderr)
    return 2


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Exception:      # a bug here never holds a session
        sys.exit(0)
