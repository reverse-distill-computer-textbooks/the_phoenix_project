# Application guide

An independent practice page keyed to the broad nonfiction resource topics after chapter 35 in the first edition. The examples and exercises below are new and use the library service from this companion, not the novel’s setting.

## Pick the outcome first

Choose one patron action, such as renewing a loan, and one owner for the whole outcome. Record successful renewals and failure reasons. A narrower objective gives the team a baseline before an intervention and keeps completion from meaning merely “the code was merged.”

## Why combine delivery and operations?

A change is done when the patron can use it reliably, not when the repository accepts it. Connect the work record to deployment evidence, the patron-facing check, and any recovery action. A team that cannot see those together may increase deployment rate and simultaneously make the service worse.

## Trace the lineage without treating it as a recipe

A queue at a specialist is a good place to borrow ideas from manufacturing and constraints. But software also has feedback loops, exploratory work, and changes that can be inexpensive to reverse. Map your actual handoffs and review arrivals before adopting a practice merely because it worked elsewhere.

## Flow, feedback, and learning

Improve **flow** by reducing batch size and protecting the bottleneck. Improve **feedback** by measuring renewal success after each change and routing the signal to the person who can act. Improve **learning** by comparing experiments in an incident review and recording why a practice was kept or dropped. Applying only one can backfire: fast changes without a reliable feedback loop make it easier to repeat mistakes.

## Test a common misconception

“A team doing continuous delivery should deploy every change immediately.” Not necessarily: delivery means keeping a releasable state, and the release decision still depends on user needs, blast radius, and the quality of rollback. Try a reversible rollout to one service area when it gives useful evidence.

## Count every kind of work

Keep visible customer projects, internal improvements, planned service changes, and unplanned interruptions in a common capacity view. These are accounting categories, not separate departments. If a renewal incident diverts two specialists for an afternoon, show which planned work lost that time rather than making the interruption disappear from the schedule.

## Take the comparison further

Read the book’s own resource guide and ask where one practice would change the result in your team. Then pick a concrete hypothesis: “With a cap of three active reviewer requests, admitted waiting falls without shifting overload to the hidden backlog.” Compare both numbers, not just admitted wait.

### Worked check

In one six-hour window the service admits twelve jobs and defers eight. Its mean admitted waiting time falls from two hours to one. Did delivery improve? **Not enough evidence.** Track age from original request and the size and age of the deferred backlog, plus completions; the lower average can just move wait outside the metric.

[Python flow lab](../examples/python/flow.py) · [Rust flow lab](../examples/rust/src/main.rs)
