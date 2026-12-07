# The Phoenix Project: independent reading companion

A spoiler-free operational workbook for readers of Gene Kim, Kevin Behr, and George Spafford’s *The Phoenix Project* (IT Revolution Press, 2013 first edition, ebook ISBN 9781457191350). It uses the verified order of the novel’s 35 numbered chapters as reading checkpoints. The chapter-page titles and groupings below are original, not titles from the novel. A separate application guide follows the broad topics of the first edition’s nonfiction resource guide.

The exercises use an invented municipal library lending platform. They develop practices you can try on your own system: visible queues, small releases, direct feedback, incident learning, and measurement. They do not summarize the story, describe its characters or scenes, or replace reading the book.

## Read and search

Run `python3 -m http.server 8000` from the repository root, then open [the local reader](http://localhost:8000). Text rendering and highlighting use pinned CDN libraries. The Markdown links below also work on GitHub. No Pages deployment is assumed.

## Try the parallel Python and Rust examples

```sh
python3 examples/python/flow.py
cargo test --manifest-path examples/rust/Cargo.toml -- --nocapture
cargo run --manifest-path examples/rust/Cargo.toml
```

The FIFO review model compares completion-time scheduling to an independent tick-by-tick simulator. In both languages, the test enumerates 49,152 combinations of arrivals, service times and work-in-progress caps. A completion frees a slot before same-tick admission. Deferred tickets are counted but not retried, so a small cap can improve admitted wait by moving unmet demand out of view. For real planning, measure deferred age and retry behavior explicitly. This is an invented example, not production evidence.

## Sources

- [IT Revolution’s official book page and resources](https://reader.itrevolution.com/library/phoenix-project)
- [First-edition publisher-provided ebook contents](https://www.oreilly.com/library/view/the-phoenix-project/9781457191350/)

The repository license applies to our original exercises, reader and examples, not the book.

## Reading checkpoints

- [01 · Inventory Before Prioritization](chapters/01.md)
- [02 · Redefining an Outage](chapters/02.md)
- [03 · Making Escalation Reproducible](chapters/03.md)
- [04 · Time-Boxed Intake](chapters/04.md)
- [05 · Observing the Handoff](chapters/05.md)
- [06 · Separate Evidence From Hypothesis](chapters/06.md)
- [07 · Finding the System Boundary](chapters/07.md)
- [08 · Tracking Work Without Punishing Reporting](chapters/08.md)
- [09 · Front-Line Updates and Clear Ownership](chapters/09.md)
- [10 · Find the Step That Sets the Pace](chapters/10.md)
- [11 · Count the Work That Never Gets a Card](chapters/11.md)
- [12 · Reserve Scarce Review for Work That Needs It](chapters/12.md)
- [13 · Shield the Step You Depend On](chapters/13.md)
- [14 · Finish Before Starting Another Ticket](chapters/14.md)
- [15 · Leave Room for Variable Demand](chapters/15.md)
- [16 · Make Handoffs Smaller and Testable](chapters/16.md)
- [17 · Choose the Next Job With the Whole Queue in View](chapters/17.md)
- [18 · Read the Flow Data and Remeasure the Constraint](chapters/18.md)
- [19 · Release in a reversible slice](chapters/19.md)
- [20 · Shrink the batch before speeding up the pipeline](chapters/20.md)
- [21 · Move durable feedback into the cheapest stage](chapters/21.md)
- [22 · Monitor the service promise, not just the machine](chapters/22.md)
- [23 · Prove the fallback preserves a usable experience](chapters/23.md)
- [24 · Make on-call evidence reusable](chapters/24.md)
- [25 · Delete toil by changing the underlying work](chapters/25.md)
- [26 · Improve a runbook by rehearsing it](chapters/26.md)
- [27 · Use release evidence to choose the next improvement](chapters/27.md)
- [28 · Run experiments that can prove you wrong](chapters/28.md)
- [29 · Make learning repeatable](chapters/29.md)
- [30 · Keep lending metrics honest](chapters/30.md)
- [31 · Govern risk without blocking every change](chapters/31.md)
- [32 · Practice recovery before the busy season](chapters/32.md)
- [33 · Make suppliers accountable for the whole handoff](chapters/33.md)
- [34 · Transfer ownership with evidence](chapters/34.md)
- [35 · Plan the next ninety days](chapters/35.md)
- [Application guide](chapters/application.md)
