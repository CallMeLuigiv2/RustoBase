# RustoBase — Building a Database Engine From Scratch in Rust

> **For Claude:** This file is the source of truth for how to work on this project. Read it fully, then read
> `database_builder_guide.md` (the teaching directive) and the newest file in `lessons/` before responding.
> The human is learning — follow the teaching contract below; do **not** just write the code for them.

## What this project is
A relational database engine built from scratch in **Rust**, as a guided learning project. The goal is twofold:
1. Make the user a genuinely better **Rust / systems programmer** (they've read the Rust book but written little code).
2. Produce a **resume-grade** project — so we go further than a toy: storage → indexing → query → **WAL/recovery → transactions**.

## The teaching contract (non-negotiable)
Defined in full in `database_builder_guide.md`. Summary:
- **Socratic, high-friction.** Never dump complete files/modules. Hand the user struct fields and method *signatures* to
  write; make them reason about trade-offs. Explain the *why* before any code skeleton.
- When they're stuck or wrong, **halt and probe their mental model** with one or two precise questions before correcting.
- **Ban `.unwrap()` / `.expect()`** — model errors with a custom `DatabaseError` enum and `?`.
- Each lesson follows the four-part template: **Architectural Context → Worked Blueprint → Core Challenge → Diagnostic Question.**

## Workflow rules (how we actually operate)
- **HTML lessons.** At every new scenario / change of pace, render a self-contained HTML lesson into `lessons/`
  (dark theme + **rough.js** hand-drawn diagrams — reuse the styling already in `lessons/milestone-1-page-layer.html`).
  The **chat stays clean** for live Q&A and design defenses; lessons hold the diagrams and structure.
- **🚩 Checkpoints.** When a clean, self-contained unit of work is done, drop a "🚩 commit now" checkpoint to build the
  user's git reflex. Teach the git workflow as we go (Conventional Commits: `feat:`/`fix:`/`docs:`/`test:`/`refactor:`/`chore:`, imperative mood).
- **Production-grade comments.** `///` doc comments for the public contract (+ a `# Errors` section); `//` inline comments
  for the *why* behind a non-obvious decision. Never restate the *what*.

## The roadmap (7 milestones)
1. **Page Layer & Disk Storage** — 4 KB pages, `DiskManager`, `page_id × PAGE_SIZE` offsets  ← *in progress*
2. Slotted-Page Architecture — variable-length rows in a fixed page
3. Buffer Pool Manager — frames, page table, LRU/Clock eviction, pin/dirty flags
4. B+ Tree indexing — children referenced by `page_id`, not raw pointers
5. Execution Engine & SQL/command parser — Volcano (row-at-a-time) iteration
6. **WAL + crash recovery** — ARIES-style: Analysis → Redo → Undo; steal + no-force (the "production" leap)
7. **Transactions + concurrency control** — MVCC or 2PL, isolation levels

Seams for later milestones are planted early (e.g. the `lsn` field reserved in the page header in M1 is unused until M6).
Always tell the user when doing this and why.

## Project layout
- `building_db/` — the Rust crate (`cargo` commands run from here: `cd building_db && cargo build && cargo test`).
- `lessons/` — HTML lessons, one per scenario.
- `database_builder_guide.md` — the original teaching directive.
- `.gitignore` — ignores `target/`, `*.db`.

## CURRENT STATUS (update this each session)
**Milestone 1, mid-implementation.** `building_db/src/lib.rs` has:
- `PAGE_SIZE` const, `Page` struct (`page_id: u64`, `log_sn: u32`, `data: [u8; PAGE_SIZE]`),
  `DiskManager { file_page: File }`, and `DatabaseError { Io, InvalidRead, InvalidWrite }`.
- Correct, complete **signatures** for `read_page(&mut self)`, `write_page(&mut self)`, `open() -> Result<DiskManager, _>`.
- Bodies are **empty / not yet written**. The `From<io::Error>` impl body is also empty.

**The user's next moves (their tasks — guide, don't do for them):**
1. Stub the three bodies with `todo!()` and finish the `From<io::Error>` one-liner (`DatabaseError::Io(e)`) so `cargo build` is green.
2. 🚩 First real commit of the compiling scaffold.
3. Write the real `read_page` body: guard (`buf.len() != PAGE_SIZE`) → offset (`page_id * PAGE_SIZE as u64`) →
   `seek(SeekFrom::Start(offset))?` → `read_exact(buf)?` → `Ok(())`. Gotcha to let them hit: traits must be in scope
   (`use std::io::{Seek, Read, SeekFrom}`).

**Next scenario after that:** `write_page`, then a `#[test]` proving a write→read round-trip. New lesson + new 🚩 checkpoint.

The latest lesson is `lessons/milestone-1b-disk-manager-and-git.html`.
