---
title: Just do it: fixing problems whose cause and cure are known
description: When a problem's cause and fix are already clear, plan the fix, do it and check it worked. How to tell when that fits, with a label printer example.
slug: just-do-it
category: improvement
tools:
related: action-plan, pdca-cycle, dmaic-explained, a3-report, five-whys
updated: 2026-12-23
---

**A just-do-it project is the lightest roadmap for improvement: when the cause of a problem and its cure are already clear to everyone, the team plans the fix, does it, and checks that it worked, without the analysis phases of a larger method.** Many problems are like this: a missing guard, a wrong setting in a program, a form with a confusing field. Sending them through a [DMAIC](learn:dmaic-explained) project wastes weeks; fixing them without checking the result risks fixing the wrong thing. The just-do-it roadmap keeps the two steps that matter: a plan with an owner and a date, and a check afterward.

## In plain words

Some problems do not need a study. If the light in the hallway is out because the bulb is dead, you change the bulb and flip the switch to see that it works. A just-do-it project is that, written down: what the fix is, who does it and by when, and a check afterward that the problem is gone. The one danger is fooling yourself that the cause is known when it is only a guess. If people disagree about the cause, or the fix has been tried before and the problem came back, it is not a just-do-it.

## When it fits, and when it does not

| A just-do-it fits when… | Use a larger method when… |
| --- | --- |
| The cause is known and everyone agrees on it | People disagree about the cause |
| The fix is simple, cheap and reversible | The fix is costly or hard to undo |
| It can be done in days | It will take weeks of work |
| The result can be checked directly | The problem comes and goes, and only data will show if it is gone |

If the conditions on the right apply, use a [PDCA](learn:pdca-cycle) cycle, an [A3](learn:a3-report) or DMAIC instead.

## The two phases

1. **Plan.** Write the problem, the known cause, the fix, its owner and its date in an [action plan](learn:action-plan). Tollgate: the fix, its owner and its date, with the cause and the fix clear to everyone.
2. **Do and check.** Make the fix, then check the result against the problem as it was described. Record what was learned. Tollgate: the fix done and shown to work.

## Example: labels printed off-center

The label printer on a packing line prints the lot number 4 mm off-center on about one box in ten since a software update last week. The maintenance technician finds that the update reset the printer's label-offset setting to its default; the setting record from before the update shows the correct value. Everyone agrees on the cause.

**Plan:** restore the offset from the setting record (owner: maintenance technician, today); add the offset to the printer's backup of settings so that the next update cannot lose it (owner: IT, this week). **Do and check:** the offset is restored at 10:00; the next 200 boxes are checked by eye at packing, and none is off-center. IT confirms the backup now holds the setting. The lesson goes into the line's notes: after any printer update, compare the settings with the backup.

## How to run it in StatLab

Start a workspace with **Project › New workspace…** and choose **Just do it**. It has two phases: Plan, with the action plan, and Do and check, with lessons learned. Write the actions with their owners and dates, and close each phase with **Project › Tollgate review…**, which records the checklist ("the cause and the fix are clear to everyone"; "the result was checked after the fix") with who approved it and when. Even a small fix then leaves a record in the storyboard report.

## Common mistakes

- **A guess called a known cause.** If the fix has been tried before, the cause was not known.
- **No check.** Without a check, a fix that did not work looks like one that did.
- **Doing it without telling anyone.** Others may depend on the setting or the form you changed.
- **Turning every problem into a just-do-it.** Problems with unknown causes need analysis.

## Quick check

1. *The team disagrees about why a machine jams. Is this a just-do-it?* No. The cause is not known; use PDCA, an A3 or DMAIC.
2. *What are the two phases of the just-do-it roadmap?* Plan, and do and check.
3. *Why record the check?* So the record shows the fix worked, not just that it was done.

## Frequently asked questions

### Is a just-do-it the same as a quick win?

Very close. A quick win is often a just-do-it found during a larger project and fixed straight away, while the project carries on with the harder causes.

### Does a just-do-it need a sponsor?

Usually only the area's supervisor needs to agree. If the fix affects other departments, tell them before making it.

### What if the check shows the problem is still there?

Then the cause was not what everyone thought. Undo the change if it hurts, and move the problem to a method with an analysis phase, such as a PDCA cycle.
