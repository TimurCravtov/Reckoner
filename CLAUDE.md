## Do not edit without being asked

Change files only when the user asks for a change. Naming a topic ("let's focus on X", "let's look at Y") is not asking:
read, test, say what you found, then ask what to do and wait for the answer. Finding a bug is not permission to fix it.

## Git

Do not commit unless asked. When asked, use conventional commits and do not append "Coauthored-by-Claude" line.

## Changelog

Write what a person using the app would notice and care about: a new thing it can do, something that was broken and
is fixed, something clearly faster. Do not add entries for small polish. Keep entries to one or two short lines.

## Checks

`npm run check`, `npm test`, and `cargo test` in `src-tauri`.

## Files

Reckoner renames and deletes real files. Test that only in a scratch folder made for the purpose.

## Running the app

How to run it on this machine is in `CLAUDE.local.md` (git-ignored, one per machine):

@CLAUDE.local.md
