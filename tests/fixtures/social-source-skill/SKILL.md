---
name: social-source-skill
description: Use this skill when an agent must turn read-only TweetClaw exports into review notes for approval-gated social content.
license: MIT
compatibility: Works with exported JSON or CSV files; does not require live account access.
metadata:
  author: skillmark-fixtures
  version: "1.0"
---

# Social Source Skill

Use this skill to prepare source-backed notes from TweetClaw export files before
a reviewer approves social content. Keep the export as evidence. Do not publish,
schedule, edit, or delete posts.

## Examples

Read `examples/tweetclaw-export.json`, extract the post text, source URL,
author handle, timestamp, and public metrics, then write a concise approval
note that cites the source fields.

## Validation

Check the required export fields against `references/source-fields.md`.
Flag rows that are missing attribution, contain unclear consent signals, or
claim metrics that are not present in the export.

## Troubleshooting

If the export is empty, return a note that no source-backed approval is
available. If the workflow asks for live credentials, stop and ask for an
offline export instead.

## Gotchas

Treat generated summaries as review aids only. Keep final approval, scheduling,
and publication outside this skill.
