## Sora — Scope

Sora is a small, statically typed experimental language for scientific computing, with mathematical syntax, native compilation, first-class CPU–GPU execution, and straightforward library distribution. Attempting to combine the best of Rust and Julia.

### Core language and compiler

- Static type inference, generics, and numerical types.
- Functions, closures, structs, tuples, and pattern matching.
- Arrays, broadcasting, and safe memory management.
- First-class CPU–GPU execution and device-aware memory.
- Native compilation through LLVM and C interoperability.
- Modules and package infrastructure.
- Persistent REPL and Rust-quality diagnostics and editor tooling.

### Standard library

Basic mathematics, collections, array operations, reductions, I/O, and testing.

### Package ecosystem

Linear algebra, differential equations, statistics, automatic differentiation interfaces, optimization, dataframes, plotting, scientific file formats, and Python/R integration.

### Development priorities

1. Typed language fundamentals.
2. Native compilation.
3. Arrays and memory management.
4. CPU–GPU execution.
5. Generics and higher-order functions.
6. Modules, interoperability, and distribution.
7. Scientific package ecosystem.

**Design philosophy:** The development experience and static typing of Rust with mathematically oriented syntax.

### Proposed syntax

```sora
struct Orbit
    μ: f64
    r₀: Vector<f64>
    v₀: Vector<f64>
end

fn gravity(r: Vector<f64>, μ: f64) -> f64 = -μ * r / sum(r .^ 2)^1.5

fn simulate(o: Orbit, Δt: f64, n: i64)
    let r = o.r₀
    let v = o.v₀
    let path = zeros(n, 2)
    for i in 1:n
        let a = gravity(r, o.μ)
        r = r + v * Δt + 0.5 * a * Δt^2
        v = v + 0.5 * (a + gravity(r, o.μ)) * Δt
        path[i, 1] = r[1]
        path[i, 2] = r[2]
    end
    (trajectory = path, energy = 0.5 * sum(v .^ 2) - o.μ / norm(r))
end

let orbit = Orbit(μ = 1.0, r₀ = [1.0, 0.0], v₀ = [0.0, 0.8])
let result = simulate(orbit, 0.005, 2000)

plot(result.trajectory[:, 1], result.trajectory[:, 2], aspect = 1)
```



### AI usage statement

I am using AI as a tutor outside my IDE. The purpose of this project is to learn and understand how programming languages work, and hopefully build a useful scientific programming language along the way.

This does not preclude more extensive use of AI as the language matures. Rather, it reflects my belief that there is inherent value in understanding the tools we build and use.
