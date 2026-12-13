---
name: rust-guidelines
description: Use when writing, reviewing, or refactoring Rust code. Applies the Microsoft Pragmatic Rust Guidelines; consult the online checklist for the authoritative rules.
---

# Rust Programming Guidelines

The authoritative reference is the **Microsoft Pragmatic Rust Guidelines**:

- Checklist: https://microsoft.github.io/rust-guidelines/guidelines/checklist/index.html
- Full guidelines: https://microsoft.github.io/rust-guidelines/
- Agent-oriented full text: https://microsoft.github.io/rust-guidelines/agents/all.txt

## How to use

1. Before writing or reviewing non-trivial Rust code, consult the checklist below and read the reference file for each rule that applies.
2. Rules are grouped by category. Focus on the sections relevant to the code at hand.
3. Cite rules by their ID (e.g. `M-FROM-ERROR`) when explaining a review finding.
4. When a guideline conflicts with an explicitly stated project requirement, confirm the deviation with the human and document the rationale.
5. Verify with `cargo fmt --check`, `cargo clippy -- -D warnings`, and `cargo test` before considering Rust work done.

## Checklist

### Universal

- [Follow the upstream guidelines (M-UPSTREAM-GUIDELINES)](references/M-UPSTREAM-GUIDELINES.md)
- [Use static verification (M-STATIC-VERIFICATION)](references/M-STATIC-VERIFICATION.md)
- [Lint overrides should use `#[expect]` (M-LINT-OVERRIDE-EXPECT)](references/M-LINT-OVERRIDE-EXPECT.md)
- [Public types are Debug (M-PUBLIC-DEBUG)](references/M-PUBLIC-DEBUG.md)
- [Public types meant to be read are Display (M-PUBLIC-DISPLAY)](references/M-PUBLIC-DISPLAY.md)
- [If in doubt, split the crate (M-SMALLER-CRATES)](references/M-SMALLER-CRATES.md)
- [Names are free of weasel words (M-WEASEL-WORDS)](references/M-WEASEL-WORDS.md)
- [Names of items are short (M-SHORT-NAMES)](references/M-SHORT-NAMES.md)
- [Prefer regular over associated functions (M-REGULAR-FN)](references/M-REGULAR-FN.md)
- [Magic values are documented (M-DOCUMENTED-MAGIC)](references/M-DOCUMENTED-MAGIC.md)
- [Use structured logging with message templates (M-LOG-STRUCTURED)](references/M-LOG-STRUCTURED.md)

### Library / Interoperability

- [Types are Send (M-TYPES-SEND)](references/M-TYPES-SEND.md)
- [Native escape hatches (M-ESCAPE-HATCHES)](references/M-ESCAPE-HATCHES.md)
- [Don't leak external types (M-DONT-LEAK-TYPES)](references/M-DONT-LEAK-TYPES.md)
- [Items come from their original crate (M-FOREIGN-REEXPORTS)](references/M-FOREIGN-REEXPORTS.md)
- [Accept `impl AsRef<>` where feasible (M-IMPL-ASREF)](references/M-IMPL-ASREF.md)
- [Accept `impl RangeBounds<>` where feasible (M-IMPL-RANGEBOUNDS)](references/M-IMPL-RANGEBOUNDS.md)
- [Accept `impl 'IO'` where feasible ('sans IO') (M-IMPL-IO)](references/M-IMPL-IO.md)

### Library / UX

- [Abstractions don't visibly nest (M-SIMPLE-ABSTRACTIONS)](references/M-SIMPLE-ABSTRACTIONS.md)
- [Avoid smart pointers and wrappers in APIs (M-AVOID-WRAPPERS)](references/M-AVOID-WRAPPERS.md)
- [Prefer types over generics, generics over dyn traits (M-DI-HIERARCHY)](references/M-DI-HIERARCHY.md)
- [Errors are canonical structs (M-ERRORS-CANONICAL-STRUCTS)](references/M-ERRORS-CANONICAL-STRUCTS.md)
- [Canonical error conversion uses `From`, not `map_err` (M-FROM-ERROR)](references/M-FROM-ERROR.md)
- [Complex type construction has builders (M-INIT-BUILDER)](references/M-INIT-BUILDER.md)
- [Complex type initialization hierarchies are cascaded (M-INIT-CASCADED)](references/M-INIT-CASCADED.md)
- [Services are Clone (M-SERVICES-CLONE)](references/M-SERVICES-CLONE.md)
- [Essential functionality should be inherent (M-ESSENTIAL-FN-INHERENT)](references/M-ESSENTIAL-FN-INHERENT.md)
- [Modules are balanced in size and scope (M-BALANCED-MODULES)](references/M-BALANCED-MODULES.md)
- [Don't define preludes (M-NO-PRELUDE)](references/M-NO-PRELUDE.md)
- [Parameter ordering is consistent (M-PARAMETER-CONSISTENCY)](references/M-PARAMETER-CONSISTENCY.md)
- [Collections implement the appropriate iter traits (M-COLLECTION-TRAITS)](references/M-COLLECTION-TRAITS.md)
- [Functions are `async` over returning a Future (M-ASYNC-FN)](references/M-ASYNC-FN.md)

### Library / Resilience

- [I/O and system calls are mockable (M-MOCKABLE-SYSCALLS)](references/M-MOCKABLE-SYSCALLS.md)
- [Test utilities are feature gated (M-TEST-UTIL)](references/M-TEST-UTIL.md)
- [Integration tests live under `tests/` (M-INTEGRATION-TESTS)](references/M-INTEGRATION-TESTS.md)
- [Use the proper type family (M-STRONG-TYPES)](references/M-STRONG-TYPES.md)
- [Newtypes guard their invariants (M-STRONG-TYPES-GUARD)](references/M-STRONG-TYPES-GUARD.md)
- [Builders validate in final `.build()` (M-BUILD-RESULT)](references/M-BUILD-RESULT.md)
- [Don't glob re-export items (M-NO-GLOB-REEXPORTS)](references/M-NO-GLOB-REEXPORTS.md)
- [Avoid statics (M-AVOID-STATICS)](references/M-AVOID-STATICS.md)
- [Production code uses telemetry, not println (M-LOG-NOT-PRINT)](references/M-LOG-NOT-PRINT.md)

### Library / Building

- [Libraries work out of the box (M-OOBE)](references/M-OOBE.md)
- [Native `-sys` crates compile without dependencies (M-SYS-CRATES)](references/M-SYS-CRATES.md)
- [Features are additive (M-FEATURES-ADDITIVE)](references/M-FEATURES-ADDITIVE.md)

### Macros

- [Macros are a last resort (M-MACRO-LAST-RESORT)](references/M-MACRO-LAST-RESORT.md)
- [Prefer 'macros by example' over proc macros (M-EXAMPLE-OVER-PROC)](references/M-EXAMPLE-OVER-PROC.md)
- [Macros don't lie about signatures (M-MACROS-DONT-LIE)](references/M-MACROS-DONT-LIE.md)
- [Macros assume main crate (M-MACRO-MAIN-CRATE)](references/M-MACRO-MAIN-CRATE.md)
- [Pin supporting proc macro crates (M-MACRO-VERSION-PIN)](references/M-MACRO-VERSION-PIN.md)
- [Third party items come from hidden `_private` module (M-MACRO-HELPERS)](references/M-MACRO-HELPERS.md)
- [Proc macros should have separate impl crate incl. tests (M-PROC-IMPL)](references/M-PROC-IMPL.md)
- [Proc macros don't produce implied or hidden items (M-PROC-IMPLIED-ITEMS)](references/M-PROC-IMPLIED-ITEMS.md)

### Applications

- [Use mimalloc for apps (M-MIMALLOC-APPS)](references/M-MIMALLOC-APPS.md)
- [Applications may use Anyhow or derivatives (M-APP-ERROR)](references/M-APP-ERROR.md)
- [Applications target highest viable target-cpu (M-TARGET-CPU)](references/M-TARGET-CPU.md)

### FFI

- [Isolate DLL state between FFI libraries (M-ISOLATE-DLL-STATE)](references/M-ISOLATE-DLL-STATE.md)
- [Business logic belongs in core crates, FFI only translates (M-FFI-TRANSLATES)](references/M-FFI-TRANSLATES.md)
- [FFI crates follow established naming conventions (M-FFI-NAMING)](references/M-FFI-NAMING.md)

### Correctness

- [Unsafe needs reason, should be avoided (M-UNSAFE)](references/M-UNSAFE.md)
- [Unsafe implies undefined behavior (M-UNSAFE-IMPLIES-UB)](references/M-UNSAFE-IMPLIES-UB.md)
- [All code must be sound (M-UNSOUND)](references/M-UNSOUND.md)
- [Panic means 'stop the program' (M-PANIC-IS-STOP)](references/M-PANIC-IS-STOP.md)
- [Detected programming bugs are panics, not errors (M-PANIC-ON-BUG)](references/M-PANIC-ON-BUG.md)
- [Panic continuation is last resort (M-PANIC-CONTINUATION)](references/M-PANIC-CONTINUATION.md)
- [Custom panics have a helpful message (M-PANIC-MESSAGE)](references/M-PANIC-MESSAGE.md)

### Performance

- [Optimize for throughput, avoid empty cycles (M-THROUGHPUT)](references/M-THROUGHPUT.md)
- [Identify, profile, optimize the hot path early (M-HOTPATH)](references/M-HOTPATH.md)
- [Long-running tasks should have yield points (M-YIELD-POINTS)](references/M-YIELD-POINTS.md)
- [Reuse allocations where possible (M-MEM-REUSE)](references/M-MEM-REUSE.md)
- [Library telemetry does not tank performance (M-LOG-OVERHEAD)](references/M-LOG-OVERHEAD.md)
- [Nested type hierarchies should avoid needless indirection (M-AVOID-INDIRECTION)](references/M-AVOID-INDIRECTION.md)
- [Use boxed slices and strings for immutable owned sequences (M-BOX-DST)](references/M-BOX-DST.md)
- [Shrink collections to fit after building (M-SHRINK-TO-FIT)](references/M-SHRINK-TO-FIT.md)
- [Use a fast hasher where possible (M-FAST-HASHER)](references/M-FAST-HASHER.md)
- [Collections are created with sufficient initial capacity (M-INITIAL-CAPACITY)](references/M-INITIAL-CAPACITY.md)
- [Hot `async` functions reduce stack size (M-ASYNC-STACK-SIZE)](references/M-ASYNC-STACK-SIZE.md)

### Project

- [Common settings come from the workspace Cargo.toml (M-CARGO-WORKSPACE)](references/M-CARGO-WORKSPACE.md)
- [The workspace lists and versions all crates (M-CRATES-IN-WORKSPACE)](references/M-CRATES-IN-WORKSPACE.md)
- [All crates are siblings in one folder (M-CRATES-FLAT-FOLDER)](references/M-CRATES-FLAT-FOLDER.md)
- [New crates target latest edition (M-LATEST-EDITION)](references/M-LATEST-EDITION.md)
- [MSRV is conservatively updated (M-MSRV)](references/M-MSRV.md)

### Documentation

- [First sentence is one line; approx. 15 words (M-FIRST-DOC-SENTENCE)](references/M-FIRST-DOC-SENTENCE.md)
- [Has comprehensive module documentation (M-MODULE-DOCS)](references/M-MODULE-DOCS.md)
- [Documentation has canonical sections (M-CANONICAL-DOCS)](references/M-CANONICAL-DOCS.md)
- [Mark `pub use` items with `#[doc(inline)]` (M-DOC-INLINE)](references/M-DOC-INLINE.md)

### AI

- [Design with AI use in mind (M-DESIGN-FOR-AI)](references/M-DESIGN-FOR-AI.md)
- [Items are only visible through one path (M-SINGLE-ITEM-PATH)](references/M-SINGLE-ITEM-PATH.md)
- [Avoid meta design documentation (M-NO-META-DESIGN-DOCUMENTATION)](references/M-NO-META-DESIGN-DOCUMENTATION.md)
- [Tests do not assert ground truth (M-TAUTOLOGICAL-TESTS)](references/M-TAUTOLOGICAL-TESTS.md)
- [Rust code solves Rust problems (M-RUST-SHAPED)](references/M-RUST-SHAPED.md)
