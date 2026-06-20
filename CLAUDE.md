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

## The AI-integration track (the user's real goal: AI performance engineer / infra)
The user is building toward an **AI performance / infrastructure engineering** role. That reframes *why* we build this:
a from-scratch DB is the most honest way to learn the exact substrate AI infra runs on. Vector databases
(pgvector, Qdrant, Milvus, LanceDB) are not magic — they are this engine plus a similarity index. So every milestone
above is also an AI-infra building block, and we'll extend the roadmap with a vector/perf track:

8. **Vector storage** — store fixed-size embeddings (`[f32; D]`). Teaching seam, surfaced early: a 1536-dim
   `text-embedding-3` vector is `1536 × 4 = 6144` bytes — **larger than one 4 KB page**. That forces a real design
   decision (span pages / multi-page records / a larger page size / quantize), reusing the M2 slotted-page muscle.
9. **ANN index** — approximate nearest-neighbor search: **HNSW** (a graph whose nodes reference each other by
   `page_id`, *exactly* the "no raw pointers, use page ids" discipline from M4) or **IVF-PQ** (clustering + product
   quantization). This is the conceptual cousin of the B+Tree.
10. **Distance kernels & the perf playground** — cosine / dot / L2 similarity. This is where the *performance
    engineer* is forged: **SIMD** (`std::simd` / AVX), cache-friendly memory layout (already our recurring theme),
    **quantization** (scalar / product) to cut memory bandwidth, batching, and disciplined benchmarking
    (`criterion`, `cargo flamegraph`, p99 latency, throughput vs. recall trade-offs).

**AI-facing surface (later, once the engine is real):** expose the DB to an LLM agent via a tool/function-calling
interface (think MCP-style), so it works as a **RAG backend** — top-k retrieval with metadata filters (filtered
vector search is *the* hard problem in production RAG).

**Seams to plant now, in current milestones (flag each one as we do it):**
- The `Page` already holds opaque bytes (`data: [u8; PAGE_SIZE]`) — an embedding is just bytes. Keep it generic.
- When we design the slotted-page record format (M2), keep it general enough to hold *vector + metadata*, not just rows.
- Keep `PAGE_SIZE` / the record model flexible enough to support multi-page (oversized) records for large vectors.

Resume narrative this produces: "built a storage + indexing engine and extended it into a vector database with
SIMD-accelerated ANN search" — which is precisely the AI-perf/infra story.

## Project layout
- `building_db/` — the Rust crate (`cargo` commands run from here: `cd building_db && cargo build && cargo test`).
- `lessons/` — HTML lessons, one per scenario.
- `references/` — production DBs we study + source-grounded notes (~9.5k lines). **Read `references/SYNTHESIS-rustobase-design.md`
  when planning any lesson** — it holds the per-milestone "what to steal / what to keep classical / Lesson hook"
  decisions drawn from SpacetimeDB (relational/transactional, → M1–M7), Qdrant (vector DB, → M8–M10), and
  redb (disk-paged CoW B-tree, → the **M3 buffer pool + M4 B+Tree blueprint** the other two lack). Each repo
  has an overview + a `*-deep/` folder of byte-level concept breakdowns; `references/README.md` indexes them.
  The three clones (`spacetimedb`, `qdrant`, `redb`) are gitignored; the `.md` notes are committed.
- `teaching/` — **the evidence-based operating model for HOW we teach** (grounded in learning-science research:
  worked examples, the testing effect, MCQ design, spacing, mastery, multimedia/Mayer). **Read `teaching/README.md`
  before designing any lesson or deciding whether to withhold / give a worked example / drop an MCQ / gate a milestone.**
- `database_builder_guide.md` — the original teaching directive.
- `.gitignore` — ignores `target/`, `*.db`, and the reference clones.

## CURRENT STATUS (update this each session)
**Milestone 1 — COMPLETE.** `building_db/src/lib.rs` has `PAGE_SIZE`, the `Page` struct, `DatabaseError`
(`Io`/`InvalidRead`/`InvalidWrite`) + `From<io::Error>`, and a working `DiskManager` with `open`, `read_page`,
`write_page` (all real bodies, no `unwrap`). A `#[cfg(test)]` round-trip test (`write_then_read_round_trip`) passes
with `?` on both I/O calls. Build is green/zero-warning.

**Milestone 2 — JUST STARTED (slotted-page architecture).** Lesson written; user is at the *design* stage
(layout constants + `SlottedPage` struct + method signatures), bodies not yet written.

**Key realization established in M2 lesson:** the `Page` struct's `page_id`/`lsn` Rust fields are NOT persisted —
`write_page` only writes `buf` bytes. So all slotted-page bookkeeping must live *inside* the page bytes (a page header).

**Proposed M2 layout (user to finalize):**
- Header (16 B): `page_id` u64 @0, `lsn` u32 @8 (🚩 M6 seam), `slot_count` u16 @12, `free_end` u16 @14 (init 4096).
- Slot entry (4 B): `record_offset` u16, `record_len` u16. Slot i at `HEADER_SIZE + i*SLOT_SIZE`. `record_len = 0` = tombstone.
- All in-page offsets are u16 (page is 4096 < 65535); on-disk format is little-endian (`to_le_bytes`/`from_le_bytes`).

**The user's next moves (their tasks — guide, don't do for them):**
1. Define `HEADER_SIZE`/`SLOT_SIZE` + field offset constants; defend the `u16` choice.
2. Decide the Rust representation: `struct SlottedPage<'a> { bytes: &'a mut [u8] }` (lifetimes!) vs. free fns on `&mut [u8]`.
3. Write signatures only: `init`, `insert(&mut self, record: &[u8]) -> Result<u16, _>` (returns slot id),
   `get(&self, slot_id: u16) -> Result<&[u8], _>`, plus header get/set helpers.
4. Error plumbing for `try_into()` on slices: add a `Corruption` variant or a `From<TryFromSliceError>` impl (let them choose).

**Rust focus for M2:** `to_le_bytes`/`from_le_bytes`, `slice::try_into()` without `unwrap`, lifetimes on a borrowing struct, `copy_from_slice`.
**AI seam (flagged):** keep `insert`/`get` byte-generic so a record can be a row OR an embedding+metadata.

**Next scenario after that:** M2b — bodies of `insert`/`get`, then `delete` + compaction, with unit tests inspecting raw header bytes.

The latest lesson is `lessons/milestone-2-slotted-page.html`.
