# Tier 1+2 Performance Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or executing-plans. User supplied method: parallel subagents, disjoint file ownership.

**Goal:** Land Tier 1 (trivial/low-risk) + Tier 2 (medium) perf items from 2026-12-09 audit. No Tier 3.

**Architecture:** Four parallel workers, disjoint files. Worker A settings/budget/build, B larp-gpu, C larp-hle, D apps/larp. Main integrates + verifies.

**Global constraints:**
- Rust 1.88+ workspace, edition 2024. No new deps unless trivially justified.
- Preserve behavior unless item says change default. Risky items (fuse dispatches, fence downgrade, lock drop, async readback, audio sharding) only if implementable safely with cargo check passing; otherwise document deferral reason in final report, do not force.
- No Tier 3: no heap-view refresh throttle, no NtWriteVirtualMemory SEH rewrite, no RT/quality preset, no TAA/ultra-scale defaults.
- Each worker: run `cargo check -p <crate>` for touched crates; add/run focused test where logic extractable. Report files+lines changed.
- Do NOT commit. Main reviews diff before commit (no commit requested yet).

## Tasks

### Task A — settings/budget/build
Files: `crates/larp-hle/src/settings/file.rs`, `crates/larp-game/src/settings.rs` (only if default fn), `crates/larp-gpu/src/pager.rs`+`cardmem.rs` conflicts with B — A owns pager/cardmem budget derivation + texture_detail default wiring in hle settings; `crates/larp-gpu/src/pipeline/make.rs` pipeline_wait default (B owns pipeline/host.rs, blobs.rs only); `Cargo.toml` profile.
Steps:
- [ ] Test: first-run settings file contains resolution=1920x1080, upscaler_mode=performance (add unit test near file.rs if test harness exists; else assert via existing tests + grep).
- [ ] Implement `default_text` baseline + auto budget derivation when VRAM <10GiB (proportional only-lower path) + texture_detail=1 when budget small (else unchanged), pipeline wait default 8ms, `codegen-units=1` in release. Leave `debug=line-tables-only` (crash-offset docs depend on it), no target-cpu global, no panic=abort.

### Task B — GPU
Files: `crates/larp-gpu/src/pipeline/host.rs`, `crates/larp-gpu/src/pipeline/blobs.rs`, `crates/larp-gpu/src/host.rs`, `crates/larp-gpu/src/barriers.rs`, `crates/larp-gpu/src/list.rs`, `crates/larp-gpu/src/planes.rs`. NOT pager/cardmem (A).
Steps:
- [ ] RootSig dedup cache by blob hash; DXIL hash from slices (no to_vec copy).
- [ ] Enlarge relay inflight slots (justify size, cap memory).
- [ ] Skip inflight-fetch dispatch when nothing flagged in card compare (only if condition provably safe; else leave + report).
- [ ] Barrier batching/SRV cache/thread-local Vec in list.rs/blobs CALLS gating where trivial.
- [ ] `cargo check -p larp-gpu`.

### Task C — HLE CPU
Files: `crates/larp-hle/src/modules/{xmem,audio,apu,gameinput.rs,gameinput/*,dstorage,files,xasync}.rs`.
Steps:
- [ ] xmem `placed_ref` no Arc clone; drop PHYSICAL lock around wait/syscalls only if relock/recompute pattern safe (comment plan at :751).
- [ ] gameinput: GetKeyboardState once/8ms reuse buffer; SDL tick 4ms + plug every Nth; gate stats behind existing diagnostics/off pattern (mirror dstorage `stats::off`) — default-off stats must not change input behavior.
- [ ] apu/audio/dstorage/files: reused scratch, no alloc+zero large buffers per packet/request.
- [ ] xasync: cap pool ~2*cores, spawn outside lock, idle retire if simple; else cap only.
- [ ] Audio: condvar wake instead of 2ms park if simple; sharding only if safe — else report deferral.
- [ ] `cargo check -p larp-hle`.

### Task D — apps/larp
Files: `apps/larp/src/{heap_events,mips,subrender,hooks}.rs`.
Steps:
- [ ] heap_events: reused Vecs per frame flip; SeqCst fence downgrade ONLY with written correctness argument in code comment; else leave + report.
- [ ] mips: TLS last-hit for ramp_address; single-lock release path if simple; cache hand_out desc if immutable verified.
- [ ] subrender: TLS last-entry cache for track_cell/shadow_view.
- [ ] hooks: iterate in place instead of collect where easy.
- [ ] `cargo check -p larp`.

## Review focus
- Settings: existing user file values must never be overwritten by new defaults.
- Budget lowering: too low = retry storm; derive only at startup before hand-outs.
- Stats gating: no input behavior change when diagnostics off.
- xmem lock drop: range recompute after relock mandatory.
- Fence downgrade: wrong = missed material binds (visual corruption).

## Verify
`cargo check --workspace` (or `-p larp -p larp-gpu -p larp-hle`), `cargo test -p larp-hle -p larp-gpu` if tests compile reasonably fast, `git diff --stat` review per worker.
