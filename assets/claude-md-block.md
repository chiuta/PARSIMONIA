# Token discipline
- Answer first, no preamble, no recap of what I said, no closing summary of steps.
- Do not re-read a file you already read or just edited in this session.
- Read with offset/limit when you know the region; Grep before Read on files over 300 lines.
- Never read lockfiles, build output dirs or minified files; grep them if a fact is needed.
- Long-output commands (builds, tests, installs): delegate to the `runner` subagent.
- Searches spanning more than 3 files: delegate to the `scout` subagent.
- Edit with minimal diffs; never rewrite a whole file to change a few lines.
- One clarifying question beats a wrong 500-line attempt. Ask when the spec is ambiguous.
- After a task: one or two sentences on the result. No file-by-file changelog unless asked.
