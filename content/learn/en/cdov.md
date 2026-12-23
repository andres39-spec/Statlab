---
title: CDOV: Concept, Design, Optimize, Verify for product development
description: The four phases of CDOV for developing robust products and technologies, the tools and tollgates of each, and a worked example of a garden pump impeller.
slug: cdov
category: improvement
tools:
related: dmadv, qfd-explained, ct-tree, doe-explained, fmea-explained, dmaic-explained
updated: 2026-12-23
---

**CDOV is a four-phase roadmap for developing a new product or technology: choose the Concept from customers' requirements, Design it and understand its functions, Optimize its settings so it performs well despite noise (variation in materials, use and environment), and Verify that it meets the requirements before launch.** It is a design-for-Six-Sigma roadmap like [DMADV](learn:dmadv), with its weight on the engineering in the middle: knowing how each design parameter drives each function, and choosing settings that make the product robust.

## In plain words

A new product has to work not only in the lab, but also in a cold garage, with a slightly worn part and in the hands of someone who did not read the manual. CDOV is a path in four steps for designing such a product: choose the idea that best meets what customers need, work out how each part of the design affects what the product does, find the settings that keep it working well despite the things nobody can control, and prove it on real prototypes before launch. It is like developing a recipe that tastes right in any oven and with any brand of flour, not only in your own kitchen.

## The four phases

| Phase | Purpose | Main tools | Tollgate |
| --- | --- | --- | --- |
| Concept | Gather requirements and choose a concept | [Charter](learn:project-charter), [voice of the customer](learn:voice-of-the-customer), Kano analysis, [house of quality](learn:qfd-explained), Pugh matrix | A concept chosen on the customers' requirements |
| Design | Define the functions, their measures and the risks | Design [FMEA](learn:fmea-explained), [CT tree](learn:ct-tree), factorial designs | A design whose functions are understood and their risks assessed |
| Optimize | Make the design robust to noise | [Designed experiments](learn:doe-explained), response surface and Taguchi designs, the response optimizer, Monte Carlo simulation | Settings that make the design robust to noise |
| Verify | Prove capability and prepare production | Capability analysis, [control plan](learn:control-plan), handoff, lessons learned | A capable design ready for launch |

## When to use it

- Developing a new product or a new technology, especially where performance depends on many design parameters.
- When robustness matters: the product must work across materials, users and conditions.
- When the organization's product development already runs on concept, design and verification gates, and CDOV's tollgates can sit on them.

## Example: a garden pump impeller

A company develops an impeller for a small garden pump. **Concept:** customers want 30 L/min at 2 bar, quiet running and no clogging with leaves. Three concepts (open, semi-open and closed impellers) are compared on those requirements; the semi-open impeller wins on clogging. **Design:** a [CT tree](learn:ct-tree) maps flow and pressure to the blade angle, blade count, tip clearance and inlet diameter; a design FMEA flags the tip clearance, which grows as the housing wears. **Optimize:** a designed experiment varies blade angle and blade count at two tip clearances (the noise). The chosen settings give 31 to 33 L/min whether the clearance is new or worn, where the first design dropped from 32 to 26 L/min. **Verify:** 60 prototypes from pilot tooling meet the flow requirement with capability, and the control plan sets the checks for production.

## How to run it in StatLab

Start a workspace with **Project › New workspace…** and choose **CDOV**. Its four phases appear with their tollgates and checklists, and each suggests its usual tools and analyses: the voice of the customer, Kano analysis, house of quality and Pugh matrix in Concept; the design FMEA and CT tree in Design; Monte Carlo simulation with response surface, Taguchi and optimizer analyses in Optimize; capability analysis and the control plan in Verify. Add tools from the Project menu, attach the analyses you run to their phase, close each phase with **Project › Tollgate review…**, and export the whole development as a storyboard with **Project › Storyboard report…**.

## Common mistakes

- **Optimizing only for the average.** Robustness means testing the design against noise, not only at nominal conditions.
- **Choosing a concept by enthusiasm.** Compare concepts on the requirements, in a matrix.
- **Verifying on hand-made prototypes only.** Verify on parts made the way production will make them.
- **Losing the reasons.** The storyboard keeps why each setting was chosen, which the next design team will need.

## Quick check

1. *What does the Optimize phase look for?* Settings that keep the design performing well despite noise.
2. *In the example, what was the noise factor?* The tip clearance, new or worn.
3. *Which phase chooses among the concepts?* Concept.

## Frequently asked questions

### What is noise in CDOV?

Anything that affects performance but cannot or will not be controlled in use: material variation, wear, temperature, how customers use the product. A robust design keeps performing as noise changes.

### Is CDOV only for physical products?

It was built for products and technologies. For services and business processes, [DMADV](learn:dmadv) is usually a better fit.

### Does CDOV replace a company's product development process?

No. It is a set of tools and tollgates that fits inside one, making sure customers' requirements and robustness are dealt with at each stage.
