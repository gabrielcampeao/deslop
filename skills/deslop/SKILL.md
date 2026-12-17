---
name: deslop
description: Use when generating or reviewing a user interface, dashboard, admin panel, landing page, form, prose or code with a model, when output looks generic or "made by AI", when a prompt says only "modern" or "clean", or before shipping anything generated.
---

# deslop

## Core principle

Slop is what a model produces when nobody made a decision. Every gap in the brief is filled with the average of the training data: purple gradients, floating cards, a greeting with an emoji, three nested boxes. The fix is intent written down before generation, then a mechanical check after it.

## Before generating: the brief

Write this first. If the user did not give it, interview them, one question at a time, until every slot is filled. Do not start the screen with an empty slot.

| Slot | Answer it with |
| --- | --- |
| User | One persona and their job: salesperson, engineer, HR analyst |
| Daily actions | The three things this person does most on this screen, in order |
| Urgent state | What needs attention now: overdue, failed, waiting for a decision |
| Scope | What the screen has, and what it deliberately leaves out |
| Business rules | What must be prevented, and which default protects the user |
| Data | Realistic extremes: long names, values in the millions, empty lists, a narrow screen |
| Direction | Concrete visual words plus one reference product in the same domain. "Modern" is not a direction |

## While generating: the screen contract

A generated app screen is done when:

1. The first thing visible is the urgent state and the actions it needs.
2. Rare actions (invite team, settings, billing) live one level down, on the screen that owns them.
3. Metrics and charts sit on their own screen, every chart with labels and a legend.
4. Every element that reacts to hover is clickable, and the click does something.
5. Each form field states its purpose once: a label, plus help only when it adds a fact.
6. Every default is the least destructive option. Invites start at the lowest role; promotion happens elsewhere.
7. One accent color, one radius, one elevation level or none, one typeface pair chosen for this product.
8. Lists the user scans are tables with filters and export. A board view exists only if the workflow moves items between stages.

## Defaults to replace

| Default | Replace with |
| --- | --- |
| Purple, indigo, violet, gradients | One brand color, flat fills |
| Inter, Roboto, Open Sans, Poppins with no reason | A typeface picked for the product |
| `Welcome back, Ana` or `Good morning, Dana` with emoji and tagline | The task list |
| Big number cards for team size, win rate | Actions on home, metrics on their own screen |
| Card inside card inside panel | Spacing and alignment to group |
| Hover lift and shadow on static content | No motion, or motion that shows a state change |
| Pulsing `All systems operational` | Nothing |
| "AI insights" card on the home screen | A button that opens it where it is needed |
| `Reimagined`, `Seamless`, `Supercharge` | A claim with a noun or a number |
| Cream background and serif everywhere to look less generated | Still a default. Decide from the brief |

## After generating: check

1. Run `deslop check <path>` on the markup, styles, prose and code. Fix every finding or state why it stays. `deslop check --json` gives one object per finding if you parse the result.
2. Ask the model: "List what makes this look generated." Fix each item it names.
3. Fill the brief's extremes into the screen: longest name, largest value, empty state. Fix what breaks.
4. Swap the product name for a competitor's. If the screen still fits, it says nothing about this product. Revise.

## Common mistakes

* Treating slop as ugly. Slop often works; the cost is that it hides the urgent work and tells the client nobody paid attention.
* Fixing visuals and keeping the structure. Removing gradients from a dashboard of vanity cards is still a dashboard of vanity cards.
* Skipping the brief because the task looks small. Small screens get the most average output.
