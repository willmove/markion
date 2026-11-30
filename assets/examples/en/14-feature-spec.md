# Feature specification · [Feature name]

> Start with the user goal and keep the acceptance criteria observable. [Template index](README.md)

## Users and problem

**Target users** — [Role]

**Problem** — In [situation], the user needs to [task] but is blocked by [constraint].

**Expected outcome** — [Measurable improvement]

## User story

As [role], I want to [action] so I can [benefit].

## Main flow

1. The user starts at [entry point].
2. The user provides [required input].
3. The system presents [result] for confirmation.
4. The user can [next action].

## Rules and edge cases

| Condition | Expected behavior | Feedback or recovery |
| :--- | :--- | :--- |
| Required input provided | Show the result | Indicate where it was saved |
| User cancels | Keep existing content | Return to the previous view |
| Input is invalid | Identify the field or value | Allow a correction and retry |
| [Edge case] | [Expected behavior] | [Recovery] |

## Acceptance criteria

- [ ] Given [condition], when the user [action], they see [observable result].
- [ ] Canceling preserves existing content.
- [ ] An error message explains a recovery action.

## Out of scope

[Deferred request and the reason for deferral]

## Open questions

- [Question] · [Owner] · [Decision date]

Try adding an error case, emphasizing a required rule in bold, and turning a rule into a checklist item.
