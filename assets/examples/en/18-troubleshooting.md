# Troubleshooting record · [Short description]

> Collect observations and distinguish them from hypotheses. Use a short, redacted log excerpt. [Template index](README.md)

## Summary

In [environment], [action] produces [actual result]. The expected result is [expected result].

- First seen — [Time]
- Affected — [People, files, or environments]
- Status — [Investigating / Mitigated / Fixed]

## Environment

| Item | Value |
| :--- | :--- |
| Operating system | [System and version] |
| Application | [Version] |
| Document traits | [Size, images, or tables] |
| Recent changes | [Upgrade, settings change, or file move] |

## Minimal steps to reproduce

1. Open [redacted sample document].
2. Do [one specific action].
3. Observe [repeatable symptom].

## Evidence

```text
10:00 Opened the document
10:01 Moved the Markdown file and left the images folder in place
10:02 The local image was missing from the preview
```

## Hypotheses and findings

| Hypothesis | Test | Observation | Outcome |
| :--- | :--- | :--- | :--- |
| The relative image path is broken | Check the image folder beside the document | The image stayed in the old folder | Confirmed |
| [Hypothesis] | [Test] | [Observation] | [Confirmed / Ruled out] |

## Fix and verification

**Change** — [Specific fix or mitigation]

- [ ] The original steps no longer produce the symptom.
- [ ] Related workflows still succeed.
- [ ] Saving and reopening preserves the result.
- [ ] The instructions explain how to prevent a recurrence.

## Follow-up

[Owner] will complete [preventive step or further investigation] by [date].

Try adding a ruled-out hypothesis, adding a log entry, and emphasizing the outcome in bold.
