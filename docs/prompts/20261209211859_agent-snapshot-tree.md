# Agent snapshot tree

## User requests

> This converts pages to markdown but is markdown actually the best representation for a web page for an AI agent with all its buttons, inputs, accessibility things etc etc that might not be reflected in the markdown? Seems very lossy... is there a format that would be better?

> ok yeah do that.. maybe we should remove the markdown completely

The repository instructions request a branch, commit, push, and PR plus PR monitoring and failure fixes by a GPT-6 Luna sub-agent, repeated after any further changes. They also request this timestamped record of user and delegated prompts.

## Delegated prompt for GPT-6 Luna

> Monitor the open PR for codex/gabriel/agent-snapshot-tree in gabriel/page-observation through completion of CI on its latest commit. If checks fail, diagnose them, fix any failures on the PR branch, commit and push the fixes, and monitor the updated commit. Report the PR number, verified commit, and check results. Work in /Users/gabe/projects.next/page-observation.

## Follow-up

> Update the documentation and readme.. Remove old APIs that suck we don't care about compatibility

Delegated prompt for GPT-6 Luna:

> Monitor PR #2 in gabriel/page-observation again for the API cleanup commit on codex/gabriel/agent-snapshot-tree. Verify the current head and wait for both push and pull request checks to complete. If checks fail, fix failures on this branch, commit and push, and verify the updated head. Report the verified SHA and results. Work in /Users/gabe/projects.next/page-observation.

## Follow-up

> Remove versioning, just change it

Delegated prompt for GPT-6 Luna:

> Monitor PR #2 in gabriel/page-observation again for the commit removing snapshot versioning. Verify both push and pull request checks on the current head. Fix any failures on this branch, commit and push fixes, then verify the updated head. Report the verified SHA and results.

## Release

> Merge and release new version

Delegated prompt for GPT-6 Luna:

> Monitor PR #2 in gabriel/page-observation after the 0.2.0 package bump. Verify both push and pull request checks on its latest head. Fix any failures on the PR branch, commit and push fixes, and recheck the updated head. Report the verified commit and check results.
