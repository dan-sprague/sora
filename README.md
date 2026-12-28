## Sora

Sora is a small, statically typed experimental language for writing high-performance scientific libraries that can be easily distributed and consumed from other programming languages.

Its goal is to combine the mathematical expressiveness and interactivity of Julia with the engineering discipline, static typing, and native binary distribution of Rust, alongside first-class CPU–GPU computing.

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

Linear algebra, differential equations, statistics, automatic differentiation, optimization, dataframes, plotting, scientific file formats, and Python/R integration.

### Development priorities

1. Typed language fundamentals.
2. Native compilation.
3. Arrays and memory management.
4. CPU–GPU execution.
5. Generics and higher-order functions.
6. Modules, interoperability, and distribution.
7. Scientific package ecosystem.

### Proposed syntax

Implement an orbital simulation in `orbit.sora`:

```sora
struct Orbit
    μ: f64
    r₀: Vector<f64>
    v₀: Vector<f64>
end

fn gravity(r: Vector<f64>, μ: f64) -> Vector<f64>
    -μ * r / norm(r)^3
end

fn simulate(o: Orbit, Δt: f64, n: i64) -> (trajectory: Matrix<f64>, energy: f64)
    let r = o.r₀
    let v = o.v₀
    let path = zeros(n, 2)

    for i in 0:(n - 1)
        let a = gravity(r, o.μ)
        r = r + v * Δt + 0.5 * a * Δt^2
        v = v + 0.5 * (a + gravity(r, o.μ)) * Δt
        path[i, 0] = r[0]
        path[i, 1] = r[1]
    end

    (trajectory = path, energy = 0.5 * sum(v .^ 2) - o.μ / norm(r))
end
```

**Explore interactively**

```sora
let orbit = Orbit(μ = 1.0, r₀ = [1.0, 0.0], v₀ = [0.0, 0.8])
let result = simulate(orbit, 0.005, 2000)

plot(result.trajectory[:, 0],
     result.trajectory[:, 1], aspect = 1)
```

**Distribute as a native library**

Expose a C-compatible function using the same simulation:

```sora
export fn orbital_energy(μ: f64, speed: f64, Δt: f64, n: i64) -> f64
    let orbit = Orbit(μ = μ, r₀ = [1.0, 0.0], v₀ = [0.0, speed])
    simulate(orbit, Δt, n).energy
end
```

Compile to a native shared library:

```bash
sora build orbit.sora --lib --release
```

Distribute the resulting library through Python, R, C, or other languages without requiring a Sora installation.

*Syntax and compilation interfaces are hoped for designs.*

### AI usage statement

I am using AI as a tutor outside my IDE. The purpose of this project is to learn and understand how programming languages work, and hopefully build a useful scientific programming language along the way.

This does not preclude more extensive use of AI as the language matures. Rather, it reflects my belief that there is inherent value in understanding the tools we build and use.