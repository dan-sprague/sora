## Sora

What happens if Rust and Julia had a love child?

Right now just a little exercise in ASTs and writing a calculator, but here is the design vision:

- Julia-like expressiveness with Rust-like compilation
- First-class CPU–GPU computing using ordinary functions.
- Interactive development (REPL) with standalone native compilation.
- Function-centric design.
- Static typing with automatic type inference.
- Effortless distribution of compiled scientific libraries.
- Mathematical Unicode, broadcasting, and one-based indexing.
- Numerically aware compiler diagnostics.
- Rust-quality editor tooling and static analysis.

| Capability | Inspiration |
|---|---|
| Package loading | R |
| Interactive exploration | Julia |
| User-written numerical performance | Julia / Fortran |
| Data manipulation | R / tidyverse |
| Memory safety | Rust |
| Compilation and distribution | Rust |


### The Vision


#### Numerical simulations that read like math, but compile easily

```sora
struct Orbit
    μ: f64
    r₀: Vector<f64>
    v₀: Vector<f64>
end

fn gravity(r, μ) = -μ * r / sum(r .^ 2)^1.5

fn simulate(o: Orbit, Δt, n)
    let mut r = o.r₀
    let mut v = o.v₀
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

#### Tidyverse-like dataframe manipulation

```sora
let results = read_csv("experiments.csv")
    |> filter(r -> r.dose > 0)
    |> mutate(rate = r -> r.count / r.time)
    |> group_by("treatment")
    |> summarize(
        μ = g -> mean(g.rate),
        σ = g -> std(g.rate),
        n = g -> nrow(g)
    )
    |> arrange("μ")
```


#### Effortless cpu<->gpu compute on ordinary functions
```sora
fn escape(z: Complex<f32>, c: Complex<f32>) -> i32
    let mut w = z
    for k in 1:256
        if abs2(w) > 4.0
            return k
        end
        w = w^2 + c
    end
    256
end

let c = Complex<f32>(-0.8, 0.156)
let x = linspace(-1.6, 1.6, 1920)
let y = linspace(-0.9, 0.9, 1080)
let z = [Complex<f32>(a, b) for b in y, a in x]

let points = move(z, gpu)
let pixels = map(w -> escape(w, c), points)
heatmap(move(pixels, cpu))
```


#### Conveniences like named tuples and matching
```sora
fn describe(x)
    let μ = mean(x)
    let σ = std(x)

    (mean = μ, sd = σ, n = length(x))
end

fn classify(x)
    match x
        0 => "zero"
        n if n > 0 => "positive"
        _ => "negative"
    end
end
```

### AI usage statement

I am using AI as a tutor outside my IDE. The purpose of this project is to learn and understand how programming languages work, and hopefully build a useful scientific programming language along the way.

This does not preclude more extensive use of AI as the language matures. Rather, it reflects my belief that there is inherent value in understanding the tools we build and use.
