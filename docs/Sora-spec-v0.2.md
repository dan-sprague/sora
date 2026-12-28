# Sora — Language specification and development roadmap

**Draft 0.2 · December 23, 2026**  
**Status:** Living design document; early typed interpreter with persistent bindings implemented.  
**Supersedes:** Scientific language project, draft 0.1 (December 21, 2026), where decisions conflict.

**Sora exists to make high-performance scientific software as pleasant to develop as it is easy to distribute. Numerical libraries written in Sora should be consumable from other languages without requiring their users to learn or install Sora.**

> The language is the artifact. Understanding is the project.

## 1. Purpose and design principles

Sora is a language for writing scientific libraries, not necessarily a language everyone must adopt to use scientific libraries. A scientist using a Python package powered by Sora, without knowing Sora exists, is a successful outcome.

### Design priorities — decided

1. **Mathematical expressiveness:** make algorithms easy to write and understand.
2. **Static typing:** provide correctness guarantees and predictable performance.
3. **Interactive development:** enable rapid scientific experimentation.
4. **CPU–GPU computing:** support modern computational hardware natively.
5. **Binary distribution:** deliver scientific software independently of the Sora ecosystem.

### Background and project goals

Sora (formerly Praxis) is a modern scientific programming language inspired by Fortran's numerical orientation, Julia's mathematical expressiveness and interactive environment, and Rust's engineering discipline. Heterogeneous CPU–GPU computation is a first-class design objective.

The project has two inseparable goals: build a genuinely useful scientific language and learn programming language theory, compiler engineering, computer architecture, numerical methods, and scientific computing through its construction. The author writes the early implementation personally; AI may increasingly assist with engineering work whose principles the author understands. Recreational scientific computing in Sora itself is an important success milestone; adoption by other users is not required for educational success.

### Established objectives

- Numerical-first, concise and readable source, with scalars, arrays, structured values and generic numerical algorithms at its center.
- Static typing with inference, predictable concrete memory representations, and statically resolved calls by default.
- Native compilation and a persistent interactive environment supporting inspection, incremental development and function redefinition. Interactive and standalone execution should share core semantics.
- Safe mutation and predictable memory costs; avoid requiring a tracing garbage collector for ordinary numerical programs. The particular memory-management model is not yet chosen.
- Ergonomic heterogeneous CPU–GPU computing, with visible data movement and no silent changes in numerical precision. Automatic numerical promotion on the same device is a separate, explicitly approved feature with diagnostics.
- A development experience as pleasant as Rust's, with rust-analyzer-like editor assistance and clear static diagnostics.
- Straightforward native distribution on Linux and macOS. Initial platform priorities from draft 0.1: macOS ARM64 and Linux x86-64, then Linux ARM64; Intel macOS subject to toolchain availability.
- Native executables, C-compatible libraries and eventually Python wheels. CPU-only artifacts should not require GPU libraries; GPU artifacts may need drivers and a small runtime.
- Rust for compiler implementation. LLVM is the current intended native compilation backend. Reuse established compiler infrastructure and numerical libraries when understood and appropriate.

Multiple dispatch is **not a requirement**. Static dispatch and generic numerical programming remain goals, but the method selection and generic constraint systems are open.

## 2. Status conventions

- **Decided:** explicitly agreed language design; supersedes conflicting older drafts.
- **Goal:** desired capability or engineering outcome, not necessarily an implemented feature.
- **Provisional:** a proposed implementation or illustrative syntax, subject to evaluation.
- **Open:** not yet settled. Examples must not be interpreted as deciding these questions.

Unless stated otherwise, the examples below describe intended future Sora, not the current interpreter.

## 3. Lexical and surface syntax

### 3.1 Blocks and formatting — decided

Blocks use explicit `end` terminators. Curly braces do not delimit code blocks. Indentation is for readability rather than block structure. Exact newline, statement separator and continuation rules remain open.

### 3.2 Comments — decided

`#` introduces a single-line comment. Multiline comments and documentation conventions are open.

### 3.3 Identifiers — decided

Support Unicode identifiers for mathematics, including Greek letters and subscripted names such as `μ`, `σ`, `θ`, `Δt` and `x₀`. The permitted Unicode character classes, normalization, confusables and tooling rules are open.

### 3.4 Numbers and operators — decided

Decimal literals require digits on both sides of the decimal point: `0.5` and `5.0` are valid; `.5` and `5.` are invalid. Multiplication must be explicit: `2 * x` is valid; `2x` is not. The arithmetic interpreter currently supports binary `+`, `-`, `*`, `/`, with standard precedence and left associativity within each level. Exponentiation `^` appears in future examples but its precedence and associativity are not formally settled. Unary operators, scientific notation, literal suffixes, integer bases and digit separators require further specification.

## 4. Bindings, mutation and scope

### 4.1 Variable bindings and reassignment — decided

`let x = e` always introduces a new binding, even if the name already exists in scope. The new binding may have a different type. Bindings are mutable by default; no `mut` keyword is required.

The initializer is evaluated before the new binding takes effect. If initialization fails, the previous binding remains unchanged.

`x = e` updates an existing binding without changing its identity or static type. The expression must have the binding's type or be implicitly convertible to it. If assignment fails, the existing value remains unchanged.

```text
let x = 5        # New binding: i64
x = 10           # Updates the same binding
x = 2.5          # Error: f64 is not implicitly convertible to i64
let x = x / 2    # New binding: f64, initialized from the previous x (5.0)
x = 3            # Valid: i64 is promoted to f64 (3.0)
```

Lexical scoping and a static type for each binding remain the baseline design. Scope boundaries and compound assignment details are open. The interpreter implements the `let` and reassignment rules above; it has no nested scopes yet.

### 4.2 Data mutation — decided principle, open memory model

Reassigning a binding and mutating the data it refers to are distinct operations. Safe in-place numerical operations must be convenient.

```text
let A = [1.0, 2.0, 3.0]
A[1] = 4.0                  # Permitted, subject to type and memory safety
A = [5.0, 6.0, 7.0]         # Permitted: updates the binding (section 4.1)
```

Bounds and type validity must be enforced. Whether `let B = A` shares, copies, moves or otherwise accesses the storage is deliberately deferred. Ownership, borrows, lifetime tracking, aliasing, read-only data, resizing, struct field mutation, argument mutation and safe concurrent writes all remain open. Rust's ownership rules are an implementation/design reference, not an adopted Sora memory model.

## 5. Functions

### 5.1 Declarations and returns — decided

Functions use `fn` and `end`, with the final expression implicitly returned. A concise single-expression definition uses `=`.

```text
fn kinetic_energy(m, v)
    let v_squared = v^2
    0.5 * m * v_squared
end

fn square(x) = x^2
```

Explicit early `return`, functions ending in non-value statements, recursion rules, parameter defaults and keyword arguments remain open.

### 5.2 Type annotations — decided

Type annotations use a single colon, and return types use `->`. Annotations should generally be optional when types can be inferred.

```text
let x: f64 = 2.0

fn kinetic_energy(m: f64, v: f64) -> f64
    0.5 * m * v^2
end
```

Inference across function boundaries, generic inference, overload resolution and the circumstances requiring annotations remain open. An unannotated function does not imply dynamic typing.

### 5.3 Anonymous functions — decided syntax

Use mathematical arrow notation rather than vertical bars.

```text
let f = x -> x^2
let g = (x, y) -> sqrt(x^2 + y^2)
```

First-class functions are a desirable scientific-computing capability, supporting functions as arguments, return values and stored values. The discussion established anonymous-function syntax; the full first-class function contract, closure capture, lifetime, representation, heterogeneous collections of functions and multiline closure syntax are not yet formally agreed. Static specialization should be possible where appropriate.

## 6. Control flow

### 6.1 Conditional expressions — decided

`if` is a value-producing expression, with `else` and `end` as illustrated.

```text
let magnitude = if x >= 0
    x
else
    -x
end
```

Branch type unification, missing-else behavior, `elseif` spelling and non-value contexts remain open.

### 6.2 Iteration and ranges — decided

Julia-style `for ... in ... end`, both numerical ranges and direct collection iteration. `1:n` is an inclusive numerical range.

```text
for i in 1:n
    A[i] = sin(i)
end

for x in A
    # Process x
end
```

Strides, descending and empty ranges, iteration protocol, loop scoping, `break`, `continue`, and `while` syntax/semantics are not yet formally specified. The syntax `while condition ... end` has been illustrated but not independently approved.

### 6.3 Pattern matching — decided surface syntax

`match` is a value-producing construct. Use `pattern => expression` arms, wildcard `_`, guards with `if`, and explicit `end`.

```text
fn sign(x)
    match x
        0 => 0
        n if n > 0 => 1
        _ => -1
    end
end
```

Literal patterns, variable binding and guards are part of the intended syntax. Tuple/enum destructuring and compile-time exhaustiveness checking were proposed alongside it; detailed coverage rules, guard semantics, branch typing, multiline arms and enum declarations remain open.

## 7. Types and numerical semantics

### 7.1 Numeric type names — decided

| Category | Intended types |
|---|---|
| Floating point | `f16`, `f32`, `f64` |
| Signed integer | `i8`, `i16`, `i32`, `i64`, `i128` |
| Unsigned integer | `u8`, `u16`, `u32`, `u64`, `u128` |
| Boolean | `bool` |
| Complex | `Complex<T>`, e.g. `Complex<f64>` |

Decimal literals default to `f64` and integer literals to `i64` when no contextual type can be inferred. The interpreter follows these defaults, representing values as `i64` or `f64`. Hardware support for specific types, arbitrary precision, units, machine-sized integers and literal range checking remain open.

### 7.2 Automatic numerical promotion — decided principle

Mixed numeric arithmetic should support Julia-like automatic promotion with compiler warnings for relevant numerical risks. Exact rules and warning policy are unresolved; not every mixed-type operation necessarily warrants a warning.

```text
let x: f64 = 2.5
let n: i64 = 3
let y = x * n
```

Proposed diagnostic policy (not yet a formal rule): safe widening may be silent; potentially lossy integer-to-float promotion may warn; narrowing or potentially lossy implicit assignment may require explicit conversion. For example, `i64` values above the exact integer precision of `f64` are a reason to consider a warning. Avoid warning fatigue and avoid concealing precision changes. Integer division semantics, signed/unsigned mixing, overflow, explicit cast syntax, rounding, exceptional floating-point values and GPU promotion rules require separate decisions.

Retained numerical goals from draft 0.1: IEEE-style behavior where appropriate, no implicit fast-math, predictable floating-point semantics. FMA contraction, deterministic reductions and configurable overflow/FP modes remain open. Scientific claims require numerical validation, not only successful compilation.

### 7.3 Generic types — decided notation

Use angle brackets for generic type applications: `Vector<f64>`, `Matrix<f64>`, `Array<f64, 3>`. The names and rank parameter here are illustrative; the array type taxonomy and value parameter semantics are not settled.

Provisional declaration syntax:

```text
struct Particle<T>
    position: Vector<T>
    velocity: Vector<T>
    mass: T
end

fn square<T>(x: T) -> T
    x * x
end
```

Generic constraints, type classes/traits, specialization, generic declaration syntax, const generics and coherence are open. Do not require multiple dispatch merely because Julia uses it.

## 8. Structured values

### 8.1 Named tuples — decided

Julia-style named tuple construction with dot field access. Field names and types should be statically known.

```text
fn describe(x)
    let μ = mean(x)
    let σ = std(x)
    (mean = μ, sd = σ, n = length(x))
end

let stats = describe(data)
stats.mean
stats.sd
```

Ordinary tuples are part of the retained design. Positional and named tuple destructuring, shorthand construction, field ordering and exact type identity rules remain open.

### 8.2 Structs — decided surface syntax

Use `struct ... end`, `field: Type` declarations, named-field construction and dot access.

```text
struct Particle
    position: Vector<f64>
    velocity: Vector<f64>
    mass: f64
end

let p = Particle(
    position = [1.0, 0.0, 0.0],
    velocity = [0.0, 1.0, 0.0],
    mass = 2.0
)

let m = p.mass
```

Struct representation, layout, field mutability, constructors, methods, positional construction and ABI stability remain open.

## 9. Arrays and numerical notation

### 9.1 Indexing — decided

Ordinary arrays use one-based indexing by default. Numerical ranges written `1:n` include both endpoints. Array literals and bracket indexing follow the illustrated mathematical style. Bounds safety is a goal. Arbitrary index origins, slices and views, raw pointer indexing, GPU index spaces, array shapes, strides and memory layout remain open.

### 9.2 Broadcasting — decided syntax and distinction

Julia-style dot broadcasting distinguishes elementwise operations from ordinary mathematical operations.

```text
let x = [1.0, 2.0, 3.0]
let y = x .^ 2
let z = sin.(x)
let C = A * B       # Matrix multiplication for matrices
let D = A .* B      # Elementwise multiplication
```

Broadcast shape rules, scalar expansion, fusion, broadcast assignment, allocation, destination aliasing and GPU lowering are open. Fusion that avoids temporary arrays is an optimization goal, not a guaranteed current semantic property.

## 10. Illustrative future scientific program

The following shows the desired feel of Sora. It combines agreed syntax with still-provisional features (exponentiation, unary minus, library functions, compound assignment, array literals and numeric conversion details). It is not executable in the present interpreter.

```text
# Symplectic Euler integration of a harmonic oscillator
fn acceleration(x, k, m) = -k * x / m

fn simulate(x₀, v₀, k, m, Δt, n)
    let x = x₀
    let v = v₀

    for i in 1:n
        v += acceleration(x, k, m) * Δt
        x += v * Δt
    end

    let energy = 0.5 * m * v^2 + 0.5 * k * x^2
    (position = x, velocity = v, energy = energy)
end

let result = simulate(1.0, 0.0, 2.0, 1.0, 0.001, 1000)
```

## 11. Heterogeneous execution (retained goals and provisional roadmap)

Separate data placement (where storage lives), execution (where a kernel runs), and scheduling (when it runs). No GPU syntax or ownership model is finalized.

Three levels of control, retained from draft 0.1:

1. Scalar functions and portable indexed kernels with a compiler-checked GPU subset; the same mathematical algorithm may target CPU or GPU.
2. Array operations, map/reduce, fusion and persistent device buffers, with documented reduction precision and order.
3. Expert workgroup sizes, synchronization, shared memory, atomics, asynchronous queues and explicit dependencies.

Provisional first implementation: synchronous kernels and explicit host/device buffers/transfers. Check buffer lengths before launch and demonstrate independent indexed writes under a restricted kernel grammar. Do not claim general race detection. Initially restrict GPU kernels from heap allocation, recursion, host I/O and arbitrary closures. Add asynchronous execution only after lifetime, dependency and error semantics are understood. Unsupported GPU operations should produce clear errors rather than silently fall back to CPU or reduce precision. Unified memory does not eliminate synchronization considerations.

For sequential offload:

```text
T_gpu_total = T_upload + T_launch + T_kernel + T_download
```

Overlapping pipelines require a critical-path model. Scheduling must consider transfer bandwidth, data residency, launch overhead, arithmetic intensity, device memory, precision and contention. Measure transfer-inclusive and resident-buffer timings, transfer bytes, compile time, allocation and backend identity. Later consider opt-in automatic placement with calibrated thresholds, explanations and user overrides. No universal scheduler is assumed.

Backend investigation retained from draft 0.1: a `wgpu`/WGSL prototype targeting Metal on macOS and Vulkan on Linux may be useful for initial f32/i32/u32 experiments. Standard WGSL does not provide f64; do not silently downcast scientific workloads. Investigate f64-capable native paths, CUDA/PTX, HIP/AMDGPU, Metal-specific lowering and MLIR as workloads and available hardware justify them. These are research candidates, not commitments. LLVM is the intended CPU compiler backend; the older Cranelift-first plan is superseded as the default direction, though Cranelift and C emission can remain comparative options. Verify backend capability details against current primary documentation when implementation begins.

## 12. Compiler and interactive architecture

Current implementation:

```text
source -> lexer -> tokens -> recursive-descent parser -> AST -> evaluator -> f64
```

Intended architecture (provisional):

```text
source -> lexer -> parser -> AST -> name resolution -> type checking
                                                         |
                                                   typed core IR
                                                 /       |       \
                                       reference eval  CPU IR   GPU kernel IR
                                                         |       |
                                                       LLVM    GPU backend
                                                         |       |
                                                     JIT / AOT  runtime
```

The interpreter is the reference semantics engine, not the eventual performance path. Begin with a small typed tree or register IR; introduce basic blocks, explicit memory operations and SSA when needed. Preserve parallel structure, address spaces, access modes and index domains for GPU lowering. Avoid premature optimization.

Persistent interactive sessions, incremental compilation and function redefinition are established goals. Provisional REPL design: session-owned values, atomic definition commits; initially restrict type-layout and signature redefinitions; replace interpreter function bodies first; later invalidate/recompile JIT callers at safe boundaries or use stable indirection. Do not patch executing machine code. AOT builds should use source/module entrypoints and explicit exports, not arbitrary live session serialization. Module format, redefinition semantics and session persistence details are open.

Distribution roadmap: native object linking via platform toolchains initially; document linker/toolchain prerequisites; define C ABI layout, ownership, errors and array metadata; prototype Python ctypes bindings and later extension/wheel generation. Validate clean target machines separately, including Linux compatibility and macOS deployment targets. Cross-compilation is not assumed. Package manager, module syntax, dependency resolution and runtime size remain open.

## 13. Current implementation checkpoint — December 28, 2026

Implemented in Rust:

- Lexer producing `Vec<Token>` for numbers, identifiers, `let`, `=`, arithmetic operators and parentheses. Integer and decimal literals are distinct tokens.
- Parser for three statement forms: `let` declaration, assignment and expression. Operator precedence, left associativity and nested parentheses use mutual recursion.
- Semantic analysis that resolves names to binding IDs, assigns each expression a static type (`i64` or `f64`) and inserts explicit conversion nodes for `i64` to `f64` promotion.
- Evaluator operating on the typed expression tree.
- Persistent session holding names, types and values, used by the REPL. `let` creates a new binding; assignment updates the existing one, preserving its identity and type. A failed declaration or assignment leaves the session's bindings unchanged.
- Structured errors through `SoraError`, with readable messages and suggested fixes but no source locations.
- Unit and integration tests, including regression tests for the reassignment rules in section 4.1.

Current grammar (not the complete future language):

```ebnf
statement  = "let", identifier, "=", expression
           | identifier, "=", expression
           | expression ;
expression = term, { ("+" | "-"), term } ;
term       = primary, { ("*" | "/"), primary } ;
primary    = number | identifier | "(", expression, ")" ;
```

Each interpreter call accepts exactly one statement. The following is current behavior, not settled language design: `/` always produces `f64`, and `i64` overflow in `+`, `-` or `*` is an error.

Unary minus, exponentiation, comments, type annotations, nested scopes, functions and control flow are not yet implemented. Source spans and promotion warnings remain to be added. Do not describe this milestone as a native compiler.

### Next learning block: automated testing

Establish regression tests before extending the language. Suggested initial cases:

| Input | Expected |
|---|---|
| `2 + 3 * 4` | 14 |
| `(2 + 3) * 4` | 20 |
| `2 * (3 + (4 * 5))` | 46 |
| `8 / 4 / 2` | 1 |
| `8 - 3 - 2` | 3 |
| `2 +` | Missing primary error |
| `(2 + 3` | Missing closing parenthesis error |
| `2 + 3 4` | Reject unconsumed input |
| `2 @ 3` | Lexical error |
| `.5`, `5.`, `1.2.3` | Invalid numeric literals |
| `-2 * (3 + 4)` | Future unary-minus test; not yet supported |

Test empty input, unexpected closing parentheses and division by zero as well; decide the desired numerical behavior rather than accidentally inheriting Rust's. Introduce Rust unit tests and run them frequently. Then introduce identifiers, `let` bindings and name resolution, followed by the next required language mechanisms. Revisit structured error handling as the prototype grows.

## 14. Development milestones

Milestones are working demonstrations, not deadlines. The order is an evolving learning roadmap rather than a fixed dependency graph.

| Stage | Implementation focus | Exit demonstration |
|---|---|---|
| 0. Arithmetic interpreter | Lexer, AST, parser, evaluator | Precedence and parentheses work (initial implementation reached); regression tests, unary minus and useful diagnostics remain |
| 1. Tiny language | Identifiers, `let`, reassignment, symbol environment, types, persistent session | Define and reference variables; reject invalid reassignment and type errors according to specified promotion rules |
| 2. Control and functions | Scope, call frames, functions, branches, iteration | Factorial or Newton iteration; reject undefined names and wrong arity |
| 3. Intermediate representation | Instructions, temporaries, basic blocks, reference execution | AST/IR differential tests |
| 4. Native CPU | LLVM lowering, JIT/AOT, scalar C ABI and linker integration | Same numerical function in REPL and native executable on initial target platforms |
| 5. Numerical memory | Arrays, indexing, safe mutation, memory representation | Oscillator or heat equation; test aliasing and bounds invariants |
| 6. GPU vertical slice | Hand-written GPU kernel from Rust, then restricted typed kernel lowering | Same f32 AXPY on CPU/GPU; validate transfers, errors and timing |
| 7. Scientific core | Structured values, generic numerical functions, parallel loops, reductions | Scientifically meaningful computation with accuracy and performance comparisons |
| 8. Distribution and use | Modules, runtime, native libraries, clean installation | A scientific kernel distributed as a library or Python wheel without compiler installation |
| 9. Performance and scheduling | Profiling, fusion, data residency, asynchronous execution | Real CPU/GPU workload with accuracy and transfer-inclusive performance curves |

Retained provisional strategy: small AOT/link and GPU feasibility experiments after early milestones, without prematurely integrating a large backend into the compiler.

### Scientific application ladder

Calculator → Newton root finding → damped oscillator/ODE integration → AXPY, reductions and stencil computations → gravitational N-body computation → more demanding scientific experiments. N-body is a candidate flagship, not a commitment: the user has not selected the first recreational scientific application. Other possibilities include orbital mechanics, particle transport, adaptive meshes, population genetics and relativistic ray tracing. Evaluate algorithms at matched accuracy, with invariants and convergence checks; do not compare performance without accounting for overhead and precision.

## 15. Teaching and verification

Follow the separate Personal Tutoring Instructions. Learning precedes speed; the author writes early code manually. Teach one manageable concept at a time, ask one meaningful question, wait for the answer, and calibrate friction. When a prerequisite is missing, recurse into simpler prerequisite questions, teach missing knowledge directly, and work back to the original problem. Consolidate and assess at natural stopping points. Reduce incidental syntax and tooling friction, increase productive reasoning about algorithms and debugging. Do not mistake successful code execution for demonstrated conceptual mastery.

Use standard Rust and minimal dependencies at first. As understanding develops, AI may help with well-understood backend work, tests, CI, wrappers and documentation; require reviewable changes, invariants, positive and negative tests, and reproducible results.

Validation practices retained from draft 0.1: parser and type-rejection tests, interpreter/compiled differential tests, randomized inputs, failure injection and cross-target numerical comparisons with appropriate tolerances. For scientific algorithms use reference implementations, invariants, convergence and error-versus-time comparisons. For performance record compilation latency, warm execution, allocations, CPU threads, GPU transfer-inclusive and resident-buffer time, hardware and precision.

### Reading sequence (resource candidates)

Consult primary sources as technical complexity grows; verify version-dependent facts at implementation time. No assigned reading is necessary to finish the current interpreter block.

- Robert Nystrom, *Crafting Interpreters* — https://craftinginterpreters.com/
- *The Rust Programming Language* — https://doc.rust-lang.org/book/
- Benjamin Pierce, *Types and Programming Languages*; Cooper and Torczon, *Engineering a Compiler*.
- Cornell CS 6120 and Bril — https://www.cs.cornell.edu/courses/cs6120/2025fa/ and https://capra.cs.cornell.edu/bril/
- LLVM language reference and tutorials — https://llvm.org/docs/LangRef.html and https://llvm.org/docs/tutorial/
- Cranelift, as a comparative backend — https://cranelift.dev/
- GPU programming and compiler design — https://docs.rs/wgpu/latest/wgpu/ ; https://www.w3.org/TR/WGSL/ ; https://futhark-book.readthedocs.io/ ; https://mlir.llvm.org/docs/Dialects/GPU/

## 16. Open questions and experiments

| Area | Questions requiring future decisions or experiments |
|---|---|
| Syntax | Newlines/separators; unary and power precedence; explicit returns; while/break/continue; comment and documentation forms; Unicode normalization |
| Type system | Inference across functions; constraints, polymorphism and method resolution; casts; numeric promotion/warning matrix; exhaustive match rules |
| Memory | Ownership and aliasing; borrowing/lifetimes or alternatives; shared structures; data and field mutability; parallel writes; no mandatory tracing GC |
| Arrays | Layout (row/column-major or explicit), shapes, strides, views, resizing, GPU index space, broadcast and fusion semantics |
| Numerical behavior | Division, overflow, floating-point modes, FMA, reproducibility, mixed precision, hardware-specific support |
| Functions | First-class function contract, closure capture and representation, recursion, redefinition, generic specialization |
| Runtime | Error model, source diagnostics, stack/call representation, session persistence and recompilation |
| Backends | Can common IR preserve CPU efficiency and GPU structure? Is WGSL sufficient for early experiments? Which f64 GPU path? What are LLVM integration costs? |
| Distribution | ABI, package management, module format, dependencies/drivers, clean installation, separate CPU-only artifacts |
| Performance | Matched-accuracy comparisons with optimized Rust/Julia/C; transfer overhead; scheduling policies; allocation and compilation costs |

A complete numerical ecosystem, sophisticated memory safety and production heterogeneous scheduling are long-term engineering challenges. A small statically typed language with a REPL, native compilation, portable GPU kernels and a distributable scientific library is a credible prototype goal.

## 17. Revision record

Draft 0.2 incorporates December 22–23 decisions and the arithmetic-interpreter milestone. It supersedes draft 0.1's undecided name, brace blocks, `var`, zero-based ordinary array indexing, half-open default range notation, explicit-only numeric conversions and Cranelift-first CPU plan. Earlier move/borrow semantics are retained only as a candidate, not adopted. Multiple dispatch is optional rather than a design requirement. Previously proposed GPU syntax is intentionally not carried forward as settled syntax because its delimiters, indexing and ownership notation conflict with newer choices. Unaffected objectives, experimental questions and roadmap elements are retained above, with provisional items identified.

December 28, 2026: bindings are mutable by default, replacing immutable-by-default bindings and `let mut`. Shadowing, initialization and reassignment semantics are decided (section 4.1). Section 7.1 now reflects the typed interpreter's `i64` and `f64` values. Reassignment is now implemented, and the implementation checkpoint (section 13) has been updated to match the typed interpreter. Section 1 now defines Sora's primary purpose as writing scientific libraries that users of other languages can consume, and adds the design priorities.

Update this file whenever the author explicitly agrees to new decisions. Preserve unaffected decisions and distinguish design intentions from features actually implemented. When conversation and specification conflict, identify the conflict; explicit newer decisions supersede older ones.
