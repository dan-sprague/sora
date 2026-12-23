# Sora — language specification and learning roadmap

**Draft 0.3 · 21 December 2026 · Sora (working name)**

Status: exploratory specification, not an implemented language. The choice of LLVM as the primary native compiler backend is an established project decision. Other implementation choices, syntax and performance objectives remain provisional unless explicitly identified as requirements. Revise the design as experiments expose its costs.

### Changes since v0.2

- Adopt provisional `fn`/`end` block syntax, with formatting-only indentation, instead of curly braces.
- Adopt first-class named tuples as immutable, statically typed anonymous product types. Introduce them after positional tuples and before named structs.
- Add scientific examples, proposed tuple semantics, implementation milestones and acceptance tests. Keep shorthand construction, update syntax and deeper type-system details provisional.
- Retain LLVM as the primary native backend and all existing CPU/GPU, distribution, numerical correctness and learning objectives.

### Changes introduced in v0.2

- Adopt LLVM as the primary native backend for both interactive and standalone compilation; remove the planned Cranelift-to-LLVM transition.
- Make numerical correctness and compiler transparency explicit design objectives.
- Clarify the teaching approach: strong initial guidance, manually typed implementation code, progressive independence, and AI assistance proportional to understanding.
- Clarify the distinction between language design requirements, implementation proposals, and research questions.
- Preserve the calculator as the first milestone; no LLVM or GPU dependency is needed to begin.

## 1. Purpose

A modern spiritual descendant of Fortran: an interactive, statically typed numerical language that makes heterogeneous CPU/GPU computing approachable and native distribution routine. It should serve people who want to understand both the mathematics and the machine.

The language is the artifact. Understanding is the project. Building Sora is a means of acquiring knowledge of Rust, programming language theory, compiler engineering, numerical methods and computer architecture. AI makes an undertaking that might otherwise never have been attempted accessible; its educational value is measured against that realistic alternative as well as against unaided learning. The aim is not to maximize difficulty, but to maximize understanding and enjoyment. AI may explain, demonstrate, review and eventually implement well-understood subsystems; the author writes the early compiler personally. No adoption target is required for the learning project to succeed.

Sora is not an argument that everyone should use a particular language. It is an attempt to combine the joy of interactive mathematical discovery with the satisfaction of understanding the machine and producing a reliable, distributable artifact. Preserving the ability of people to reconstruct, question, and extend technical knowledge is part of the motivation. It need not come at the expense of using mature abstractions or useful AI assistance.

### Non-negotiable goals

- Mathematical, concise source; numerical scalars, arrays, and structured values are central.
- Static typing with inference; concrete representations and statically resolved calls by default.
- A persistent REPL that allows inspection of results and revision of functions.
- The same core semantics for interactive and standalone compilation.
- Explicit, ergonomic CPU/GPU placement; visible data movement, no silent precision changes.
- Safe mutation and predictable memory costs, with no mandatory tracing garbage collector.
- Native macOS ARM64 and Linux x86-64 from the earliest executable milestone. Linux ARM64 next; Intel macOS subject to toolchain availability.
- Native executables, C-compatible libraries, and eventually Python wheels. GPU artifacts may need vendor drivers and a small runtime; CPU-only artifacts must not depend on GPU libraries.
- Compiler implementation in Rust; LLVM is the primary native compilation infrastructure. Existing backend and numerical libraries are welcome; writing a production optimizer, GPU driver, or BLAS is not the objective.
- Numerical correctness: explicit precision and documented arithmetic semantics; no silent weakening of guarantees for optimization or portability.

### Additional design objectives (proposed in v0.2)

- Compiler transparency: expose types, memory representation, allocations, dispatch, intermediate representations and optimization decisions, distinguishing compiler-proven facts from estimates.
- A coherent numerical standard library: start with elementary functions, then arrays, linear algebra, random numbers and selected numerical methods. Reuse tested libraries where suitable; optimization, integration and statistical distributions can grow with actual workloads.
- A satisfying path from exploration to construction: short interactive feedback cycles, rigorous release builds, clear diagnostics, and ordinary native artifacts.

The defining technical objective is that the same scientific source can be explored interactively, validated, optimized and compiled for appropriate hardware without obligatory reimplementation in another language.

## 2. Proposed language semantics

| Area | Initial design | Deferred / unresolved |
|---|---|---|
| Scalars | bool, i32, i64, f32, f64; explicit numeric conversions, consistent overflow rules | Complex, arbitrary precision, unit types |
| Variables | Lexical scope, immutable `let`, explicit `var`; one static type per binding | Destructuring, richer patterns |
| Functions | Explicit parameter and return types initially; local inference | Generic type inference, closures, static multiple dispatch |
| Arrays | Owned contiguous rank-1 buffers first; bounds-checked indexing; zero-based, half-open ranges | Rank-N arrays, views, striding, row/column-major choices |
| Fixed-size values | Positional tuples, then named tuples, then structs; fixed-size numerical vectors after scalar core | User-defined layout/ABI, const generics |
| Memory | Move owned buffers; shared immutable borrows, exclusive mutable borrows; initially non-escaping and lexical | Full lifetime inference, recursive/shared structures, safe parallel views |
| Numerical behavior | Default CPU scientific float literals f64; explicit f32 suffix; IEEE-style semantics, no implicit fast-math | FMA policy, deterministic reductions, configurable overflow/FP modes |
| Dispatch | Named direct functions first; closed-world static overload selection later; reject ambiguous calls | Runtime polymorphism explicitly opted into, cross-module generic coherence |
| Errors | Source-spanned compiler diagnostics; bounds checks; explicit error reporting | Exceptions, Result types and FFI error protocol |
| REPL | Statically typed values retained between submissions; atomic definition commits | Live struct migration; dynamic loading and persistent session files |
| GPU | Explicit independent indexed kernels; common scalar subset and explicit device buffers | Reductions, fusion, workgroups, streams, adaptive scheduling |

### Surface syntax (provisionally adopted in v0.3)

- `fn` introduces functions; `end` terminates functions, conditionals, loops, structs and parallel blocks. Indentation aids readability but does not determine block structure. The formatter should enforce consistent indentation.
- `let` introduces immutable bindings; `var` introduces mutable bindings. Explicit `mut` parameters or borrows express mutation; their exact grammar and ownership rules remain open.
- The final expression of a function is its implicit return value; explicit early `return` remains useful. Exact statement/expression rules, including newline handling and block result typing, must be specified before implementation.
- Square brackets are used for indexing and generic type parameters. The exact disambiguation grammar remains open.
- Unicode mathematical identifiers are a desired feature, including Greek letters and subscripted names. Specify normalization and permitted code points later; begin with an ASCII lexer. Mathematical superscripts, juxtaposition and implicit multiplication are not yet defined operators.
- Zero-based indexing, half-open ranges, and Rust-like scalar names remain provisional. Avoid syntax that looks like Julia but has silently different semantics.

These are surface-design decisions, not changes to the calculator grammar. Revisit details before the grammar stabilizes.

Illustrative future source (not executable today):

```text
fn acceleration(x: f64, v: f64, k: f64, gamma: f64) -> f64
    -k*x - gamma*v
end

fn energy(m: f64, v: Vec[f64, 3]) -> f64
    0.5*m*dot(v, v)
end
```

Start with a deliberately narrower grammar:

```ebnf
expression = term, { ("+" | "-"), term } ;
term       = unary, { ("*" | "/"), unary } ;
unary      = "-", unary | primary ;
primary    = number | "(", expression, ")" ;
```

No exponentiation initially. Specify associativity, literal grammar and errors in tests rather than letting host-language behavior define them accidentally.

### Named tuples (core language feature)

Named tuples are lightweight immutable aggregates for scientific parameters, simulation state, diagnostic results and multiple return values. They do not require a formal struct declaration. Field names and field types are known statically; accessing a field should not require runtime string lookup.

```text
let params = (mass = 1.0, gamma = 0.2, k = 4.0)

fn oscillator(u, t, p)
    let (x, v) = u
    [v, -(p.gamma*v + p.k*x)/p.mass]
end

fn summarize(x)
    let μ = mean(x)
    let σ = std(x)
    (mean = μ, sd = σ, variance = σ*σ)
end

let result = summarize(data)
let variance = result.variance
```

The examples assume later generic inference, numerical libraries and Unicode support. They are not executable in the calculator.

| Aspect | Proposed semantics |
|---|---|
| Type identity | Structural product type, provisionally distinguished by ordered field names and their types. No nominal declaration needed. |
| Construction | `(mass = 1.0, gamma = 0.2)`; infer field types and reject duplicate names. The exact singleton/empty tuple grammar is open. |
| Access | `params.mass`; reject unknown field names statically. Positional destructuring is intended; exact rules remain provisional. |
| Mutability | Fields cannot be reassigned. Immutability of the aggregate does not imply deep immutability of referenced or owned buffers. Existing ownership and borrow rules apply to its contents. |
| Representation | Concrete aggregate of constituent representations; target-dependent alignment and padding. Names can be compile-time metadata rather than runtime payload. No inherent heap allocation for the aggregate itself; allocation depends on its fields, escapes and implementation. |
| Specialization | Generic code can specialize on field names and types; control specialization growth and consider structural constraints later. |
| GPU | Eligible only when fields and operations meet device representation and kernel restrictions; do not assume CPU and GPU ABI layouts coincide. |
| FFI | Internal structural layout is not a stable C ABI; exported aggregates require a documented compatible representation or wrappers. |

Desired later conveniences (syntax sketches, not commitments):

```text
let stats = (; μ, σ)               // shorthand from existing bindings
let p2 = (params..., gamma = 0.5)  // functional update; original unchanged
```

Define field ordering, replacement versus duplicate-name behavior, ownership of spread fields, and the distinction between named arguments and named tuple construction before implementing these conveniences. Start with positional tuples and destructuring, then named tuple literals and field access, then nominal structs. Use ordinary aggregate lowering in the typed IR and LLVM when native compilation reaches these types. Do not introduce a dynamic dictionary or runtime property lookup solely to implement named tuples.

Acceptance examples for the aggregate milestone: construct a tuple with mixed scalar types; read a named field; pass it to a function and return it; destructure in declaration order; reject unknown or duplicate fields and field reassignment; compare interpreter and native results; inspect representation and allocation behavior. GPU aggregate support is a separate target capability test.

### Numerical correctness

Define semantics before lowering operations to LLVM. In particular:

- Specify numeric promotion, conversions, integer overflow, division by zero, NaNs, infinities and signed zero. Start with a documented, restricted model; do not inherit LLVM or Rust behavior accidentally.
- No implicit fast-math, reassociation, or precision reduction. Any relaxed arithmetic mode must be explicit and testable. Specify contraction/FMA and subnormal handling before promising cross-target equivalence.
- Parallel reductions may use a different evaluation order from sequential sums. Document the permitted order and provide a deterministic option when implemented. Deterministic does not necessarily mean bitwise-identical across devices.
- Treat precision and supported operations as device capabilities. Make mixed-precision algorithms explicit; a request for f64 must not become f32 silently.
- Memory and type safety are not guarantees of scientific correctness. Verify mathematical invariants, numerical convergence, conditioning, and error bounds where appropriate.

These are design requirements or proposed policies, not claims of implemented guarantees. Detailed rounding, overflow, reproducibility and fast-math policies remain open until we can reason about and test them.

## 3. Heterogeneous execution model

The language should make hardware placement easy without concealing it. Separate placement (where data lives), execution (where a kernel runs), and scheduling (when it runs).

```text
// Future design sketch, using zero-based half-open ranges.
fn gaussian(x: f32) -> f32
    exp(-0.5f32*x*x)
end

fn transform(dev: Device, x: &Buffer[f32, dev], y: &mut Buffer[f32, dev])
    parallel(dev) for i in 0..len(x)
        y[i] = gaussian(x[i])
    end
end

let x = linspace(-5.0f32, 5.0f32, 1_000_000)
let dx = upload(gpu, &x)
var dy = device_buffer(gpu, f32, len(x))
transform(gpu, &dx, &mut dy)
let y = download(&dy)
```

The dependent-looking buffer syntax is aspirational: first implement distinct host/device buffer types and a shared typed kernel body. Check the buffer lengths before launch. Independent writes to `y[i]` can be proved for a restricted kernel grammar. Do not claim general automatic race detection.

Three levels of control:

1. Scalar functions and portable indexed kernels. Same algorithm on CPU/GPU; GPU compiler checks its supported subset.
2. Array operations, map/reduce, fusion, persistent device buffers; reductions document precision and order.
3. Expert control: workgroup sizes, synchronization, shared memory, atomics, async queues, explicit dependencies.

Start with synchronous semantics. Add async events only after buffer lifetime, dependency and error behavior are understood. Host-device transfers are explicit in v1; unified memory is an implementation capability, not permission to hide synchronization. Unsupported GPU operations give clear errors; CPU fallback or precision conversion requires an explicit user policy. A host-only operation cannot accidentally run inside a GPU kernel. No heap allocation, recursion, host I/O or arbitrary closures inside first-generation GPU kernels.

### CPU/GPU balancing

A scheduler must consider launch overhead, bytes transferred, bandwidth, resident data, arithmetic intensity, device memory, precision, and contention. For a simple sequential offload:

```
T_gpu_total = T_upload + T_launch + T_kernel + T_download
```

Overlapped pipelines need a dependency/critical-path model, not that sum. Make placement measurable first: report transfer bytes, time including transfers, kernel time, compilation time, memory allocations, and backend identity. Later allow `auto` as an explicit scheduling option, using calibrated workload thresholds and data residency; explain decisions and allow overrides. Never promise a universally optimal scheduler.

### Backends

- **Primary native backend (decided): LLVM.** Use LLVM IR for CPU optimization, native machine-code generation and object emission. Target LLVM ORC for interactive JIT compilation. Choose a supported LLVM version and Rust integration (`inkwell`, `llvm-sys`, or a small bridge to LLVM) after an isolated feasibility experiment; do not commit to a binding before verifying JIT and AOT support.
- **Portable GPU prototype (provisional):** Rust `wgpu` with WGSL output. Metal on macOS and Vulkan on Linux, with available hardware/drivers. Start f32/i32/u32. Standard WGSL does not support f64; native Vulkan-specific extensions are not portable to Metal. Do not silently downcast scientific computations. CPU f64 and explicit mixed precision remain essential.
- **Native GPU paths (investigate):** LLVM NVPTX for NVIDIA and AMDGPU for AMD, depending on actual workloads and hardware. LLVM can generate target code but does not itself provide device allocation, launch, driver integration or scheduling. A Metal-compatible shader/toolchain path remains necessary on macOS; LLVM alone is not a portable Metal solution.
- **MLIR (deferred):** evaluate only once the typed numerical IR, array optimizations or GPU lowering requirements justify its integration cost. No commitment to every GPU backend.

LLVM is the chosen native code generator, not a requirement that every GPU kernel or higher-level abstraction be represented directly in LLVM IR. Preserve GPU execution structure until the appropriate target-specific lowering. The order of GPU backend development is still open.

## 4. Compiler architecture

```
source -> lexer -> parser -> AST -> name resolution -> type checking
                                      |
                                      v
                               typed Sora IR
                         /            |             \
                interpreter        LLVM IR       GPU kernel IR
                (reference)       /       \        /         \
                              ORC JIT   object   WGSL/MSL   LLVM IR*
                                 |         |        |          |
                                REPL    linker    device    NVPTX/AMDGPU*
                                           |      runtime      runtime*
                                    native artifact

* Future native GPU paths, not committed implementations.
```

The first interpreter is a reference semantics engine, not the final performance path. Start with a small typed tree or register IR. Introduce control-flow blocks, explicit memory operations and SSA once functions/branches/loops require them. Do not build an optimizing compiler before a correct compiler. For GPUs, preserve index domains, address spaces, buffer access modes and parallel structure until backend lowering.

### LLVM integration plan

1. Learn what IR, basic blocks, SSA values, calling conventions and target data layouts mean using small programs we understand.
2. Run an isolated experiment: construct a scalar LLVM IR function, verify it, emit a native object and link it with the platform toolchain. Execute the same function via ORC JIT before integrating the backend.
3. Lower the typed Sora IR to LLVM IR. Keep language type checking, ownership analysis, specialization and scientific semantics in Sora; LLVM is not a substitute for them.
4. Use a low-latency optimization policy in interactive sessions and a more aggressive policy for release builds, preserving the same specified semantics. Measure compile time separately from execution time. O3 does not imply permission to enable fast-math.
5. Inspect LLVM IR and assembly, compare interpreter and native results, and learn how aliasing, bounds checks, vectorization and memory layout affect generated code.

Pin the LLVM/toolchain and Rust binding versions once selected. Document reproducible builds on macOS ARM64 and Linux x86-64 and test both in CI when native compilation is introduced. LLVM is a compiler build dependency; ordinary AOT CPU artifacts should not need LLVM installed or linked in at runtime. JIT-capable tools and applications are a separate case.

### Compiler transparency (proposed)

Introduce inspection capabilities as the compiler acquires the underlying facts, rather than build a separate reporting subsystem prematurely. The initial AST dump and later typed IR dump are already useful teaching tools. Future commands might include:

```text
sora inspect --tokens example.px
sora inspect --ast example.px
sora inspect --types example.px
sora inspect --ir example.px
sora inspect --llvm example.px
sora inspect --asm example.px
sora explain example.px
```

Command syntax is illustrative. Eventually report concrete value layouts, known allocations, static call resolution, GPU eligibility and required capabilities, and optimization remarks. Report actual vectorization or its absence separately from theoretical eligibility; distinguish proven absence of allocation from an unverified estimate. Expose transfer and scheduling decisions when those subsystems exist.

REPL: retain values in session-owned storage. Initially disallow type layout redefinitions and redefinitions with different signatures. For function body redefinition, start with interpreter replacement; later invalidate/recompile affected JIT callers at quiescent boundaries or use a stable indirection. Do not patch machine code in flight. Closed-world AOT builds from source/module entrypoints, with explicit exports; they do not serialize arbitrary live REPL state.

Distribution: native objects link through platform `cc`/clang initially; document Xcode Command Line Tools and Linux linker/toolchain prerequisites. Use C ABI exports with defined layout, ownership, error handling and array metadata. Prototype ctypes bindings; later generate Python extension/wheel metadata and use maturin or standard Python tooling where appropriate. Validate on clean target machines; manylinux and macOS deployment targets matter. Test Linux and macOS separately; cross-compilation is not assumed.

## 5. Learning and implementation milestones

Use milestone exit tests, not calendar promises. Do not jump to later features before understanding earlier ones.

| Milestone | What the author builds | Exit demonstration |
|---|---|---|
| 0. Calculator | Rust lexer, recursive-descent parser, AST, evaluator | Correct precedence, parentheses, unary minus; useful error spans |
| 1. Tiny language | Persistent REPL, names, `let`/`var`, typed AST, arithmetic | Define x, reference it later, reject mixed types and invalid assignments |
| 2. Control and functions | Static scopes, call frames, functions, branches, loops | Factorial, Newton iteration; reject wrong arity and undefined names |
| 3. Intermediate representation | Explicit instructions, temporaries, basic blocks; reference execution | AST vs IR differential tests for numerical programs |
| 4. Native CPU | LLVM IR lowering, verification, ORC JIT, optimization policies, scalar C-ABI object export and linking | Same scalar function interpreted, JIT-compiled and AOT-compiled on Mac ARM64/Linux x86-64; inspect IR/assembly and compare results |
| 5. Numerical memory | Owned rank-1 buffers, indexing, lexical borrowing and bounds checks; simple vector operations | Damped oscillator or heat equation; aliasing/bounds failures are explicit |
| 6. GPU vertical slice | Hand-written portable kernel from Rust first (WGSL is the candidate); then lower a restricted typed kernel IR and integrate device buffers | Same f32 AXPY kernel on CPU and GPU, Mac/Linux where hardware available; error, capability and transfer-inclusive timing tests |
| 7. Scientific core | Positional tuples, named tuples, then structs and fixed-size vectors; static generics and overloads, parallel CPU loops, device reductions | Named-tuple parameter/result round trips and static error tests; N-body forces and numerical convergence; compare CPU/GPU results and timings |
| 8. Distribution and use | Module format, small runtime, clean installation, C ABI and wheel generation | Standalone scientific kernel installed from a wheel on a clean machine without the language compiler |
| 9. Performance and scheduling | Profiling, LLVM optimization, transfer residency, fusion, async, evaluate additional GPU paths | Real CPU/GPU workload, performance curves with overhead and accuracy reported |

Run tiny LLVM/ORC/AOT and GPU feasibility spikes early (after milestone 1 or 2) without integrating them into the compiler. Confirm the toolchain can be built on both target platforms, including Apple Silicon, and that a CPU-only object can link without shipping LLVM or a GPU runtime. This reduces the risk of architectural choices that undermine the major goals. Avoid building a full GPU scheduler before the first kernel runs.

### Criteria for a serious prototype

The eventual acceptance demonstration is a scientifically meaningful simulation developed interactively in Sora, inspected and validated, run on CPU and GPU where supported, then compiled into a standalone executable and distributed as a Python package without rewriting its core algorithm. N-body gravity remains the initial flagship candidate; particle transport and relativistic ray tracing are later candidates. Compare performance at matched accuracy against competent implementations in established languages. A Mandelbrot or AXPY demo is a milestone, not proof of a competitive language.

Success has three levels: a learning compiler that demonstrates the fundamentals; a serious prototype with static types, useful numerical arrays, JIT/AOT and GPU execution; and a mature language with robust ownership, optimized heterogeneous scheduling and a large scientific ecosystem. The first two are the project's targets; the third is a much larger undertaking, not a promised deliverable.

### First scientific ladder

- Calculator: expressions and numerical rounding.
- Newton root finding: functions and control flow.
- Damped harmonic oscillator: arrays, integration and plotting through external output.
- AXPY, reduction and stencil: memory bandwidth, launch latency and crossover points.
- Softened gravitational N-body: arithmetic intensity, many independent computations, energy diagnostics and device residency. Begin direct O(N^2), then compare tiled GPU kernel and hierarchical CPU approximation at matched accuracy. This is the initial flagship, not an assertion that the naive solver is optimal.
- Later: particle transport and relativistic ray tracing; these test divergent control flow, adaptive stepping, structured geometry and precision requirements.

## 6. First exercise: write the tokenizer yourself

Lesson 001 — The Calculator. Create a fresh Cargo binary project (`cargo new sora --bin`), enter it (`cd sora`), and run `cargo run`. The immediate first step is to reach `Hello, world!` in `src/main.rs`. Introduce `src/lexer.rs`, `src/parser.rs`, `src/ast.rs` and `src/eval.rs` only when each becomes useful. No external crates until the calculator works.

This section describes the milestone, not a single assignment. During lessons, work on one small action at a time, with the tutor providing exact code to type manually when unfamiliar syntax or concepts would otherwise block progress.

First task: decide how to represent the tokens and their source spans, then implement a function accepting `&str` and producing a sequence of tokens or an error. Byte offsets are sufficient for the initial ASCII grammar. Treat unary minus as a separate token rather than part of a number. Skip whitespace, reject unknown characters and malformed numeric literals, and terminate with an EOF marker.

Input: `2.0 + 3.0 * (4.0 - 1.0)`

Expected token categories: `Number Plus Number Star LParen Number Minus Number RParen Eof`.

After tokenization, design the recursive AST. A binary expression contains an operator, a left expression and a right expression. In Rust, recursive values need an indirection (e.g. Box) or arena indices. Think through why before implementing it. Only then write the parser and evaluator.

Acceptance cases:

| Input | Expected |
|---|---|
| `2 + 3 * 4` | 14 |
| `(2 + 3) * 4` | 20 |
| `8 / 2 / 2` | 2 |
| `-2 * (3 + 4)` | -14 |
| `2 +` | source-spanned syntax error |
| `2 @ 3` | source-spanned lexical error |
| `2 3` | reject trailing input |

Milestone 0 may evaluate all numbers as f64. Document that this is a bootstrap evaluator, not the final static numeric literal semantics. Decide and test the IEEE division-by-zero behavior. No GPU, LLVM, macros or generics yet.

## 7. AI collaboration and verification

Early milestones: AI acts as tutor and reviewer. The author types essentially every line of implementation code manually (never copy-paste implementation snippets). Use strong hand-holding and direct instruction initially: exact small code examples, explanations of Rust syntax, frequent compilation and investigation of errors. Introduce one unfamiliar concept or actionable task at a time. Socratic questions are appropriate when the author has enough knowledge to reason toward an answer; teach directly when they do not. Transition gradually from worked examples to hints and independent design. Do not generate entire subsystems on the author's behalf unless explicitly requested.

Do not confuse understanding with unnecessary struggle. AI may remove incidental friction while preserving the reasoning and experimentation that build knowledge. Ask the author to predict behavior, explain representations, diagnose failures, and reconstruct or modify an algorithm independently when appropriate. Writing code by hand is a learning technique, not a permanent restriction.

End substantial sessions with a concise record of concepts learned, working code and tests, unresolved questions, and the next small step. Track progress by demonstrated understanding and milestone exit tests, not lines of code or deadlines.

Later: delegate repetitive backend lowering, CI, wrapper generation and expanded tests after you understand the contracts. Require a small reviewable diff, explanation of invariants, positive and negative tests, and reproducible results. The author owns the design and validates all scientific algorithms.

Compiler validation: parser tests, type-rejection tests, interpreter-vs-compiled differential tests, cross-target numeric comparisons with appropriate tolerances, randomized test cases and failure injection. Scientific validation: reference implementations, invariants, convergence, and error-vs-time comparisons. Performance validation: cold compile, warm execution, allocations, CPU thread count, GPU transfer-inclusive wall time, resident-buffer time, precision and hardware details. Never infer performance from code appearance.

## 8. Reading in sequence

1. Robert Nystrom, *Crafting Interpreters*: scanning, representing code, parsing expressions, evaluating expressions. Implement the concepts in Rust instead of copying Java.
   https://craftinginterpreters.com/
2. The Rust Book: enums, pattern matching, ownership, boxes, error handling, lifetimes as needed.
   https://doc.rust-lang.org/book/
3. Cornell CS 6120 and Bril: IR, basic blocks, dataflow, SSA, optimizations.
   https://www.cs.cornell.edu/courses/cs6120/2025fa/ and https://capra.cs.cornell.edu/bril/
4. LLVM: Kaleidoscope tutorial (frontend through JIT and object emission), language reference, ORC JIT documentation. Learn the concepts before choosing Rust bindings; adapt examples rather than copying an implementation.
   https://llvm.org/docs/tutorial/ ; https://llvm.org/docs/LangRef.html ; https://llvm.org/docs/ORCv2.html
5. GPU programming: wgpu, WGSL, then Futhark's parallel programming book and compiler design.
   https://docs.rs/wgpu/latest/wgpu/ ; https://www.w3.org/TR/WGSL/ ; https://futhark-book.readthedocs.io/
6. Later: LLVM NVPTX and AMDGPU usage guides, Metal shader/toolchain documentation, and MLIR GPU dialect if needed.
   https://llvm.org/docs/NVPTXUsage.html ; https://llvm.org/docs/AMDGPUUsage.html ; https://developer.apple.com/metal/ ; https://mlir.llvm.org/docs/Dialects/GPU/

## 9. Decisions requiring experiments

- Can the same kernel IR preserve both CPU efficiency and GPU structure without growing into a second language?
- Is the portable WGSL subset sufficient for meaningful initial science? What f64 path is required for real workloads?
- How should named-tuple type identity, ordering, structural constraints, spread/update semantics and ownership interact with generic inference and specialization?
- What are the precise newline, implicit return, Unicode identifier and square-bracket disambiguation rules for the adopted surface syntax?
- How much should type inference generalize automatically? What are the overload/ambiguity rules?
- Are lexical borrows sufficient for real arrays and structured simulations? What safe sharing mechanism is needed?
- Should multi-dimensional arrays use column-major, row-major or explicit layouts? How are strides represented and passed across ABI boundaries?
- How expensive is incremental compilation and redefinition? What is the minimum required runtime?
- Does the resulting implementation approach optimized Rust/Julia/C at matched accuracy? What LLVM passes, aliasing information and higher-level array transformations are required?
- Which LLVM version and Rust integration provide reliable ORC JIT and object emission on macOS ARM64 and Linux x86-64? What is the cost of building/distributing the compiler itself?
- Which CPU/GPU arithmetic semantics should be strict defaults? How should overflow, FMA, deterministic reductions and explicitly relaxed arithmetic work?
- Which compiler inspection outputs can be established by static analysis, and which need runtime profiling?
- Which numerical primitives belong in the core language, standard library or external libraries?
- What dependencies and drivers are necessary for clean distribution? Can CPU-only and GPU-enabled artifacts remain separate?

A language with a complete numerical ecosystem, a production-grade ownership system, high-performance heterogeneous scheduling and multiple mature backends is a long-term, multi-person-scale undertaking. A small statically typed language with a REPL, native CPU compilation, portable GPU kernels, and a distributable scientific library is a credible learning and prototype target. Neither is implemented yet.


## 10. Decision log and immediate next action

| Status | Decision |
|---|---|
| Established | Scientific/numerical focus; learning by doing; Rust implementation; Linux and macOS support; CPU/GPU as a first-class design goal; straightforward native distribution. |
| Established (v0.2) | LLVM is the primary native compilation backend. No preliminary Cranelift backend. |
| Adopted provisionally (v0.3) | `fn`/`end` blocks; nonsemantic indentation; `let`/`var`; square-bracket indexing and type parameters; Unicode identifiers; implicit final-expression returns. |
| Established goal (v0.3) | First-class statically typed named tuples; implement after positional tuples and before structs. Detailed semantics and shorthand remain provisional. |
| Proposed | ORC JIT integration, portable WGSL/wgpu prototype, custom typed Sora IR, static overloads, lexical borrows, zero-based arrays, compiler inspection tools, initial numerical standard library. |
| Open | Detailed grammar and named-tuple semantics, ownership model, array layouts, type inference and dispatch rules, numeric policies, Rust–LLVM bindings, GPU backend order, scheduling, packaging implementation. |

**Current milestone:** 0 — Calculator. Lesson 001 has been introduced; completing the Cargo hello-world step has not yet been confirmed. The next action is to create/run the Rust project if not already done, then begin the lexer with guided instruction. There is no reason to install LLVM, GPU tooling or external crates for this lesson.

Guiding philosophy: “What I cannot create, I do not understand.” — Richard Feynman.
