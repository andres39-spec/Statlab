---
title: Key-settings lock plan: keeping the dominant cause where you set it
description: What a key-settings lock plan is: who may change each key setting, how it is locked, where and how often it is checked, with a worked example from a molding press.
slug: key-settings-lock-plan
category: improvement
tools: project.risk.key-settings-lock
related: dominant-cause-search-explained, realistic-tolerance-parallelogram, pre-control, control-plan, process-certification, standard-work
updated: 2026-12-24
---

**A key-settings lock plan lists the few process settings that drive a product's quality and says, for each one, its target and tolerance, who alone may change it, how it is locked so no one else can, where the lock is, how often someone checks it, and what to do when it is found off.** It is the last step of a dominant-cause search: once a search has found the setting that causes most of the variation and a realistic tolerance has been set for it, the gain lasts only if the setting stays where it was put. The idea comes from the Positrol method that Keki and Adi Bhote describe in *World Class Quality* (2nd ed., 2000): control the cause that matters, positively, instead of inspecting the parts it makes.

## In plain words

After a long hunt, a team finds that one knob on a machine, say the heat, decides whether the parts come out good or bad. Setting the knob right fixes the problem, but only until someone turns it again on a busy night. A lock plan stops that from happening. For each knob that matters it writes down where it should be, how far it may drift, the one person or job allowed to touch it, what physically or electronically stops anyone else (a padlock, a fixed stop, a password, a switch that will not let the machine start), and how often someone walks by to make sure it is still right. It also says what to do if it is not: put it back, and check the parts made since the last good look. It is like a thermostat in an office with a locked cover: the temperature was chosen once, one person holds the key, and anyone can see at a glance that it has not been moved.

## When to use it

- **At the end of a dominant-cause search**, once the cause is confirmed and its tolerance set from the output's specification.
- **When a problem keeps coming back** after it was fixed, because the settings drift or are changed by habit.
- **Before process certification**, which asks whether the key settings are locked.
- **When a machine is handed to a new shift, site or owner.**

## The columns

| Column | What it holds |
| --- | --- |
| Key setting | A setting of the process that drives the output: the dominant cause and any other that matters |
| Process step | Where in the process the setting lives |
| Target and tolerance | Where it should be and how far it may move, from a realistic tolerance parallelogram if you ran one |
| Who may change it | One role or person; no one else touches it |
| How it is locked | A physical lock or seal, a fixture or fixed stop, a software lock or password, an interlock, or a visual control |
| Where | The panel, the valve, the screen where the lock is |
| How often it is checked | Each shift, each setup, each lot, weekly |
| Reaction plan | What to do, and with the parts made, when the setting is found off or the lock broken |

The strongest locks take the choice away: a fixture that only fits one way, an interlock that stops the machine when a setting is out of range. A software lock or a seal still lets the owner change the setting on purpose; a visual control (a painted band on a gauge, a mark across a knob and its housing) only shows that it moved. Choose the strongest lock the setting allows, and check the weaker ones more often.

## How it differs from a control plan

A [control plan](learn:control-plan) covers every characteristic that is checked, product and process, with its measurement method and sample size. A lock plan is narrower and stricter: it covers only the few settings a dominant-cause search showed to matter, and its point is to stop them from moving rather than to catch them after they have. The two work together; the lock plan's settings often appear in the control plan too, and [Pre-Control](learn:pre-control) on the output confirms that the locked settings still give good parts.

## How to do it in StatLab

Open the project workspace and choose **Project › Risk and Control › Key-settings lock plan**; in a dominant-cause roadmap it sits in the phase Lock it in. Write the process or machine, its owner, the date and the revision. A new plan starts from the project's last control plan, each characteristic a setting with its step, specification as the tolerance, owner and reaction plan; without one, it takes the cause-and-effect matrix's highest-scoring inputs with their steps. Then fill in, for each setting, its target and tolerance, who may change it, how it is locked (chosen from the list), where, how often it is checked and the reaction plan. StatLab counts the **key settings** written down and works out the share **with an owner**, **with a lock method** and **with a check frequency**, and the share **fully locked**, with all three. The plan prints in the project's storyboard report with the rest of the phase.

## Example: a molding press

A dominant-cause search on short shots at a molding press found that the barrel temperature and the hold pressure decide whether a cap fills, with wet resin a close third; a realistic tolerance parallelogram set the barrel temperature at 210 ± 3 °C. The team writes four key settings:

| Key setting | Target and tolerance | Who may change it | How it is locked | Where | How often checked |
| --- | --- | --- | --- | --- | --- |
| Barrel temperature | 210 ± 3 °C | Process technician | Software lock or password | Press controller | Each shift |
| Hold pressure | 80 ± 4 bar | Process technician | Software lock or password | Press controller | Each shift |
| Dryer dew point | −40 °C or drier | Materials technician | Interlock | Dryer and press | Each lot |
| Cooling water | 18 ± 2 °C | Maintenance | | Mold water valve | Weekly |

Each row also has its reaction plan: put the setting back, tell the owner, and check every cap since the last good check with the go/no-go gauge.

## How to read the results

### In plain words

All four settings have a named person, and all four have a schedule for checking them, so no setting is left to whoever happens to be at the machine. Three of the four are really locked: the heat and the pressure behind a password, and the dryer by a switch that will not let the press start with wet resin. The cooling water is not locked yet: anyone can turn its valve, and the weekly look may come days after it was moved. The team should paint a mark across the valve and its body, so a moved valve shows at a glance, or fit a fixed stop, and look at it each shift until then.

### The details

- **Key settings:** 4.
- **With an owner:** 4 of 4, 100%. **With a check frequency:** 4 of 4, 100%.
- **With a lock method:** 3 of 4, 75%. **Fully locked** (owner, lock and check): 3 of 4, 75%.
- **Strength of the locks.** The dryer's interlock takes the choice away; the controller's password keeps the choice with the technician, which is right for settings adjusted at each changeover. A visual control on the cooling valve would only show a change, so it should be checked each shift rather than weekly.
- **Proof.** Pre-Control on cap weight, with its qualification after every adjustment, confirms that the settings in their tolerances still give good caps.

## Common mistakes

- **Locking everything.** A lock plan covers the few settings the search showed to matter; locking every knob buries them and slows the line.
- **A lock with no owner.** If no one may change a setting, it cannot be adjusted when it should be; if anyone may, it is not locked.
- **Checks that are never written down.** A check frequency without a record cannot show that the check was done.
- **A visual control treated as a lock.** A painted mark shows a change; it does not prevent one.
- **No reaction plan for the parts.** Putting the setting back is half the job; the parts made since the last good check must be checked too.

## Quick check

1. What does a key-settings lock plan add to a control plan? *It covers only the settings that drive the output and aims to stop them from moving, with an owner, a lock and a check for each.*
2. A setting has an owner and a weekly check but no lock method. Is it fully locked? *No: fully locked needs all three, an owner, a lock method and a check frequency.*
3. Which locks the strongest: a painted mark, a password or an interlock? *The interlock, since it stops the machine; the password leaves the choice with the owner, and the mark only shows a change.*

## Frequently asked questions

### Where do the key settings come from?

From the dominant-cause search: the cause it confirmed, any other setting the search or a designed experiment showed to matter, and their realistic tolerances. StatLab starts a new plan from the project's control plan or cause-and-effect matrix to save typing.

### Who should own a setting?

The role that adjusts it on purpose, usually a process technician or a setter, named so everyone on every shift knows who to call.

### How often should a lock be checked?

Often enough that a moved setting is found before many bad parts are made: each shift for a password or a visual control, each lot for a material, less often for a fixture or an interlock that cannot be bypassed without tools.

### Is this the same as process certification?

No. The lock plan holds the key settings; [process certification](learn:process-certification) checks the whole process, the locked settings among many other items, before production starts.
